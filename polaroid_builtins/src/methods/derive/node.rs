//! The node a row's call makes: its receiver and inputs found by their marks, and its options.

use polaroid_core::Pointer;
use polars::prelude::{Expr, col};
use serde_json::Value;

use super::{Built, arg};
use crate::methods::Arg;

/// A node with its marks taken out: where its receiver and inputs are, each now null.
pub(super) struct Slots {
    pub(super) node: Value,
    pub(super) receiver: Option<Pointer>,
    pub(super) inputs: Vec<Arg>,
}

/// Returns the node `call` makes of columns named as marks: `\0` and the place of each.
pub(super) fn marked<const N: usize, B: Built>(
    call: fn(Expr, [Expr; N]) -> B
) -> Result<Value, String> {
    let mark = |place: usize| col(format!("\0{place}"));
    let built = call(mark(0), std::array::from_fn(|i| mark(i + 1)))
        .built()
        .map_err(|e| e.to_string())?;
    serde_json::to_value(&built).map_err(|e| e.to_string())
}

impl Slots {
    /// Takes the marks out of `node`; an input `*x` is a list of its own, `?x` the last of one.
    pub(super) fn taken(
        mut node: Value,
        inputs: &[&str],
    ) -> Result<Slots, String> {
        let mut found = Vec::new();
        take(&mut node, &Pointer::from(""), &mut found);
        found.sort_by_key(|(place, _)| *place);
        let receiver = match found.first() {
            Some((0, _)) => Some(found.remove(0).1),
            _ => None,
        };
        let places: Vec<usize> = found
            .iter()
            .map(|(place, _)| *place)
            .collect();
        if !places
            .iter()
            .copied()
            .eq(1..=inputs.len())
        {
            return Err("the node does not have each input once".into());
        }
        let mut slots = Vec::new();
        for (name, (_, at)) in inputs
            .iter()
            .zip(found)
        {
            let (name, at, is_variadic) = match name.strip_prefix('*') {
                None => (*name, at, false),
                Some(name) => {
                    let list = alone(&mut node, &at).ok_or("a `*` input is not alone in a list")?;
                    (name, list, true)
                }
            };
            let (name, is_optional) = match name.strip_prefix('?') {
                None => (name, false),
                Some(name) => {
                    last(&mut node, &at).ok_or("a `?` input is not the last of a list")?;
                    (name, true)
                }
            };
            slots.push(arg(name, at, is_variadic, is_optional));
        }
        Ok(Slots {
            node,
            receiver,
            inputs: slots,
        })
    }

    /// Checks whether the part at `at` is the receiver or an input, or has one in it.
    pub(super) fn holds(
        &self,
        at: &str,
    ) -> bool {
        self.receiver
            .iter()
            .chain(
                self.inputs
                    .iter()
                    .map(|input| &input.at),
            )
            .filter_map(|slot| {
                slot.as_str()
                    .strip_prefix(at)
            })
            .any(|rest| rest.is_empty() || rest.starts_with('/'))
    }
}

/// Nulls each marked column in `value`, noting its place and its pointer from `at`.
fn take(
    value: &mut Value,
    at: &Pointer,
    found: &mut Vec<(usize, Pointer)>,
) {
    let place = value["Column"]
        .as_str()
        .and_then(|name| name.strip_prefix('\0'))
        .and_then(|place| place.parse().ok());
    if let Some(place) = place {
        found.push((place, at.clone()));
        *value = Value::Null;
        return;
    }
    match value {
        Value::Object(fields) => fields
            .iter_mut()
            .for_each(|(key, value)| take(value, &at.join(key), found)),
        Value::Array(items) => items
            .iter_mut()
            .enumerate()
            .for_each(|(i, value)| take(value, &at.join(&i.to_string()), found)),
        _ => {}
    }
}

/// Empties the list that the value at `at` is alone in, and returns the list's pointer.
fn alone(
    node: &mut Value,
    at: &Pointer,
) -> Option<Pointer> {
    let (list, _) = at
        .as_str()
        .rsplit_once('/')?;
    let items = node
        .pointer_mut(list)?
        .as_array_mut()?;
    (items.len() == 1).then(|| {
        items.clear();
        Pointer::from(list)
    })
}

/// Takes the value at `at` out of the list it is the last of.
fn last(
    node: &mut Value,
    at: &Pointer,
) -> Option<Value> {
    let (list, index) = at
        .as_str()
        .rsplit_once('/')?;
    let items = node
        .pointer_mut(list)?
        .as_array_mut()?;
    (index.parse::<usize>()
        == Ok(items
            .len()
            .checked_sub(1)?))
    .then(|| items.pop())?
}
