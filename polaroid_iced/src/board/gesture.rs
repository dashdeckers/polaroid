//! The gestures of a board: a press that no card took drags a card, a wire or the view.

use std::hash::Hash;

use iced::advanced::widget::Tree;
use iced::advanced::{Shell, mouse, shell};
use iced::mouse::ScrollDelta;
use iced::{Event, Rectangle, Vector, window};

use super::card::{Hit, Port};
use super::state::{Gesture, State};
use super::{Board, Wire};
use crate::theme::board::PAGE;
use crate::theme::{DRAG, motion};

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
        let inverse = state
            .view
            .onto(bounds.position())
            .inverse();
        let on = hit.and_then(|(index, port)| {
            let built = self
                .built
                .get(index)?;
            Some((&built.card.key, port))
        });
        match (event, &mut state.gesture) {
            (Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)), _) if !is_taken => {
                let Some(pressed) = cursor.position() else {
                    return;
                };
                state.gesture = Some(match on {
                    Some((key, Some(Port::Output(output)))) => Gesture::Wire {
                        from: (key.clone(), output),
                        to: pressed * inverse,
                    },
                    Some((key, _)) => Gesture::Drag {
                        key: key.clone(),
                        pressed,
                        by: None,
                    },
                    None => Gesture::Pan(pressed),
                });
                // a card that is pressed comes to the top
                if let Some((index, _)) = hit {
                    state.raise(index);
                    rotate(&mut self.built, index);
                    rotate(&mut tree.children, index);
                }
                shell.capture_event();
            }
            (Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)), None)
                if !is_taken =>
            {
                let (Some((key, Some(Port::Input(input)))), Some(on_unwire)) =
                    (on, &self.on_unwire)
                else {
                    return;
                };
                shell.publish(on_unwire(key.clone(), input));
                shell.capture_event();
                return;
            }
            (Event::Mouse(mouse::Event::CursorMoved { position }), Some(Gesture::Pan(from))) => {
                state.view.pan += *position - *from;
                *from = *position;
                state.stir();
            }
            (
                Event::Mouse(mouse::Event::CursorMoved { position }),
                Some(Gesture::Drag { pressed, by, .. }),
            ) => {
                if by.is_some() || pressed.distance(*position) >= DRAG {
                    *by = Some((*position - *pressed) * (1.0 / state.view.zoom));
                    self.string(state);
                }
            }
            (
                Event::Mouse(mouse::Event::CursorMoved { position }),
                Some(Gesture::Wire { to, .. }),
            ) => *to = *position * inverse,
            (Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)), Some(_)) => {
                match (state.gesture.take(), on, &self.on_move, &self.on_wire) {
                    (
                        Some(Gesture::Drag {
                            key, by: Some(by), ..
                        }),
                        _,
                        Some(on_move),
                        _,
                    ) => {
                        shell.publish(on_move(key, by));
                    }
                    (
                        Some(Gesture::Wire { from, .. }),
                        Some((key, Some(Port::Input(input)))),
                        _,
                        Some(on_wire),
                    ) if from.0 != *key => {
                        let to = (key.clone(), input);
                        shell.publish(on_wire(Wire { from, to }));
                    }
                    _ => {}
                }
                self.string(state);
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
                state.stir();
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
}

/// Moves what is at `index` of `list` to its end, keeping the order of the rest.
fn rotate<T>(
    list: &mut [T],
    index: usize,
) {
    if let Some(above) = list.get_mut(index..) {
        above.rotate_left(1);
    }
}
