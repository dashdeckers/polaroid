//! Lengths of windows read from Polars' texts, and the index column the windows are laid on.

use polaroid_core::{Input, Refusal};
use polars::prelude::{Duration, Expr, LazyFrame, ensure_duration_matches_dtype};

/// Reads a length as Polars writes it, such as `1h30m`, or `10i` for ten rows.
pub(super) fn length(
    text: &str,
    at: &str,
) -> Result<Duration, Refusal> {
    Duration::try_parse(text).map_err(|_| {
        let why = format!("`{text}` is no length, such as 1h30m, or 10i for ten rows");
        Refusal::at(at, why)
    })
}

/// Reads the length of a window, refused unless above nothing, on which Polars panics or stops.
pub(super) fn window(
    text: &str,
    at: &str,
) -> Result<Duration, Refusal> {
    let length = length(text, at)?;
    if length.is_zero() || length.negative() {
        let why = format!("`{text}` is no length above nothing, which a window takes");
        return Err(Refusal::at(at, why));
    }
    Ok(length)
}

/// Returns the frame with `index` added and its column, refusing what Polars refuses at the run.
pub(super) fn indexed<const N: usize>(
    input: Input,
    index: &Expr,
    lengths: [(&str, Duration); N],
) -> Result<(LazyFrame, Expr), Refusal> {
    let field = index
        .to_field(&input.columns)
        .map_err(|why| Refusal::at("/index_column", why.to_string()))?;
    // no length, which Polars takes on every type of index it takes at all
    let mut nothing = Duration::new(0);
    nothing.parsed_int = false;
    for (name, length) in [("index_column", nothing)]
        .into_iter()
        .chain(lengths)
    {
        ensure_duration_matches_dtype(length, field.dtype(), name)
            .map_err(|why| Refusal::at(&format!("/{name}"), why.to_string()))?;
    }
    let column = Expr::Column(field.name().clone());
    match index {
        Expr::Column(_) => Ok((input.frame, column)),
        _ => Ok((
            input
                .frame
                .with_column(index.clone()),
            column,
        )),
    }
}
