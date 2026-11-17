//! The header row of a sheet: its names, read cell by cell, and no row below it.

use std::collections::HashMap;

use calamine::{Cell, Data, DataRef, Sheets};
use polaroid_core::Refusal;
use polars::prelude::PlSmallStr;

use super::{Book, KINDS, broken};

/// Returns the row of the names and each named column with its name, reading no row below it.
fn named<'a>(
    mut next: impl FnMut() -> Result<Option<Cell<DataRef<'a>>>, Refusal>,
    row: Option<u32>,
) -> Result<(u32, Vec<(u32, PlSmallStr)>), Refusal> {
    let (mut at, mut names, mut seen) = (row, Vec::new(), HashMap::new());
    while let Some(cell) = next()? {
        let (r, c) = cell.get_position();
        if at.is_some_and(|at| r > at) {
            break;
        }
        let name = Data::from(
            cell.get_value()
                .clone(),
        )
        .to_string();
        if name.is_empty() || r < *at.get_or_insert(r) {
            continue;
        }
        let count = seen
            .entry(name.clone())
            .or_insert(0);
        names.push(match *count {
            0 => (c, name.into()),
            n => (c, format!("{name}_duplicated_{}", n - 1).into()),
        });
        *count += 1;
    }
    Ok((at.unwrap_or(0), names))
}

/// Returns the row of the names and the named columns of `sheet`, from its header row alone.
pub(super) fn header(
    book: &mut Book,
    sheet: &str,
    row: Option<u32>,
) -> Result<(u32, Vec<(u32, PlSmallStr)>), Refusal> {
    match book {
        Sheets::Xlsx(book) => {
            let mut cells = book
                .worksheet_cells_reader(sheet)
                .map_err(broken)?;
            named(
                || {
                    cells
                        .next_cell()
                        .map_err(broken)
                },
                row,
            )
        }
        Sheets::Xlsb(book) => {
            let mut cells = book
                .worksheet_cells_reader(sheet)
                .map_err(broken)?;
            named(
                || {
                    cells
                        .next_cell()
                        .map_err(broken)
                },
                row,
            )
        }
        _ => Err(Refusal::at("/path", KINDS)),
    }
}
