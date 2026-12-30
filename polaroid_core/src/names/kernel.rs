//! A kernel's call: its inputs and kwargs resolved where it stands, and then the call itself.

use polars::prelude::Expr;
use serde::Deserialize;
use serde_json::{Value, json};

use super::given::{fits, said, too_many};
use super::resolve::settled;
use super::swap::{Scope, Trail, swap};
use super::{Names, Reference, has_reference, reference};
use crate::fault::caught;

/// Returns the expression a kernel's call makes, as JSON, or none while a hole in it is open.
pub(super) fn made(
    call: &Reference,
    names: Names,
    scope: Scope,
    trail: &mut Trail,
) -> Result<Option<Value>, String> {
    let name = call.name;
    let (takes, make) = match names
        .kernels
        .get(name)
    {
        Some(Ok((takes, make))) => (takes, make),
        Some(Err(why)) => return Err(format!("`{name}`: {why}")),
        None => {
            let (plugin, function) = name
                .split_once('.')
                .unwrap_or((name, ""));
            let its = format!("{plugin}.");
            let is_there = names
                .kernels
                .list()
                .any(|(name, _)| name.starts_with(&its));
            return Err(match is_there {
                true => format!("the plugin `{plugin}` has no function `{function}`"),
                false => format!("no plugin `{plugin}` with functions is found"),
            });
        }
    };
    let mut inputs = call
        .inputs
        .unwrap_or_default()
        .to_vec();
    if inputs.len() > takes.inputs.len() {
        return Err(too_many(name, takes.inputs.len(), inputs.len()));
    }
    inputs.resize(takes.inputs.len(), Value::Null);
    for (input, place) in inputs
        .iter_mut()
        .zip(&takes.inputs)
    {
        if input.is_null() {
            return Err(format!("`{name}` takes `{place}`, which is not given"));
        }
        swap(input, names, scope, trail)?;
    }
    let mut kwargs = call
        .kwargs
        .cloned()
        .unwrap_or_else(|| json!({}));
    let schema = &takes.kwargs;
    let defs = &schema["$defs"];
    settled(&mut kwargs, names, scope, trail, schema, defs)
        .map_err(|fault| format!("`{name}`: {}", fault.why))?;
    if reference(&kwargs).is_none() {
        let is_expression = kwargs.is_object() && Expr::deserialize(&kwargs).is_ok();
        let Some(given) = kwargs
            .as_object()
            .filter(|_| !is_expression)
        else {
            let said = if is_expression {
                "an expression".to_owned()
            } else {
                said(&kwargs)
            };
            return Err(format!(
                "`{name}`: `kwargs` is {said}, where an object is taken"
            ));
        };
        fits(name, schema, defs, given)?;
    }
    if inputs
        .iter()
        .chain([&kwargs])
        .any(has_reference)
    {
        return Ok(None);
    }
    let exprs = inputs
        .iter()
        .zip(&takes.inputs)
        .map(|(input, place)| {
            Expr::deserialize(input).map_err(|_| {
                let said = said(input);
                format!("`{name}`: `{place}` is {said}, where an expression is taken")
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let written = caught(|| make(&exprs, &kwargs).map(serde_json::to_value))
        .map_err(|panic| format!("`{name}` panicked: {}", panic.why))?
        .map_err(|refusal| match refusal.at {
            Some(at) => format!("`{name}`: `{}`: {}", at.as_str(), refusal.why),
            None => format!("`{name}`: {}", refusal.why),
        })?;
    written
        .map(Some)
        .map_err(|e| format!("`{name}`: its expression cannot be written as JSON: {e}"))
}
