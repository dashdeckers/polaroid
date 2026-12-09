//! The table of an open card: the columns of the frame it shows, and the rows held of it.

use polaroid_core::FrameId;
use polaroid_work::Rows;
use polars::prelude::{DataType, PlSmallStr};

use super::Output;
use crate::Told;

/// The table of a card: the frame it is of, its columns, and its rows where they are held.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub frame: FrameId,
    /// The name and the kind of each column, and whether its cells are numbers.
    pub columns: Vec<(String, String, bool)>,
    /// How many rows the frame has, and the page held of them; none until a kept frame ran.
    pub rows: Option<(usize, Rows)>,
    /// Whether its rows are of an older file than the one shown.
    pub is_old: bool,
}

impl Table {
    /// Returns the table of `output` at `revision`: none until its columns are told.
    pub(super) fn new(
        output: &Output,
        told: &Told,
        revision: u64,
    ) -> Option<Table> {
        let frame = output
            .path
            .as_ref()?;
        // only a kept frame is collected, and what is let go shows its columns alone
        let collected = told
            .collected
            .as_ref()
            .filter(|_| output.is_kept);
        let head = collected.and_then(|collected| {
            collected
                .frames
                .get(frame)?
                .as_ref()
                .ok()
        });
        let checked = || {
            told.check
                .as_ref()?
                .shown
                .get(&frame.node)?
                .outputs
                .get(&frame.output)?
                .as_ref()
                .ok()
        };
        let columns = head
            .map(|head| &head.columns)
            .or_else(checked)?;
        let column = |(name, kind): (&PlSmallStr, &DataType)| {
            let is_numeric = kind.is_primitive_numeric();
            (name.to_string(), kind.to_string(), is_numeric)
        };
        let rows = head.and_then(|head| {
            let rows = told
                .rows
                .get(frame)?;
            Some((head.height, rows.clone()))
        });
        Some(Table {
            frame: frame.clone(),
            columns: columns
                .iter()
                .map(column)
                .collect(),
            rows,
            is_old: collected.is_some_and(|collected| collected.revision != revision),
        })
    }
}
