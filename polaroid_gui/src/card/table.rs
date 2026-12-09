//! The table of an open card: the frame it shows, drawn by the toolkit's table.

use iced::{Element, Widget};
use polaroid_iced::table::{Heading, table as drawn};
use polars::prelude::{AnyValue, DataFrame};

use super::Message;
use crate::Card;

/// Returns the table of `card` and the least height that shows it; none where it has no table.
pub fn table(card: &Card) -> Option<(Element<'_, Message>, f32)> {
    let shown = card
        .table
        .as_ref()?;
    let headings = shown
        .columns
        .iter()
        .map(heading)
        .collect();
    let table = drawn(headings)
        .key(&shown.frame)
        .dimmed(shown.is_faded);
    let table = match &shown.rows {
        Some((count, held)) => {
            let rows = &held.rows;
            let to = held.from + rows.height();
            table.rows(*count, held.from..to, move |row, column| {
                cell(rows, row - held.from, column)
            })
        }
        None => table,
    };
    let least = table.least();
    let table = table.map(Message::Asked);
    Some((table.boxed(), least))
}

/// Returns what heads a column of this name and kind.
fn heading((name, kind, is_numeric): &(String, String, bool)) -> Heading<'_> {
    Heading {
        name,
        kind,
        is_numeric: *is_numeric,
    }
}

/// Returns the text of the cell of `rows` at `row` and `column`, with nothing for null.
fn cell(
    rows: &DataFrame,
    row: usize,
    column: usize,
) -> String {
    let value = rows
        .columns()
        .get(column)
        .and_then(|column| column.get(row).ok());
    match value {
        None | Some(AnyValue::Null) => String::new(),
        Some(value) => value
            .str_value()
            .into_owned(),
    }
}
