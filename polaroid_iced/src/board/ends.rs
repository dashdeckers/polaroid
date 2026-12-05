//! How a gesture of a board begins and ends: what a press takes hold of, what a release tells.

use std::hash::Hash;

use iced::Point;
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, mouse, shell};

use super::card::{Hit, Port, Spot};
use super::state::{Gesture, State, between};
use super::{Board, Wire};

impl<Key, Message> Board<'_, Key, Message>
where
    Key: Clone + Eq + Hash + 'static,
{
    /// Begins the gesture of a press at a point of the window, which is `at` among the cards.
    pub(super) fn begin(
        &mut self,
        state: &mut State<Key>,
        children: &mut [Tree],
        hit: Option<Hit>,
        (pressed, at): (Point, Point),
        shell: &mut Shell<'_, Message>,
    ) {
        let (is_wired, is_moved) = (
            self.on_wire
                .is_some(),
            self.on_move
                .is_some(),
        );
        let click = mouse::Click::new(pressed, mouse::Button::Left, state.click);
        state.click = Some(click);
        let twice = self
            .on_double_press
            .as_ref()
            .filter(|_| click.kind() == mouse::click::Kind::Double);
        state.gesture = match (
            self.on(hit),
            state
                .modifiers
                .shift(),
        ) {
            (Some((card, Spot::Port(Port::Output(output)))), _) if is_wired => {
                Some(Gesture::Wire {
                    from: (card.key.clone(), output),
                    to: at,
                })
            }
            (Some((card, Spot::Grip)), _) => Some(Gesture::Resize {
                key: card.key.clone(),
                pressed,
                size: card.bounds.size(),
            }),
            // with Shift a press selects a card, or lets it go if it was
            (Some((card, _)), true) => {
                self.select(shell, |other| other.is_selected != (other.key == card.key));
                None
            }
            (Some((card, Spot::Held)), false) if let Some(on_double_press) = twice => {
                shell.publish(on_double_press(card.key.clone()));
                None
            }
            (Some((card, _)), false) if is_moved => Some(Gesture::Drag {
                key: card.key.clone(),
                pressed,
                by: None,
                is_selected: card.is_selected,
            }),
            (None, true) => Some(Gesture::Select { from: at, to: at }),
            // what would be told to no one is not begun: the press pans
            _ => Some(Gesture::Pan {
                last: pressed,
                is_moved: false,
            }),
        };
        // a card that is pressed comes to the top
        if let Some((index, _)) = hit {
            state.raise(index);
            rotate(&mut self.built, index);
            rotate(children, index);
        }
        shell.capture_event();
    }

    /// Ends the gesture under way at a release over `hit`, and tells what it came to.
    pub(super) fn finish(
        &self,
        state: &mut State<Key>,
        hit: Option<Hit>,
        shell: &mut Shell<'_, Message>,
    ) {
        let stack = state
            .stack
            .take()
            .filter(|stack| stack.is_armed);
        let told = match (state.gesture.take(), self.on(hit)) {
            // let go on a card it rested on and stacks with, a card is stacked and not moved
            (
                Some(Gesture::Drag {
                    key, by: Some(by), ..
                }),
                _,
            ) => stack
                .zip(
                    self.on_stack
                        .as_ref(),
                )
                .and_then(|(stack, on_stack)| on_stack(key.clone(), stack.on))
                .or_else(|| {
                    self.on_move
                        .as_ref()
                        .map(|on_move| on_move(key, by))
                }),
            (Some(Gesture::Resize { key, size, .. }), _) => {
                // the card is laid out as it is given once more
                shell.invalidate_layout_with(shell::Diff::Skip);
                self.on_resize
                    .as_ref()
                    .map(|on_resize| on_resize(key, size))
            }
            (Some(Gesture::Wire { from, .. }), Some((card, Spot::Port(Port::Input(input)))))
                if from.0 != card.key =>
            {
                let to = (card.key.clone(), input);
                self.on_wire
                    .as_ref()
                    .map(|on_wire| on_wire(Wire { from, to }))
            }
            // a click on no card lets all go, and a box adds the cards it touches
            (
                Some(Gesture::Pan {
                    is_moved: false, ..
                }),
                _,
            ) => {
                self.select(shell, |_| false);
                None
            }
            (Some(Gesture::Select { from, to }), _) => {
                let swept = between(from, to);
                self.select(shell, |card| {
                    card.is_selected || swept.intersects(&card.bounds)
                });
                None
            }
            _ => None,
        };
        if let Some(told) = told {
            shell.publish(told);
        }
        self.string(state);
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
