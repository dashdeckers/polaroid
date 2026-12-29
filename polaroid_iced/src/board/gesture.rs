//! The gestures of a board: what it makes of a press, a move, the wheel or a frame no card took.

use std::hash::Hash;

use iced::advanced::widget::Tree;
use iced::advanced::{Shell, mouse, shell};
use iced::mouse::ScrollDelta;
use iced::{Event, Point, Rectangle, Vector, window};

use super::Board;
use super::card::{Card, Hit, Port, Spot};
use super::state::{Gesture, Stack, State};
use crate::theme::DRAG;
use crate::theme::board::PAGE;

impl<Key, Message> Board<'_, Key, Message>
where
    Key: Clone + Eq + Hash + 'static,
{
    /// Makes of `event` the start, a step or the end of a gesture, if no card took it.
    pub(super) fn act(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        hit: Option<Hit>,
        shell: &mut Shell<'_, Message>,
    ) {
        let state = tree
            .state
            .downcast_mut::<State<Key>>();
        let is_taken = shell.is_event_captured() || !cursor.is_over(bounds);
        let given = self.given(bounds.size());
        let view = state.view(given);
        let inverse = view
            .onto(bounds.position())
            .inverse();
        match (event, &mut state.gesture) {
            (Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)), _) if !is_taken => {
                let Some(pressed) = cursor.position() else {
                    return;
                };
                self.begin(state, hit, (pressed, pressed * inverse), shell);
            }
            (Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)), None)
                if !is_taken =>
            {
                let told = match (self.on(hit), cursor.position()) {
                    (Some((card, Spot::Port(Port::Input(input)))), _) => self
                        .on_unwire
                        .as_ref()
                        .map(|on_unwire| on_unwire(card.key.clone(), input)),
                    // the background and a selected card have a menu, where they are pressed
                    (on, Some(at)) if on.is_none_or(|(card, _)| card.is_selected) => self
                        .on_menu
                        .as_ref()
                        .map(|on_menu| {
                            on_menu(at - (bounds.position() - Point::ORIGIN), at * inverse)
                        }),
                    _ => None,
                };
                if let Some(told) = told {
                    shell.publish(told);
                    shell.capture_event();
                }
                return;
            }
            (
                Event::Mouse(mouse::Event::CursorMoved { position }),
                Some(Gesture::Pan { pressed, by }),
            ) => *by = Some(*position - *pressed),
            (
                Event::Mouse(mouse::Event::CursorMoved { position }),
                Some(Gesture::Drag {
                    key, pressed, by, ..
                }),
            ) => {
                if by.is_none() && pressed.distance(*position) < DRAG {
                    return;
                }
                *by = Some((*position - *pressed) * (1.0 / view.zoom));
                let key = key.clone();
                let on = self.under(state, &key);
                // a card it comes to lie on arms a stack once it has lain there a while
                if on.as_ref()
                    != state
                        .stack
                        .as_ref()
                        .map(|stack| &stack.on)
                {
                    state.stack = on.map(|on| Stack {
                        on,
                        until: None,
                        is_armed: false,
                    });
                }
                self.string(state);
            }
            (
                Event::Mouse(mouse::Event::CursorMoved { position }),
                Some(Gesture::Resize { key, pressed, size }),
            ) => {
                let by = (*position - *pressed) * (1.0 / view.zoom);
                let card = state
                    .slots
                    .get(key)
                    .and_then(|slot| {
                        self.cards
                            .get(slot.at)
                    });
                if let Some(card) = card {
                    *size = card.resized(by);
                }
                self.string(state);
            }
            (
                Event::Mouse(mouse::Event::CursorMoved { position }),
                Some(Gesture::Wire { to, .. } | Gesture::Select { to, .. }),
            ) => *to = *position * inverse,
            (Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)), Some(_)) => {
                // the drag ends here, and the view stays where it took it
                self.view = Some(view);
                self.finish(state, hit, shell);
            }
            (Event::Mouse(mouse::Event::WheelScrolled { delta }), _) if !is_taken => {
                let (Vector { x, y }, steps) = match *delta {
                    ScrollDelta::Lines { x, y } => (Vector::new(x, y) * PAGE, y),
                    ScrollDelta::Pixels { x, y } => (Vector::new(x, y), y / PAGE),
                };
                let held = state.modifiers;
                let turned = match (cursor.position_in(bounds), held.command(), held.shift()) {
                    (_, true, true) => view.panned(Vector::new(x + y, 0.0)),
                    (_, true, false) => view.panned(Vector::new(x, y)),
                    (Some(at), false, _) => view.zoomed(at, steps),
                    (None, false, _) => return,
                };
                // a drag under way goes on from the view that is told without it
                let turned = turned.panned(given.pan - view.pan);
                self.view = Some(turned);
                if let Some(on_view) = &self.on_view {
                    shell.publish(on_view(turned));
                }
                shell.capture_event();
            }
            (Event::Window(window::Event::RedrawRequested(now)), _) => {
                return self.frame(state, *now, shell);
            }
            _ => return,
        }
        if self.is_stale(state, bounds.size()) {
            shell.invalidate_layout_with(shell::Diff::Skip);
        }
        shell.request_redraw();
    }

    /// Returns the card that `hit` is on, and where on it.
    pub(super) fn on(
        &self,
        hit: Option<Hit>,
    ) -> Option<(&Card<Key>, Spot)> {
        let (index, spot) = hit?;
        let built = self
            .built
            .get(index)?;
        Some((&built.card, spot))
    }
}
