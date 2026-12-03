//! What a runner answers from the rows it holds: a page of a frame, and cells as text.

use std::ops::Range;

use polaroid_core::FrameId;
use polars::prelude::{AnyValue, DataFrame, PolarsResult};

use crate::answer::{Answer, Rows};
use crate::worker::Worker;

impl Worker {
    /// Returns the rows of `frame` from `from`, at most `len` of them, of the newest collect.
    pub(crate) fn rows(
        &self,
        frame: FrameId,
        from: usize,
        len: usize,
    ) -> Answer {
        match self.held(&frame) {
            Ok(rows) => Answer::Rows(Rows {
                revision: self
                    .collected
                    .revision,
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
            .held(frame)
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
        // one cell alone is copied bare, as the old table copied it
        let header = (cells.height() * cells.width() != 1).then(|| columns.join("\t"));
        let lines: Vec<String> = header
            .into_iter()
            .chain((0..cells.height()).map(line))
            .collect();
        Answer::Copied(lines.join("\n"))
    }

    /// Returns the rows the newest collect gave of `frame`, or that it gave none.
    fn held(
        &self,
        frame: &FrameId,
    ) -> Result<&DataFrame, String> {
        self.collected
            .rows
            .get(frame)
            .ok_or_else(|| format!("'{frame}' has no rows: the newest collect gave none of it"))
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
