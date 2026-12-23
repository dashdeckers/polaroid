//! A side beside a main part, with an edge between them to drag the side wider or narrower.

mod widget;

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::{Color, Element, Rectangle, Renderer, Theme, Widget};

use crate::theme::{Scheme, extent, spacing, stroke};

/// The width of the edge, and how far beside it a press still takes it.
const EDGE: f32 = stroke::THIN;
const REACH: f32 = spacing::XS;
/// The least that the side and the main part are wide.
const LEAST: f32 = extent::S;

/// Returns `side` on the left of `main`, shown, and as wide as a pane until its edge is dragged.
pub fn split<'a, Message>(
    side: impl Widget<Message, Theme, Renderer> + 'a,
    main: impl Widget<Message, Theme, Renderer> + 'a,
) -> Split<'a, Message> {
    Split {
        parts: [side._boxed(), main._boxed()],
        is_shown: true,
        is_right: false,
    }
}

/// A side and a main part; what the main part keeps stays while the side is hidden.
pub struct Split<'a, Message> {
    parts: [Element<'a, Message>; 2],
    is_shown: bool,
    /// Whether the side is on the right of the main part.
    is_right: bool,
}

/// The width of the side once its edge was dragged, and what the cursor is doing to the edge.
#[derive(Default)]
struct State {
    width: Option<f32>,
    is_dragged: bool,
    /// Whether the cursor is where a press would take the edge.
    is_lit: bool,
}

impl<Message> Split<'_, Message> {
    /// Sets whether the side is shown; hidden, the main part has all the room.
    pub fn shown(
        mut self,
        is_shown: bool,
    ) -> Self {
        self.is_shown = is_shown;
        self
    }

    /// Puts the side on the right of the main part.
    pub fn right(mut self) -> Self {
        self.is_right = true;
        self
    }

    /// Returns how many of the parts are left out: the side, while it is hidden.
    fn hidden(&self) -> usize {
        usize::from(!self.is_shown)
    }

    /// Returns the edge with the room beside it that takes a press for it, while the side shows.
    fn edge(
        &self,
        tree: &Tree,
        layout: Layout,
    ) -> Option<Rectangle> {
        let bounds = layout.bounds();
        // the edge is where the part on the left ends
        let left = tree
            .children
            .get(usize::from(self.is_right))?
            .size
            .width;
        self.is_shown
            .then_some(Rectangle {
                x: bounds.x + left - REACH,
                width: EDGE + 2.0 * REACH,
                ..bounds
            })
    }

    /// Returns where each part begins and how wide it is in `width`, the side dragged to `dragged`.
    fn rooms(
        &self,
        dragged: Option<f32>,
        width: f32,
    ) -> [(f32, f32); 2] {
        // neither part is ever narrower than the least, however far the edge is dragged
        let most = (width - LEAST - EDGE).max(0.0);
        let (side, edge) = match self.is_shown {
            true => (
                dragged
                    .unwrap_or(extent::XL)
                    .max(LEAST)
                    .min(most),
                EDGE,
            ),
            false => (0.0, 0.0),
        };
        let main = width - side - edge;
        match self.is_right {
            true => [
                (main + edge, side),
                (0.0, main),
            ],
            false => [
                (0.0, side),
                (side + edge, main),
            ],
        }
    }

    /// Returns the edge as it is drawn, wider and in colour where a press would take it.
    fn line(
        &self,
        tree: &Tree,
        layout: Layout,
        is_lit: bool,
        scheme: &Scheme,
    ) -> Option<(Rectangle, Color)> {
        let edge = self.edge(tree, layout)?;
        let (grown, color) = match is_lit {
            true => (stroke::THIN, scheme.primary.color),
            false => (0.0, scheme.outline_variant),
        };
        let line = Rectangle {
            x: edge.x + REACH - grown,
            width: EDGE + 2.0 * grown,
            ..edge
        };
        Some((line, color))
    }
}
