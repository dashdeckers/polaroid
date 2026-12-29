//! The rows of the newest revision, and what is answered from them: a page, and cells as text.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, Mutex, PoisonError};

use polaroid_core::{Fault, FrameId};
use polars::prelude::{AnyValue, DataFrame, PolarsResult};

use crate::answer::{Answer, Rows};

/// The rows of the newest revision, shared so that a page is answered while the next one runs.
#[derive(Clone, Default)]
pub(crate) struct Reader(Arc<Mutex<Held>>);

/// The revision of the collects held, and what each frame gave: its rows, or none where it failed.
#[derive(Default)]
struct Held {
    revision: u64,
    rows: HashMap<FrameId, Result<DataFrame, Fault>>,
}

impl Reader {
    /// Holds what the frames of a collect at `revision` gave, beside those of the same revision
    /// and in place of those of another.
    pub(crate) fn hold(
        &self,
        revision: u64,
        rows: HashMap<FrameId, Result<DataFrame, Fault>>,
    ) {
        let mut held = self.held();
        if held.revision != revision {
            held.rows.clear();
        }
        held.revision = revision;
        held.rows
            .extend(rows);
    }

    /// Lets go of all rows.
    pub(crate) fn clear(&self) {
        *self.held() = Held::default();
    }

    /// Returns the rows of `frame` from `from`, at most `len` of them, of the newest revision.
    pub(crate) fn rows(
        &self,
        frame: FrameId,
        from: usize,
        len: usize,
    ) -> Answer {
        let held = self.held();
        match held.of(&frame) {
            Ok(rows) => Answer::Rows(Rows {
                revision: held.revision,
                rows: rows.slice(from as i64, len),
                frame,
                from,
            }),
            Err(why) => Answer::Refused(why),
        }
    }

    /// Returns the cells of `frame` in `rows` and `columns` as lines of tabs, headed by the names.
    pub(crate) fn copy(
        &self,
        frame: &FrameId,
        rows: Range<usize>,
        columns: &[String],
    ) -> Answer {
        let cells = self
            .held()
            .of(frame)
            .and_then(|held| {
                held.select(columns)
                    .map_err(|e| e.to_string())
            })
            .map(|cells| cells.slice(rows.start as i64, rows.len()));
        let cells = match cells {
            Ok(cells) => cells,
            Err(why) => return Answer::Refused(why),
        };
        let line = |row: usize| {
            let cells: Vec<String> = cells
                .columns()
                .iter()
                .map(|column| cell(column.get(row)))
                .collect();
            cells.join("\t")
        };
        // one cell alone is copied bare, without the name of its column over it
        let header = (cells.height() * cells.width() != 1).then(|| columns.join("\t"));
        let lines: Vec<String> = header
            .into_iter()
            .chain((0..cells.height()).map(line))
            .collect();
        Answer::Copied(lines.join("\n"))
    }

    /// Returns what is held, also after a thread panicked while it held it.
    fn held(&self) -> std::sync::MutexGuard<'_, Held> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl Held {
    /// Returns the rows the newest revision gave of `frame`, or that it gave none.
    fn of(
        &self,
        frame: &FrameId,
    ) -> Result<&DataFrame, String> {
        self.rows
            .get(frame)
            .and_then(|gave| gave.as_ref().ok())
            .ok_or_else(|| {
                format!("'{frame}' has no rows: no collect of the file as it stands gave any")
            })
    }
}

/// Returns `value` as the text of a cell, with nothing for null.
fn cell(value: PolarsResult<AnyValue>) -> String {
    match value {
        Ok(AnyValue::Null) | Err(_) => String::new(),
        Ok(value) => value
            .str_value()
            .into_owned(),
    }
}
