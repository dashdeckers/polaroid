//! A card of a board: its key, where it lies, and the ports on its edges that wires end at.

use iced::{Point, Rectangle};

/// A card of a board: its key, which no other card of the board has, and where it lies.
#[derive(Clone)]
pub struct Card<Key> {
    pub(super) key: Key,
    pub(super) bounds: Rectangle,
    inputs: Vec<f32>,
    outputs: Vec<f32>,
}

/// A port of a card, counted from the top of its edge: inputs on the left, outputs on the right.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Port {
    Input(usize),
    Output(usize),
}

/// Which of the cards in view the cursor is over, and its port if the cursor is on one.
pub(super) type Hit = (usize, Option<Port>);

/// Returns a card of `key` that lies at `bounds` among the cards.
pub fn card<Key>(
    key: Key,
    bounds: Rectangle,
) -> Card<Key> {
    Card {
        key,
        bounds,
        inputs: Vec::new(),
        outputs: Vec::new(),
    }
}

impl<Key> Card<Key> {
    /// Gives it a port on its left edge, for a wire to end at, this far below its top for each.
    pub fn inputs(
        mut self,
        inputs: impl IntoIterator<Item = f32>,
    ) -> Self {
        self.inputs = Vec::from_iter(inputs);
        self
    }

    /// Gives it a port on its right edge, for wires to start from, this far below its top for each.
    pub fn outputs(
        mut self,
        outputs: impl IntoIterator<Item = f32>,
    ) -> Self {
        self.outputs = Vec::from_iter(outputs);
        self
    }

    /// Returns each of its ports and where that lies while the card lies at `place`.
    pub(super) fn ports(
        &self,
        place: Rectangle,
    ) -> impl Iterator<Item = (Port, Point)> + '_ {
        let right = Point::new(place.x + place.width, place.y);
        side(&self.inputs, place.position(), Port::Input).chain(side(
            &self.outputs,
            right,
            Port::Output,
        ))
    }
}

/// Returns the ports of one edge of a card, each as far below `top` as `ports` has it.
fn side(
    ports: &[f32],
    top: Point,
    port: fn(usize) -> Port,
) -> impl Iterator<Item = (Port, Point)> + '_ {
    ports
        .iter()
        .enumerate()
        .map(move |(nth, below)| (port(nth), Point::new(top.x, top.y + below)))
}
