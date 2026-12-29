//! A card of a board: its key, where it lies, its ports, its grip and its ring.

use iced::{Color, Point, Rectangle, Size, Vector};

use crate::theme::board::{GRIP, PORT, TARGET};

/// A card of a board: its key, which no other card of the board has, and where it lies.
#[derive(Clone)]
pub struct Card<Key> {
    pub(super) key: Key,
    pub(super) bounds: Rectangle,
    inputs: Vec<f32>,
    outputs: Vec<f32>,
    pub(super) least: Option<Size>,
    pub(super) ring: Option<Color>,
    pub(super) marks: Vec<Color>,
    pub(super) is_selected: bool,
}

/// A port of a card, counted from the top of its edge: inputs on the left, outputs on the right.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Port {
    Input(usize),
    Output(usize),
}

/// Where on a card the cursor is: on what it holds, on a port or on its grip.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Spot {
    Held,
    Port(Port),
    Grip,
}

/// Which of the cards in view the cursor is over, and where on it.
pub(super) type Hit = (usize, Spot);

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
        least: None,
        ring: None,
        marks: Vec::new(),
        is_selected: false,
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

    /// Makes its lower right corner a grip that resizes it, to no smaller than `least`.
    pub fn resizable(
        mut self,
        least: Size,
    ) -> Self {
        self.least = Some(least);
        self
    }

    /// Draws a ring of this colour on its edge, no thinner on the screen however far out it is.
    pub fn ring(
        mut self,
        ring: Option<Color>,
    ) -> Self {
        self.ring = ring;
        self
    }

    /// Draws a ring of each of these colours around it, the next around the last.
    pub fn marks(
        mut self,
        marks: Vec<Color>,
    ) -> Self {
        self.marks = marks;
        self
    }

    /// Sets whether it is selected: a halo shows it, and it goes along with another dragged.
    pub fn selected(
        mut self,
        is_selected: bool,
    ) -> Self {
        self.is_selected = is_selected;
        self
    }

    /// Returns the size its grip dragged `by` makes it: no smaller than its least.
    pub(super) fn resized(
        &self,
        by: Vector,
    ) -> Size {
        let least = self
            .least
            .unwrap_or_default();
        Size::new(
            (self.bounds.width + by.x).max(least.width),
            (self.bounds.height + by.y).max(least.height),
        )
    }

    /// Returns where on it `at` is while it lies at `place`, if on it at all. Zoomed far out, its
    /// ports and its grip keep a least width on the screen, and leave half the card to be held.
    pub(super) fn spot(
        &self,
        place: Rectangle,
        at: Point,
        zoom: f32,
    ) -> Option<Spot> {
        let least = (TARGET / zoom).min(place.width / 2.0);
        let (reach, grip) = ((2.0 * PORT).max(least / 2.0), GRIP.max(least));
        let port = self
            .ports(place)
            .map(|(port, lies)| (lies.distance(at), Spot::Port(port)))
            .filter(|(apart, _)| *apart <= reach)
            .min_by(|(one, _), (other, _)| one.total_cmp(other))
            .map(|(_, port)| port);
        let corner = Point::new(place.x + place.width - grip, place.y + place.height - grip);
        let is_grip =
            self.least.is_some() && Rectangle::new(corner, Size::new(grip, grip)).contains(at);
        port.or(is_grip.then_some(Spot::Grip))
            .or(place
                .contains(at)
                .then_some(Spot::Held))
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
