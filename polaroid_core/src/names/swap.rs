//! Swapping each reference for what it names, in a scope that says what fills a hole.

use std::collections::HashMap;

use serde_json::{Map, Value};

use super::given::Given;
use super::kernel::made;
use super::literal::literal;
use super::named::named;
use super::part::meant;
use super::{Kind, Names, Reference, key, lifted, reference};

/// The scope that fills the holes a swap meets.
#[derive(Clone, Copy)]
pub(super) enum Scope<'a> {
    /// No function or group: a hole is refused.
    Outside,
    /// A function checked alone: its holes stay open.
    Alone,
    /// A call: each hole gets what the call gives it.
    Call(&'a Map<String, Value>),
    /// A node: each hole gets what the node gives, or else what the use above it gives.
    Node(&'a Given, Option<&'a Given>),
}

/// The names being resolved, to catch circles, and the names already resolved with their values.
#[derive(Default)]
pub(super) struct Trail {
    pub(super) chain: Vec<String>,
    pub(super) done: HashMap<(Kind, String, String), Value>,
}

/// Swaps each reference in `value` for what it names.
pub(super) fn swap(
    value: &mut Value,
    names: Names,
    scope: Scope,
    trail: &mut Trail,
) -> Result<(), String> {
    if let Some((kind, named)) = lifted(value).map(|named| (named.kind, named.to_string())) {
        if matches!(kind, Kind::Expression | Kind::Kernel) {
            return Err(format!(
                "`{named}` is an expression, and a literal takes a value"
            ));
        }
        let Some(plain) = value.get_mut("Literal") else {
            return Ok(());
        };
        swap(plain, names, scope, trail)?;
        let is_open = reference(plain).is_some();
        if !is_open {
            *value = literal(plain, &named)?;
        }
        return Ok(());
    }
    let Some(reference) = reference(value) else {
        if let Some(key) = key(value) {
            return Err(format!("{value} holds `{key}`, and is no reference"));
        }
        return match value {
            Value::Array(items) => items
                .iter_mut()
                .try_for_each(|item| swap(item, names, scope, trail)),
            Value::Object(fields) => fields
                .values_mut()
                .try_for_each(|field| swap(field, names, scope, trail)),
            _ => Ok(()),
        };
    };
    let swapped = match reference.kind {
        Kind::Hole => filled(&reference, scope)?,
        Kind::Expression | Kind::Value => Some(named(&reference, names, scope, trail)?),
        Kind::Kernel => made(&reference, names, scope, trail)?,
    };
    if let Some(swapped) = swapped {
        *value = swapped;
    }
    Ok(())
}

/// Fills a hole from `scope` with the part it reads, or returns none if the hole stays open.
fn filled(
    hole: &Reference,
    scope: Scope,
) -> Result<Option<Value>, String> {
    let name = hole.name;
    let given = match scope {
        Scope::Outside => {
            return Err(format!(
                "`{hole}` is a hole, and stands in no function or group"
            ));
        }
        Scope::Alone => return Ok(None),
        Scope::Call(given) => given
            .get(name)
            .ok_or_else(|| format!("`${name}` is not given"))?,
        Scope::Node(own, above) => match (own.holes.get(name), above) {
            (Some(Ok(given)), _) => given,
            (Some(Err(why)), _) => return Err(format!("`${name}`: {why}")),
            (None, Some(above)) => match above
                .holes
                .get(name)
            {
                Some(Ok(given)) => given,
                Some(Err(_)) => {
                    return Err(format!("`${name}`: what `{}` gives is faulty", above.by));
                }
                None => return Err(format!("`${name}` is not given by `{}`", above.by)),
            },
            (None, None) => return Err(format!("`${name}` is not given")),
        },
    };
    let is_open = reference(given).is_some();
    match is_open {
        true => Ok(Some(given.clone())),
        false => meant(given, hole).map(Some),
    }
}
