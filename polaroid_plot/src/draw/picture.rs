//! The picture of one row, by the code the block runs for each row.

use polaroid_core::{Refusal, caught};
use polars::prelude::{DataFrame, Schema};

use super::{Row, figure, prepared};
use crate::image::image;
use crate::shapes::Shapes;
use crate::spec::Plot;

/// Returns the picture of `row` of `rows` over `columns` as the block draws it, a panic refused.
pub fn picture(
    plot: &Plot,
    columns: &Schema,
    rows: &DataFrame,
    row: usize,
) -> Result<Vec<u8>, Refusal> {
    if row >= rows.height() {
        return Err(Refusal::of(format!(
            "there is no row {row} of {}",
            rows.height()
        )));
    }
    guarded(|| {
        let (shapes, keys) = prepared(plot, columns, rows)?;
        let read = Row::read(&shapes, |name| rows.column(name), row, keys)?;
        pictured(plot, &shapes, &read)
    })
}

/// Returns the image of the figure of `row`.
pub(crate) fn pictured(
    plot: &Plot,
    shapes: &Shapes,
    row: &Row,
) -> Result<Vec<u8>, Refusal> {
    figure(plot, shapes, row).and_then(|figure| image(plot, &figure))
}

/// Returns what `work` gives, a panic in it refused with its text.
pub(crate) fn guarded(work: impl FnOnce() -> Result<Vec<u8>, Refusal>) -> Result<Vec<u8>, Refusal> {
    caught(work)
        .map_err(|panic| Refusal::of(format!("a panic while drawing: {}", panic.why)))
        .and_then(|drawn| drawn)
}
