//! The methods offered at a place: those called on what stands there, or the functions.

use polaroid_builtins::{Method, Methods};

/// What is offered before what, each by how it starts as it is written: `@` is a name of the
/// file, and what is empty is any method of no namespace. The rest comes after them all.
const ORDER: [&str; 9] = [
    "pl.col", "pl.lit", "alias", "@", "", "pl.", "str.", "dt.", "list.",
];

/// Returns how many of the groups of `ORDER` are offered before what reads as `label`.
pub fn rank(label: &str) -> usize {
    ORDER
        .iter()
        .position(|first| match first.is_empty() {
            true => !label.contains('.'),
            false => label.starts_with(first),
        })
        .unwrap_or(ORDER.len())
}

/// Returns the one of `offered` that Polars has for the operator `typed`: `gt` for `>`.
pub fn operator<'a>(
    offered: &'a [Method],
    typed: &str,
) -> Option<&'a Method> {
    // what Polars says of such a method shows the operator between what it stands between
    let shown = format!("operator `expr {} ", typed.trim());
    offered
        .iter()
        .find(|method| matches!(method.doc(), Some(doc) if doc.says.contains(&shown)))
}

/// Returns the methods that are called on an expression, or the functions where not
/// `is_called`, in their `ORDER` and then by name.
pub fn fits(
    methods: &Methods,
    is_called: bool,
) -> Vec<&Method> {
    let mut fits: Vec<&Method> = methods
        .all()
        .filter(|method| {
            method
                .receiver
                .is_some()
                == is_called
        })
        .collect();
    fits.sort_by_cached_key(|method| {
        let label = method.to_string();
        (rank(&label), label)
    });
    fits
}
