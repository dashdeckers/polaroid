//! Lengths of windows read from Polars' texts, and the index column the windows are laid on.

use polaroid_core::{Input, Refusal};
use polars::prelude::{
    Duration,
    Expr,
    LazyFrame,
    PlSmallStr,
    Schema,
    ensure_duration_matches_dtype,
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
