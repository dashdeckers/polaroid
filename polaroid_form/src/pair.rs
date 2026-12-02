//! A pair: two numbers of one track, drawn as one slider with two handles.

use polaroid_core::schema::json_type;
use serde_json::{Number as Json, Value};

use crate::field::Control;
use crate::number::{Bound, Number};
use crate::schema::drawn;

/// Returns the pair of a tuple of two numbers alike that have both bounds or allow a few numbers.
pub(crate) fn pair(
    defs: &Value,
    schema: &Value,
) -> Option<Control> {
    let [low, high] = &schema["prefixItems"].as_array()?[..] else {
        return None;
    };
    let (low, high) = (drawn(defs, low), drawn(defs, high));
    let stops = low["enum"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|stop| {
            stop.as_number()
                .cloned()
        })
        .collect::<Option<Vec<Json>>>()?;
    let end = |pick: fn(f64, f64) -> f64| {
        let at = stops
            .iter()
            .filter_map(Json::as_f64)
            .reduce(pick)?;
        Some(Bound { at, is_out: false })
    };
    let number = Number::of(low);
    let track = Number {
        is_whole: number.is_whole
            || (!stops.is_empty()
                && stops
                    .iter()
                    .all(|stop| !stop.is_f64())),
        least: number
            .least
            .or(end(f64::min)),
        most: number
            .most
            .or(end(f64::max)),
        ..number
    };
    let is_alike = low["enum"] == high["enum"] && number == Number::of(high);
    let is_numbers = !stops.is_empty() || matches!(json_type(low), "integer" | "number");
    let is_pair = is_alike
        && is_numbers
        && track
            .least
            .is_some()
        && track.most.is_some();
    is_pair.then_some(Control::Pair(track, stops))
}
