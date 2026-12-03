//! Where a board is panned and zoomed to.

use iced::{Point, Rectangle, Size, Transformation, Vector};

use crate::theme::board::{ZOOM, ZOOM_STEP};

/// Where a board is panned and zoomed to: a point among the cards lies `zoom` times as far
/// from the board's corner, and `pan` further.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub pan: Vector,
    pub zoom: f32,
}

impl Default for View {
    fn default() -> Self {
        Self {
            pan: Vector::ZERO,
            zoom: 1.0,
        }
    }
}

impl View {
    /// Returns the point among the cards that is drawn at `point`, counted from the board's corner.
    pub fn at(
        self,
        point: Point,
    ) -> Point {
        point
            * self
                .onto(Point::ORIGIN)
                .inverse()
    }

    /// Returns what takes a point among the cards to the screen, for a board with this corner.
    pub(super) fn onto(
        self,
        corner: Point,
    ) -> Transformation {
        let Vector { x, y } = corner + self.pan - Point::ORIGIN;
        Transformation::translate(x, y) * Transformation::scale(self.zoom)
    }

    /// Returns what of the cards a board of `size` shows.
    pub(super) fn seen(
        self,
        size: Size,
    ) -> Rectangle {
        Rectangle::with_size(size)
            * self
                .onto(Point::ORIGIN)
                .inverse()
    }

    /// Returns it zoomed by `steps` of the wheel, what is `held` from the corner staying there.
    pub(super) fn zoomed(
        self,
        held: Point,
        steps: f32,
    ) -> Self {
        let zoom = (self.zoom * ZOOM_STEP.powf(steps)).clamp(ZOOM.0, ZOOM.1);
        let held = held - Point::ORIGIN;
        Self {
            pan: held - (held - self.pan) * (zoom / self.zoom),
            zoom,
        }
    }
}
