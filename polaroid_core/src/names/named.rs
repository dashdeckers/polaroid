//! A named expression or value resolved, once for each set of things it is given.

use polars::prelude::Expr;
use serde::Deserialize;
use serde_json::Value;

use super::given::called;
use super::part::meant;
use super::swap::{Scope, Trail, swap};
use super::{Kind, Names, Reference, circle, has_reference};

/// Resolves a named expression or value, once for each set of things it is given.
pub(super) fn named(
    reference: &Reference,
    names: Names,
    scope: Scope,
    trail: &mut Trail,
) -> Result<Value, String> {
    let name = reference.name;
    if let Some(at) = trail
        .chain
        .iter()
        .position(|named| named == name)
    {
        return Err(circle(
            trail
                .chain
                .iter()
                .skip(at)
                .map(String::as_str)
                .chain([name]),
        ));
    }
    let is_value = reference.kind == Kind::Value;
    let document = names.document;
    let (kind, entries) = match is_value {
        true => ("value", &document.values),
        false => ("expression", &document.expressions),
    };
    let Some(body) = entries.get(name) else {
        let by = trail.chain.last();
        let by = by.map_or_else(String::new, |by| format!("`{by}`: "));
        return Err(format!("{by}no {kind} is called '{name}'"));
    };
    let mut given = reference
        .with
        .cloned()
        .unwrap_or_default();
    for argument in given.values_mut() {
        swap(argument, names, scope, trail)?;
    }
    let done = (
        reference.kind,
        name.to_owned(),
        Value::Object(given.clone()).to_string(),
    );
    let resolved = match trail
        .done
        .get(&done)
    {
        Some(resolved) => resolved.clone(),
        None => {
            let inner = match is_value {
                true => Scope::Outside,
                false => {
                    called(names, name, &given)?;
                    Scope::Call(&given)
                }
            };
            let mut resolved = body.clone();
            trail
                .chain
                .push(name.to_owned());
            let swapped = swap(&mut resolved, names, inner, trail);
            trail.chain.pop();
            swapped?;
            if !is_value && let Some(why) = unread(name, &resolved) {
                return Err(why);
            }
            trail
                .done
                .insert(done, resolved.clone());
            resolved
        }
    };
    match is_value {
        true => meant(&resolved, reference),
        false => Ok(resolved),
    }
}

/// Returns why `body` of the expression `name` is no Polars expression, once no reference is left.
pub(crate) fn unread(
    name: &str,
    body: &Value,
) -> Option<String> {
    if has_reference(body) {
        return None;
    }
    let e = Expr::deserialize(body).err()?;
    Some(format!("`{name}` is no expression: {e}"))
}
