//! What is kept over the whole frame: the values of a hue or facet, or the two ends of a ramp.

use polars::prelude::{ExplodeOptions, Expr, col, lit};

use super::Kept;

/// Returns the expression of each of `kept`, named by its index: its texts once each, or two ends.
pub(crate) fn kept(kept: &[Kept]) -> Vec<Expr> {
    let flat = ExplodeOptions {
        empty_as_null: false,
        keep_nulls: false,
    };
    kept.iter()
        .enumerate()
        .map(|(i, one)| {
            let values =
                (0..one.depth).fold(col(one.name.clone()), |values, _| values.explode(flat));
            let values = match one.ends {
                false => values.unique_stable(),
                true => ends(values),
            };
            values
                .implode(true)
                .alias(i.to_string())
        })
        .collect()
}

/// Returns the least of `values`, the least above 0, for a log ramp, and the greatest.
fn ends(values: Expr) -> Expr {
    let positive = values
        .clone()
        .filter(
            values
                .clone()
                .gt(lit(0.0)),
        )
        .min();
    values
        .clone()
        .min()
        .append(positive, false)
        .append(values.max(), false)
}
