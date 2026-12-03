//! What a board makes of an event: its cards see it first, then a press drags or pans.

use std::hash::Hash;

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, Widget, mouse, shell};
use iced::mouse::ScrollDelta;
use iced::{Event, Rectangle, Renderer, Vector, keyboard, window};

use super::Board;
use super::state::{Gesture, State};
use crate::theme::board::PAGE;
use crate::theme::{DRAG, motion};

impl<Key, Message> Board<'_, Key, Message>
where
    Key: Clone + Eq + Hash + 'static,
{
    /// Gives `event` to the cards in view, then makes of it what no card took.
    #[expect(
        clippy::too_many_arguments,
        reason = "all that `Widget::update` is given"
    )]
    pub(super) fn handle(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree
            .state
            .downcast_mut::<State<Key>>();
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(held)) => state.modifiers = *held,
            // a gesture still under way at a press lost its release
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => state.gesture = None,
            _ => {}
        }
        let is_wheel = matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. }));
        let is_free = state
            .gesture
            .is_none();
        let onto = state
            .view
            .onto(bounds.position());
        let local = cursor * onto.inverse();
        let over = self
            .over(state, local)
            .filter(|_| cursor.is_over(bounds));
        // with Ctrl the wheel pans whatever is under the cursor, and during a gesture it zooms
        if !is_wheel
            || is_free
                && !state
                    .modifiers
                    .command()
        {
            let moved = match event {
                Event::Mouse(mouse::Event::CursorMoved { position }) => {
                    let position = *position * onto.inverse();
                    Some(Event::Mouse(mouse::Event::CursorMoved { position }))
                }
                _ => None,
            };
            let viewport = *viewport * onto.inverse();
            for (index, built) in self
                .built
                .iter_mut()
                .enumerate()
            {
                // the top card under the cursor alone sees it, and none during a gesture
                let cursor = match is_free && over == Some(index) {
                    true => local,
                    false => local.obstruct(),
                };
                let place = state.place(&built.key, built.bounds);
                if let Some(tree) = state.tree_mut(&built.key) {
                    let layout = Layout::new(tree.size).move_to(place.position());
                    let event = moved
                        .as_ref()
                        .unwrap_or(event);
                    built
                        .content
                        .update(tree, event, layout, cursor, renderer, shell, &viewport);
                }
            }
        }
        let is_taken = shell.is_event_captured() || !cursor.is_over(bounds);
        match (event, &mut state.gesture) {
            (Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)), _) if !is_taken => {
                let Some(pressed) = cursor.position() else {
                    return;
                };
                let pressed_card = over.and_then(|index| {
                    self.built
                        .get_mut(index)
                });
                state.gesture = Some(match pressed_card {
                    Some(built) => {
                        built.z = state.raise(&built.key);
                        Gesture::Drag {
                            key: built.key.clone(),
                            pressed,
                            by: None,
                        }
                    }
                    None => Gesture::Pan(pressed),
                });
                self.built
                    .sort_by_key(|built| built.z);
                shell.capture_event();
            }
            (Event::Mouse(mouse::Event::CursorMoved { position }), Some(Gesture::Pan(from))) => {
                state.view.pan += *position - *from;
                *from = *position;
                state.unsettled = Some(None);
            }
            (
                Event::Mouse(mouse::Event::CursorMoved { position }),
                Some(Gesture::Drag { pressed, by, .. }),
            ) => {
                if by.is_some() || pressed.distance(*position) >= DRAG {
                    *by = Some((*position - *pressed) * (1.0 / state.view.zoom));
                }
            }
            (Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)), Some(_)) => {
                let moved = match state.gesture.take() {
                    Some(Gesture::Drag { key, by, .. }) => Some(key).zip(by),
                    _ => None,
                };
                if let (Some((key, by)), Some(on_move)) = (moved, &self.on_move) {
                    shell.publish(on_move(key, by));
                }
            }
            (Event::Mouse(mouse::Event::WheelScrolled { delta }), _) if !is_taken => {
                let (Vector { x, y }, steps) = match *delta {
                    ScrollDelta::Lines { x, y } => (Vector::new(x, y) * PAGE, y),
                    ScrollDelta::Pixels { x, y } => (Vector::new(x, y), y / PAGE),
                };
                let held = state.modifiers;
                match (cursor.position_in(bounds), held.command(), held.shift()) {
                    (_, true, true) => state.view.pan += Vector::new(x + y, 0.0),
                    (_, true, false) => state.view.pan += Vector::new(x, y),
                    (Some(at), false, _) => {
                        state.view = state
                            .view
                            .zoomed(at, steps);
                    }
                    (None, false, _) => return,
                }
                state.unsettled = Some(None);
                shell.capture_event();
            }
            // the view is told once it has lain still a while with no hand on it
            (Event::Window(window::Event::RedrawRequested(now)), None) => {
                match state.unsettled {
                    Some(Some(until)) if *now >= until => {
                        state.unsettled = None;
                        if let Some(on_view) = &self.on_view {
                            shell.publish(on_view(state.view));
                        }
                    }
                    Some(Some(until)) => shell.request_redraw_at(until),
                    Some(None) => {
                        let until = *now + motion::SHORT;
                        state.unsettled = Some(Some(until));
                        shell.request_redraw_at(until);
                    }
                    None => {}
                }
                return;
            }
            _ => return,
        }
        if self.is_stale(state, bounds.size()) {
            shell.invalidate_layout_with(shell::Diff::Skip);
        }
        shell.request_redraw();
    }

    /// Returns the place among the cards in view of the top one under the cursor.
    pub(super) fn over(
        &self,
        state: &State<Key>,
        local: mouse::Cursor,
    ) -> Option<usize> {
        let at = local.position()?;
        self.built
            .iter()
            .rposition(|built| {
                state
                    .place(&built.key, built.bounds)
                    .contains(at)
            })
    }
}
