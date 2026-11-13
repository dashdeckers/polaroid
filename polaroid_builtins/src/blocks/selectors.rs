//! Lists of columns and selectors turned into one selector, as Python's Polars turns them.

use polaroid_core::Refusal;
use polars::prelude::{Expr, Selector};

/// Returns `exprs` as one selector: the columns by name in their order, then each selector added.
pub(super) fn selector(
    exprs: &[Expr],
    strict: bool,
    at: &str,
) -> Result<Selector, Refusal> {
    let names = exprs
        .iter()
        .filter_map(|expr| match expr {
            Expr::Column(name) => Some(name.clone()),
            _ => None,
        })
        .collect();
    let named = Selector::ByName { names, strict };
    exprs
        .iter()
        .enumerate()
        .filter(|(_, expr)| !matches!(expr, Expr::Column(_)))
        .try_fold(named, |all, (place, expr)| {
            let one = expr
                .clone()
                .try_into_selector()
                .map_err(|why| Refusal::at(&format!("{at}/{place}"), why.to_string()))?;
            Ok(all | one)
        })
}
