//! A table under its headings: only the cells in view are drawn, whatever its size.

mod draw;
mod update;
mod view;

use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;

use iced::widget::canvas;
use iced::{Rectangle, Renderer, Theme, mouse};
pub use view::View;

use crate::theme::table::{HEADER, ROW};

/// What a table asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// These rows are in view and it holds not all of them: asked once for each such view.
    Rows(Range<usize>),
    /// The cells of these rows and columns are to be copied: selected when Ctrl+C was pressed.
    Copy {
        rows: Range<usize>,
        columns: Range<usize>,
    },
    /// A cell of this row was pressed.
    Row(usize),
}

/// What heads a column: its name over its kind; cells of numbers are set to the right.
pub struct Heading<'a> {
    pub name: &'a str,
    pub kind: &'a str,
    pub is_numeric: bool,
}

/// Returns a table of these columns and no rows, to draw on a canvas.
pub fn table(columns: Vec<Heading<'_>>) -> Table<'_> {
    Table {
        key: 0,
        columns,
        rows: None,
        is_dimmed: false,
    }
}

/// Columns over their rows, if it has any: it asks for the rows it lacks, for a row pressed and
/// for the cells Ctrl+C copies.
pub struct Table<'a> {
    key: u64,
    columns: Vec<Heading<'a>>,
    rows: Option<Rows<'a>>,
    is_dimmed: bool,
}

/// The rows of a table: how many there are, which of them it holds, and the text of a cell.
struct Rows<'a> {
    count: usize,
    held: Range<usize>,
    cell: Box<dyn Fn(usize, usize) -> String + 'a>,
}

impl<'a> Table<'a> {
    /// Says what it is a table of: one of another key starts unscrolled, with nothing selected.
    pub fn key(
        mut self,
        key: impl Hash,
    ) -> Self {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        self.key = hasher.finish();
        self
    }

    /// Gives it `count` rows, numbered on the left, of which it holds those of `held`: `cell`
    /// gives the text of a cell of a row it holds and a column.
    pub fn rows(
        mut self,
        count: usize,
        held: Range<usize>,
        cell: impl Fn(usize, usize) -> String + 'a,
    ) -> Self {
        self.rows = Some(Rows {
            count,
            held,
            cell: Box::new(cell),
        });
        self
    }

    /// Sets whether it is drawn faded, as the table of a frame that is out of date.
    pub fn dimmed(
        mut self,
        is_dimmed: bool,
    ) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }

    /// Returns the least height that shows it: its header, and up to five rows if it was given
    /// any.
    pub fn least(&self) -> f32 {
        match &self.rows {
            Some(rows) => {
                HEADER
                    + ROW
                        * rows
                            .count
                            .clamp(1, 5) as f32
            }
            None => HEADER,
        }
    }

    /// Returns how many rows it has.
    fn count(&self) -> usize {
        self.rows
            .as_ref()
            .map_or(0, |rows| rows.count)
    }
}

impl canvas::Program<Asked> for Table<'_> {
    type State = View;

    fn update(
        &self,
        view: &mut View,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Asked>> {
        if view.of != self.of() {
            *view = View {
                of: self.of(),
                modifiers: view.modifiers,
                ..View::default()
            };
        }
        let body = self.body(view, bounds.size());
        self.react(view, event, bounds, body, cursor)
            .or_else(|| {
                self.lacks(view, body)
                    .map(canvas::Action::publish)
            })
    }

    fn draw(
        &self,
        view: &View,
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        // a view of another table, which no event has made this one's yet, is not drawn from
        let fresh = View::default();
        let view = match view.of == self.of() {
            true => view,
            false => &fresh,
        };
        vec![self.paint(view, renderer, theme, bounds.size())]
    }

    fn mouse_interaction(
        &self,
        _view: &View,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        match cursor.is_over(bounds) {
            true => mouse::Interaction::Cell,
            false => mouse::Interaction::None,
        }
    }
}
