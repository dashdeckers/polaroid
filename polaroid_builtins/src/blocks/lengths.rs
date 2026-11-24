//! Lengths of windows read from Polars' texts, and the index the windows are laid on and its order.

use polaroid_core::{Input, Refusal};
use polars::prelude::{
    Column,
    Duration,
    Expr,
    LazyFrame,
    PlSmallStr,
    PolarsError,
    Schema,
    col,
    ensure_duration_matches_dtype,
    lit,
};

/// Reads a length as Polars writes it, such as `1h30m`, or `10i` for ten steps of the index.
pub(super) fn length(
    text: &str,
    at: &str,
) -> Result<Duration, Refusal> {
    Duration::try_parse(text).map_err(|_| {
        let why = format!(
            "{text:?} is not a length; Polars writes one as 1h30m, or 10i for ten steps of an \
             index of whole numbers"
        );
        Refusal::at(at, why)
    })
}

/// Reads the length of a window, which must be more than zero.
pub(super) fn window(
    text: &str,
    at: &str,
) -> Result<Duration, Refusal> {
    let length = length(text, at)?;
    if length.is_zero() || length.negative() {
        let why = format!("{text:?} is not a window: its length must be more than zero");
        return Err(Refusal::at(at, why));
    }
    Ok(length)
}

/// Adds `index` to the frame unless it is a column, and checks it and the lengths against its type.
pub(super) fn indexed(
    input: &Input,
    index: &Expr,
    lengths: &[(&str, Duration)],
) -> Result<(LazyFrame, PlSmallStr), Refusal> {
    let field = index
        .to_field(&input.columns)
        .map_err(|why| Refusal::at("/index_column", why.to_string()))?;
    for (name, length) in lengths {
        ensure_duration_matches_dtype(*length, field.dtype(), name)
            .map_err(|why| Refusal::at(&format!("/{name}"), why.to_string()))?;
    }
    let frame = match index {
        Expr::Column(_) => input.frame.clone(),
        _ => input
            .frame
            .clone()
            .with_column(index.clone()),
    };
    Ok((frame, field.name().clone()))
}

/// Refuses an aggregation named like a column the window makes, which Polars' run cannot add.
pub(super) fn apart(
    aggs: &[Expr],
    columns: &Schema,
    made: &[&str],
) -> Result<(), Refusal> {
    let names = aggs
        .iter()
        .map(|agg| agg.to_field(columns));
    for (place, name) in names.enumerate() {
        if let Ok(field) = name
            && made.contains(
                &field
                    .name()
                    .as_str(),
            )
        {
            let why = format!(
                "the window makes a column `{}` already: give this aggregation another name with \
                 an alias",
                field.name()
            );
            return Err(Refusal::at(&format!("/aggs/{place}"), why));
        }
    }
    Ok(())
}

/// Stops the run where the index of a window block without keys goes down, which Polars misses.
pub(super) fn ordered(
    frame: LazyFrame,
    index: &PlSmallStr,
    keys: &[Expr],
    block: &str,
) -> LazyFrame {
    let why = format!("`{index}` goes down here: sort the frame by it before `{block}`");
    let index = col(index.clone());
    match keys.is_empty() {
        true => frame.filter(rising(index.clone(), index.cum_max(false), why)),
        false => frame,
    }
}

/// Returns a filter of all rows that stops the run with `why` where `index` is below `highest`.
pub(super) fn rising(
    index: Expr,
    highest: Expr,
    why: String,
) -> Expr {
    let stop = move |kept: Column| match kept.bool()?.all() {
        true => Ok(kept),
        false => Err(PolarsError::ComputeError(why.clone().into())),
    };
    index
        .gt_eq(highest)
        .fill_null(lit(true))
        .map(stop, |_, field| Ok(field.clone()))
}
