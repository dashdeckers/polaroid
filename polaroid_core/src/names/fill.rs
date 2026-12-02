//! Filling the holes of a value with what they are given, as a file writes it.

use serde_json::{Map, Value};

use super::literal::literal;
use super::part::meant;
use super::{Kind, Reference, lifted, reference};

/// Fills each hole of `value` that `given` gives, as a file writes it, and leaves any other name.
pub fn fill(
    value: &mut Value,
    given: &Map<String, Value>,
) -> Result<(), String> {
    if let Some(named) = lifted(value).map(|named| named.to_string()) {
        let Some(plain) = value.get_mut("Literal") else {
            return Ok(());
        };
        fill(plain, given)?;
        if reference(plain).is_none() {
            *value = literal(plain, &named)?;
        }
        return Ok(());
    }
    let filled = reference(value)
        .filter(|hole| hole.kind == Kind::Hole)
        .and_then(|hole| Some(written(given.get(hole.name)?, &hole)))
        .transpose()?;
    match (filled, &mut *value) {
        (Some(filled), _) => *value = filled,
        (None, Value::Array(items)) => items
            .iter_mut()
            .try_for_each(|item| fill(item, given))?,
        (None, Value::Object(fields)) => fields
            .values_mut()
            .try_for_each(|field| fill(field, given))?,
        _ => {}
    }
    Ok(())
}

/// Returns what `hole` reads of `given`: its part, or the name that `given` is, reading that part.
fn written(
    given: &Value,
    hole: &Reference,
) -> Result<Value, String> {
    let Some(named) = reference(given) else {
        return meant(given, hole);
    };
    let takes_part = matches!(named.kind, Kind::Value | Kind::Hole) && named.part.is_none();
    let mut whole = given.clone();
    match hole.at {
        "" => {}
        at if takes_part => whole["at"] = format!("{}{at}", named.at).into(),
        _ => {
            return Err(format!(
                "`{hole}` reads a part of `{named}`, which no name writes"
            ));
        }
    }
    Ok(whole)
}
