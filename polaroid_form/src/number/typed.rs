//! A number as a person types it.

use serde_json::Number as Json;

use super::{Number, written};

/// Reads what a person typed: the number to write, or why it is none yet.
pub fn read(
    text: &str,
    number: &Number,
) -> Result<Json, String> {
    let typed = text.trim();
    let none = || format!("`{typed}` is no number");
    if let Ok(whole) = typed.parse::<u64>() {
        return written(whole.into(), number).ok_or_else(none);
    }
    if let Ok(whole) = typed.parse::<i64>() {
        return written(whole.into(), number).ok_or_else(none);
    }
    // a comma is the point of a number that is not whole and has no point
    let pointed = match number.is_whole || typed.contains('.') {
        true => typed.to_owned(),
        false => typed.replacen(',', ".", 1),
    };
    let read = pointed
        .parse::<f64>()
        .ok()
        .filter(|read| read.is_finite())
        .ok_or_else(none)?;
    let is_lost = read == 0.0 && pointed.contains(|digit: char| ('1'..='9').contains(&digit));
    if is_lost {
        return Err(format!("`{typed}` is too small to write"));
    }
    match number.is_whole {
        true if read.fract() != 0.0 => Err(format!("`{typed}` is no whole number")),
        true if read.abs() >= 2f64.powi(53) => Err(format!("`{typed}` is too large to write so")),
        true => Ok((read as i64).into()),
        false => Json::from_f64(read + 0.0).ok_or_else(none),
    }
}
