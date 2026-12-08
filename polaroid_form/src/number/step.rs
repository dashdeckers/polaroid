//! A number moved by a notch of the wheel or of an arrow key, as it is typed.

use super::{Number, decimals};

/// Returns the number typed as `text` moved by `steps`, as it is typed: a step is the field's
/// own, or one of the last digit typed, and the bounds of the field hold it. None where `text`
/// is no number in plain digits, or none the field takes.
pub fn stepped(
    text: &str,
    steps: i64,
    number: &Number,
) -> Option<String> {
    let typed = text.trim();
    let digits = typed
        .strip_prefix('-')
        .unwrap_or(typed);
    let (whole, fraction) = digits
        .split_once('.')
        .unwrap_or((digits, ""));
    let is_digits = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|digit| digit.is_ascii_digit())
    };
    // a point is followed by digits, and a whole field takes none
    let is_taken = is_digits(whole)
        && match digits.contains('.') {
            true => is_digits(fraction) && !number.is_whole,
            false => true,
        };
    let from: f64 = typed
        .parse()
        .ok()
        .filter(|_| is_taken)?;
    let step = number
        .step
        .unwrap_or(10f64.powi(-(fraction.len() as i32)));
    let moved = number.moved(from, steps as f64, step);
    let places = fraction
        .len()
        .max(decimals(step));
    // never `-0`
    Some(format!("{:.places$}", moved + 0.0))
}
