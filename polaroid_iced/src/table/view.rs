//! Where a table is scrolled to and what is selected in it, and where that puts its cells.

use std::cell::Cell;
use std::ops::Range;

use iced::advanced::widget::operation::Focusable;
use iced::keyboard::Modifiers;
use iced::{Point, Rectangle, Size, Vector};

use super::Table;
use crate::measure::width_of;
use crate::theme::font;
use crate::theme::table::{COLUMN, HEADER, PAD, ROW, TEXT};

/// A row and a column.
pub(super) type At = (usize, usize);

/// Where a table is scrolled to, and the cells selected in it.
#[derive(Default)]
pub struct View {
    /// The key of the table it is a view of: a table of another key starts afresh.
    pub(super) of: u64,
    /// The row at the top; small scrolls add up in its fraction.
    pub(super) row: f64,
    pub(super) x: f32,
    /// From the cell pressed to the one the cursor reached.
    pub(super) selection: Option<(At, At)>,
    pub(super) is_selecting: bool,
    /// Whether this table has the focus, from a press on it until another widget has it: Ctrl+C
    /// then copies from it.
    pub(super) is_active: bool,
    pub(super) modifiers: Modifiers,
    /// The rows it asked for last, beside the count of rows there were then: it does not ask for
    /// the same again.
    pub(super) asked: (usize, Range<usize>),
    /// How wide the numbers of the rows are, beside one more than the count of rows they were
    /// measured for, so that the default of 0 is never taken as measured.
    pub(super) gutter: Cell<(usize, f32)>,
}

impl Focusable for View {
    fn is_focused(&self) -> bool {
        self.is_active
    }

    fn focus(&mut self) {
        self.is_active = true;
    }

    fn unfocus(&mut self) {
        self.is_active = false;
    }
}

impl Table<'_> {
    /// Returns the rows and the columns selected in `view`, of those it has.
    pub(super) fn span(
        &self,
        view: &View,
    ) -> Option<(Range<usize>, Range<usize>)> {
        let ((r0, c0), (r1, c1)) = view.selection?;
        let rows = r0.min(r1)..(r0.max(r1) + 1).min(self.count());
        let columns = c0.min(c1)..(c0.max(c1) + 1).min(self.columns.len());
        (!rows.is_empty() && !columns.is_empty()).then_some((rows, columns))
    }

    /// Scrolls `view` `by` so far up and to the left, but no further than there are cells, and
    /// returns whether any lie out of view.
    pub(super) fn scroll(
        &self,
        view: &mut View,
        body: Rectangle,
        by: Vector,
    ) -> bool {
        let shown = (body.height / ROW).floor() as f64;
        // less a row at the least, so that the last one stays in view
        let last = (self.count() as f64 - shown.max(1.0)).max(0.0);
        let right = (self.columns.len() as f32 * COLUMN - body.width).max(0.0);
        // without its rows it keeps its place until they come
        if self.rows.is_some() {
            view.row = (view.row - (by.y / ROW) as f64).clamp(0.0, last);
        }
        view.x = (view.x - by.x).clamp(0.0, right);
        last > 0.0 || right > 0.0
    }

    /// Returns the cells of a canvas of `bounds`: right of the numbers and below the header.
    pub(super) fn body(
        &self,
        view: &View,
        bounds: Size,
    ) -> Rectangle {
        let (measured, mut gutter) = view.gutter.get();
        // measured once for a count of rows, in whole pixels, which a sum gives back as they were
        if self.rows.is_none() {
            gutter = 0.0;
        } else if measured != self.count() + 1 {
            gutter = 2.0 * PAD
                + width_of(
                    &self
                        .count()
                        .to_string(),
                    TEXT,
                    font::SANS,
                )
                .ceil();
            view.gutter
                .set((self.count() + 1, gutter));
        }
        let corner = Point::new(gutter, HEADER);
        let size = Size::new(
            (bounds.width - gutter).max(0.0),
            (bounds.height - HEADER).max(0.0),
        );
        Rectangle::new(corner, size)
    }

    /// Returns the rows and the columns that a part of them shows in a `body`.
    pub(super) fn seen(
        &self,
        view: &View,
        body: Rectangle,
    ) -> (Range<usize>, Range<usize>) {
        let first = view.row.floor() as usize;
        let rows = first + (body.height / ROW).ceil() as usize + 1;
        let left = (view.x / COLUMN) as usize;
        let columns = left + (body.width / COLUMN).ceil() as usize + 1;
        (
            first..rows.min(self.count()),
            left..columns.min(self.columns.len()),
        )
    }

    /// Returns the cell drawn at `point` of the canvas, if there is one.
    pub(super) fn cell_at(
        &self,
        view: &View,
        body: Rectangle,
        point: Point,
    ) -> Option<At> {
        let (down, along) = (point.y - body.y, point.x - body.x + view.x);
        let at = (
            view.row as usize + (down / ROW) as usize,
            (along / COLUMN) as usize,
        );
        let is_cell = down >= 0.0 && along >= 0.0 && at.0 < self.count();
        (is_cell && at.1 < self.columns.len()).then_some(at)
    }
}
