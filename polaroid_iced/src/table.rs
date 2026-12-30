//! A table under its headings: only the cells in view are drawn, whatever its size.

mod draw;
mod update;
mod view;
mod widget;

use std::fmt::Display;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Cursor, Write};
use std::ops::Range;

pub use view::View;

use crate::theme::table::{HEADER, LONGEST, ROW};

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

/// Returns a table of these columns and no rows, which fills what it is given.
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

/// The rows of a table: how many there are, which of them it holds, and the text of a cell,
/// which a null has none of.
struct Rows<'a> {
    count: usize,
    held: Range<usize>,
    cell: Box<dyn Fn(usize, usize) -> Option<String> + 'a>,
}

impl<'a> Table<'a> {
    /// Says what it is a table of: one of the same key stays where it is scrolled to, and one of
    /// another starts unscrolled, with nothing selected.
    pub fn key(
        mut self,
        key: impl Hash,
    ) -> Self {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        self.key = hasher.finish();
        self
    }

    /// Gives it `count` rows, numbered from 0 on the left, of which it holds those of `held`:
    /// `cell` gives what stands in a cell of a row it holds and a column, or none for a null.
    pub fn rows<Shown: Display>(
        mut self,
        count: usize,
        held: Range<usize>,
        cell: impl Fn(usize, usize) -> Option<Shown> + 'a,
    ) -> Self {
        let cell = move |row, column| {
            let shown = cell(row, column)?;
            let mut start = Cursor::new([0; LONGEST]);
            // the error ends the writing of a longer text, and says no more than that
            let _ = write!(start, "{shown}");
            let end = start.position() as usize;
            Some(String::from_utf8_lossy(&start.get_ref()[..end]).into_owned())
        };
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
