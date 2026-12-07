//! The edits the canvas makes of what its board tells: a place or a size kept, an input wired.

use polaroid_edit::Edit;
use polaroid_iced::Wire;
use serde_json::json;

use super::Lies;
use crate::{Card, Shown};

/// Returns the edit that puts `values` at the places `at` of the node of `card`, in whole numbers.
pub fn whole(
    card: &Card,
    at: [&str; 2],
    values: [f32; 2],
) -> Edit {
    let put = |(at, value): (&str, f32)| card.put(at, Some(json!(value.round() as i64)));
    let puts = at
        .into_iter()
        .zip(values)
        .map(put);
    Edit::All(puts.collect())
}

/// Returns the edit that has the input where `wire` ends read the frame it starts from.
pub fn wired(
    shown: &Shown,
    wire: &Wire<Lies>,
) -> Option<Edit> {
    let ((from, output), (to, input)) = (&wire.from, &wire.to);
    let frame = &shown
        .cards
        .get(&from.key()?)?
        .outputs
        .get(*output)?
        .frame;
    let to = shown
        .cards
        .get(&to.key()?)?;
    Some(to.put(&format!("/inputs/{input}"), Some(json!(frame))))
}
