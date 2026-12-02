//! A number field: how what a person types, drags or slides is read and written.

use serde_json::{Number as Json, Value};

/// A bound of a number field: the number, and whether the number itself is out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bound {
    pub at: f64,
    pub is_out: bool,
}

/// A number field as its schema says it: whole or not, its bounds and its step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Number {
    pub is_whole: bool,
    pub least: Option<Bound>,
    pub most: Option<Bound>,
    pub step: Option<f64>,
}

impl Number {
    /// Returns the number field that `schema` describes, by its type, bounds and `multipleOf`.
    pub fn of(schema: &Value) -> Number {
        let bound = |closed: &str, open: &str| {
            let at = |key: &str, is_out| {
                let at = schema[key].as_f64()?;
                Some(Bound { at, is_out })
            };
            at(open, true).or_else(|| at(closed, false))
        };
        Number {
            is_whole: schema["type"] == "integer",
            least: bound("minimum", "exclusiveMinimum"),
            most: bound("maximum", "exclusiveMaximum"),
            step: schema["multipleOf"]
                .as_f64()
                .filter(|step| *step > 0.0),
        }
    }

    /// Returns the bound that `value` is past, as a person reads it: "at least 0".
    pub fn refuses(
        &self,
        value: f64,
    ) -> Option<String> {
        let said = |bound: Bound, closed: &str, open: &str| match bound.is_out {
            true => format!("{open} {}", bound.at),
            false => format!("{closed} {}", bound.at),
        };
        let low = self
            .least
            .filter(|least| value < least.at || (least.is_out && value == least.at))
            .map(|least| said(least, "at least", "more than"));
        let high = self
            .most
            .filter(|most| value > most.at || (most.is_out && value == most.at))
            .map(|most| said(most, "at most", "less than"));
        low.or(high)
    }

    /// Returns the step of a handle that starts at `began`: the field's, or a tenth of its size.
    fn step_from(
        &self,
        began: f64,
    ) -> f64 {
        let own = match (self.is_whole, began == 0.0) {
            (true, _) => 1.0,
            (false, true) => 0.1,
            (false, false) => 10f64.powf(
                began
                    .abs()
                    .log10()
                    .floor()
                    - 1.0,
            ),
        };
        self.step
            .unwrap_or(own)
    }

    /// Returns `began` moved by `steps` of `step`, held at the last number its bounds allow.
    fn moved(
        &self,
        began: f64,
        steps: f64,
        step: f64,
    ) -> f64 {
        let places = decimals(step).max(decimals(began));
        let at = |steps: f64| rounded(began + steps * step, places);
        let wanted = at(steps);
        let held = |bound: Bound, last: f64| match bound.is_out {
            true => at(last),
            false => bound.at,
        };
        let moved = match (self.least, self.most) {
            (Some(least), _) if wanted <= least.at => {
                held(least, ((least.at - began) / step).floor() + 1.0)
            }
            (_, Some(most)) if wanted >= most.at => {
                held(most, ((most.at - began) / step).ceil() - 1.0)
            }
            _ => wanted,
        };
        match self.refuses(moved) {
            Some(_) => began,
            None => moved,
        }
    }
}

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
    // a number that is not whole starts on the whole number of the side it moves to
    let from = match (number.is_whole, steps < 0) {
        (true, true) => from.ceil(),
        (true, false) => from.floor(),
        (false, _) => from,
    };
    let moved = number.moved(from, steps as f64, number.step_from(from));
    written(
        Json::from_f64(moved + 0.0).unwrap_or_else(|| began.clone()),
        number,
    )
    .unwrap_or_else(|| began.clone())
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
    written(
        Json::from_f64(moved + 0.0).unwrap_or_else(|| 0.into()),
        number,
    )
    .unwrap_or_else(|| 0.into())
}

/// Returns `read` as the field writes it: whole in a whole field, a float in any other.
fn written(
    read: Json,
    number: &Number,
) -> Option<Json> {
    match (number.is_whole, read.as_f64()) {
        (true, Some(float)) if read.is_f64() => Some((float as i64).into()),
        (false, Some(float)) => Json::from_f64(float),
        _ => Some(read),
    }
}

/// Returns `number` with at most `places` decimals, within the 15 digits a float keeps.
fn rounded(
    number: f64,
    places: usize,
) -> f64 {
    let first = match number == 0.0 {
        true => 0.0,
        false => number
            .abs()
            .log10()
            .floor(),
    };
    let places = places.min((14.0 - first).max(0.0) as usize);
    format!("{number:.places$}")
        .parse()
        .unwrap_or(number)
}

/// Returns how many decimals `number` is written with.
fn decimals(number: f64) -> usize {
    let written = format!("{number}");
    written
        .split_once('.')
        .map_or(0, |(_, decimals)| decimals.len())
}
