//! Where a board is panned and zoomed to.

use iced::{Point, Rectangle, Size, Transformation, Vector};

use crate::theme::board::{MARGIN, ZOOM, ZOOM_STEP};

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

    /// Returns the view that shows `all` whole in the middle of a board of `size`, no larger
    /// than it is.
    pub(super) fn showing(
        all: Rectangle,
        size: Size,
    ) -> Self {
        let room = Size::new(size.width - 2.0 * MARGIN, size.height - 2.0 * MARGIN);
        let fits = (room.width / all.width).min(room.height / all.height);
        let zoom = fits.clamp(ZOOM.0, 1.0);
        let middle = Point::new(size.width / 2.0, size.height / 2.0);
        Self {
            pan: middle - Point::new(all.center_x() * zoom, all.center_y() * zoom),
            zoom,
        }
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

    /// Returns it panned `by` further.
    pub(super) fn panned(
        self,
        by: Vector,
    ) -> Self {
        Self {
            pan: self.pan + by,
            ..self
        }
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
