//! Where a fault is said: on the line of its place, or of the nearest place drawn above it.

use polaroid_core::Pointer;

use crate::field::Field;

/// Returns the row of `form` a fault at `at` is said on: its own, or the nearest above, or the top.
pub fn nearest(
    form: &[Field],
    at: &Pointer,
) -> usize {
    let keys: Vec<String> = at.keys().collect();
    let above = |field: &Field| {
        let own: Vec<String> = field
            .at
            .keys()
            .collect();
        keys.starts_with(&own)
            .then_some(own.len())
    };
    form.iter()
        .enumerate()
        .filter_map(|(row, field)| Some((above(field)?, row)))
        .max()
        .map_or(0, |(_, row)| row)
}
