//! The rows of the newest revision, and what is answered from them: a page, and cells as text.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, Mutex, PoisonError};

use polaroid_core::{Fault, FrameId};
use polars::prelude::DataFrame;

use crate::answer::{Answer, Rows};
use crate::cell::Cell;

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

    /// Returns the cells of `frame` in `rows` and `columns` as lines of tabs, headed by the names,
    /// each in full.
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
        // one cell alone is copied bare, without the name of its column over it
        let is_alone = cells.shape() == (1, 1);
        // a tab, a line break or a first quote would be read as the end of a cell or its start
        let quoted = |text: String| {
            let is_cut = text.starts_with('"') || text.contains(['\t', '\n', '\r']);
            match is_cut && !is_alone {
                true => format!("\"{}\"", text.replace('"', "\"\"")),
                false => text,
            }
        };
        let line = |row: usize| {
            let cells: Vec<String> = cells
                .columns()
                .iter()
                .map(|column| {
                    let cell = column
                        .get(row)
                        .ok()
                        .and_then(Cell::new);
                    quoted(cell.map_or_else(String::new, |cell| cell.to_string()))
                })
                .collect();
            cells.join("\t")
        };
        let names: Vec<String> = columns
            .iter()
            .cloned()
            .map(quoted)
            .collect();
        let header = (!is_alone).then(|| names.join("\t"));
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
