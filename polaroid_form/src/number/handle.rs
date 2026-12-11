//! A number moved by hand: by the steps of a dragged handle, or along a slider.

use serde_json::Number as Json;

use super::Number;

/// Returns the number `steps` handle steps from where the drag began.
pub fn nudged(
    began: &Json,
    steps: i64,
    number: &Number,
) -> Json {
    if steps == 0 {
        return began.clone();
    }
    let from = began
        .as_f64()
        .unwrap_or_default();
    // in a whole field, from between two the first step lands on the whole one ahead
    let from = match (number.is_whole, steps < 0) {
        (true, true) => from.ceil(),
        (true, false) => from.floor(),
        (false, _) => from,
    };
    let moved = number.moved(from, steps as f64, number.step_from(from));
    number.writes(moved, began.clone())
}

/// Returns the number a slider stands for at `share` of its way between the field's bounds.
pub fn slid(
    share: f64,
    number: &Number,
) -> Json {
    let (Some(least), Some(most)) = (number.least, number.most) else {
        return 0.into();
    };
    let step = number
        .step
        .unwrap_or_else(|| match number.is_whole {
            true => 1.0,
            false => 10f64.powf(
                (most.at - least.at)
                    .abs()
                    .log10()
                    .floor()
                    - 2.0,
            ),
        });
    let steps = (share.clamp(0.0, 1.0) * (most.at - least.at) / step).round();
    let moved = number.moved(least.at, steps, step);
    let moved = match number.refuses(moved) {
        Some(_) => number.moved(least.at, 1.0, step),
        None => moved,
    };
    number.writes(moved, 0.into())
}
