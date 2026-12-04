//! The wires of a board: where they end, and their drawing, kept until a card or the view moves.

use std::hash::Hash;

use iced::advanced::Renderer as _;
use iced::advanced::graphics::geometry::Renderer as _;
use iced::widget::canvas::{Frame, Path, Stroke};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme, Vector};

use super::Board;
use super::card::Port;
use super::state::{Gesture, State};
use crate::theme::board::BEND;
use crate::theme::{Scheme, stroke};

/// A wire from an output of a card to an input of another: for each, its card and which port.
#[derive(Clone, Debug, PartialEq)]
pub struct Wire<Key> {
    pub from: (Key, usize),
    pub to: (Key, usize),
}

impl<Key, Message> Board<'_, Key, Message>
where
    Key: Clone + Eq + Hash + 'static,
{
    /// Returns where a port of the card of `key` lies among the cards, a drag taken along.
    fn end(
        &self,
        state: &State<Key>,
        key: &Key,
        port: Port,
    ) -> Option<Point> {
        let slot = state
            .slots
            .get(key)?;
        let card = self
            .cards
            .get(slot.at)?;
        card.ports(state.place(card))
            .find_map(|(found, at)| (found == port).then_some(at))
    }

    /// Finds where each wire ends, and has the wires drawn anew if an end has moved.
    pub(super) fn string(
        &self,
        state: &mut State<Key>,
    ) {
        let ends = self
            .wires
            .iter()
            .filter_map(|Wire { from, to }| {
                self.end(state, &from.0, Port::Output(from.1))
                    .zip(self.end(state, &to.0, Port::Input(to.1)))
            })
            .collect();
        if state.ends != ends {
            state.ends = ends;
            state.wires.clear();
        }
    }

    /// Draws the wires in view, and the one that is dragged from its output to the cursor.
    pub(super) fn strung(
        &self,
        state: &State<Key>,
        renderer: &mut Renderer,
        theme: &Theme,
        bounds: Rectangle,
    ) {
        let scheme = Scheme::of(theme);
        // the wires kept are of one colour: another theme has them drawn anew
        if state
            .ink
            .replace(scheme.outline)
            != scheme.outline
        {
            state.wires.clear();
        }
        let seen = state
            .view
            .seen(bounds.size());
        let among = |frame: &mut Frame| {
            frame.translate(state.view.pan);
            frame.scale(state.view.zoom);
        };
        let wires = state
            .wires
            .draw(renderer, bounds.size(), |frame| {
                among(frame);
                for (from, to) in &state.ends {
                    if reach(*from, *to).intersects(&seen) {
                        frame.stroke(&curve(*from, *to), line(scheme.outline));
                    }
                }
            });
        renderer.with_translation(bounds.position() - Point::ORIGIN, |renderer| {
            renderer.draw_geometry(wires);
            if let Some(Gesture::Wire { from, to }) = &state.gesture
                && let Some(start) = self.end(state, &from.0, Port::Output(from.1))
            {
                let mut frame = Frame::new(renderer, bounds.size());
                among(&mut frame);
                frame.stroke(&curve(start, *to), line(scheme.primary.color));
                renderer.draw_geometry(frame.into_geometry());
            }
        });
    }
}

/// Returns how far a wire between two ports runs level out of the one and into the other.
fn bend(
    from: Point,
    to: Point,
) -> Vector {
    Vector::new(((to.x - from.x).abs() / 2.0).max(BEND), 0.0)
}

/// Returns the path of a wire, which leaves `from` and enters `to` level.
fn curve(
    from: Point,
    to: Point,
) -> Path {
    Path::new(|path| {
        path.move_to(from);
        path.bezier_curve_to(from + bend(from, to), to - bend(from, to), to);
    })
}

/// Returns a rectangle that no part of the wire between two ports leaves.
fn reach(
    from: Point,
    to: Point,
) -> Rectangle {
    let bend = bend(from, to);
    let (left, right) = (
        from.x
            .min(to.x - bend.x),
        to.x.max(from.x + bend.x),
    );
    let corner = Point::new(left, from.y.min(to.y));
    Rectangle::new(corner, Size::new(right - left, (to.y - from.y).abs())).expand(stroke::MEDIUM)
}

/// Returns the stroke of a wire of `color`.
fn line<'a>(color: Color) -> Stroke<'a> {
    Stroke::default()
        .with_color(color)
        .with_width(stroke::MEDIUM)
}
