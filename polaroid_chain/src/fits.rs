//! The methods offered at a place: those called on what stands there, or the functions.

use polaroid_builtins::{Method, Methods};

/// The methods picked most, which are offered first.
const FIRST: [&str; 3] = ["pl.col", "pl.lit", "alias"];

/// Returns the methods that are called on an expression, or the functions where not
/// `is_called`: those picked most, then each namespace in turn, its own first.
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
        (!FIRST.contains(&label.as_str()), label.contains('.'), label)
    });
    fits
}
