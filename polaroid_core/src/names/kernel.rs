//! A kernel's call: its inputs and kwargs resolved where it stands, then the call made.

use polars::prelude::Expr;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::given::{fits, said};
use super::resolve::settled;
use super::swap::{Scope, Trail, swap};
use super::{Reference, has_reference};
use crate::document::Document;
use crate::fault::caught;
use crate::kernels::Kernels;

/// Returns the expression a kernel's call makes, as JSON, or none while a hole in it is open.
pub(super) fn made(
    call: &Reference,
    document: &Document,
    kernels: &Kernels,
    scope: Scope,
    trail: &mut Trail,
) -> Result<Option<Value>, String> {
    let name = call.name;
    let (schema, make) = match kernels.get(name) {
        Some(Ok((schema, make))) => (schema, make),
        Some(Err(why)) => return Err(format!("`{name}`: {why}")),
        None => return Err(format!("no kernel is called '{name}'")),
    };
    let mut inputs = call
        .inputs
        .unwrap_or_default()
        .to_vec();
    for input in &mut inputs {
        swap(input, document, kernels, scope, trail)?;
    }
    let mut kwargs = Value::Object(
        call.kwargs
            .cloned()
            .unwrap_or_default(),
    );
    settled(
        &mut kwargs,
        document,
        kernels,
        scope,
        trail,
        schema,
        &Value::Null,
    )
    .map_err(|fault| format!("`{name}`: {}", fault.why))?;
    let none = Map::new();
    let given = kwargs
        .as_object()
        .unwrap_or(&none);
    fits(name, schema, given)?;
    if inputs
        .iter()
        .chain([&kwargs])
        .any(has_reference)
    {
        return Ok(None);
    }
    let exprs = inputs
        .iter()
        .enumerate()
        .map(|(row, input)| {
            Expr::deserialize(input).map_err(|_| {
                let said = said(input);
                let row = row + 1;
                format!("`{name}`: input {row} is {said}, where an expression is taken")
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let expression = caught(|| make(&exprs, &kwargs))
        .map_err(|panic| format!("`{name}` panicked: {}", panic.why))?
        .map_err(|refusal| match refusal.at {
            Some(at) => format!("`{name}`: `{}`: {}", at.as_str(), refusal.why),
            None => format!("`{name}`: {}", refusal.why),
        })?;
    serde_json::to_value(expression)
        .map(Some)
        .map_err(|e| format!("`{name}`: its expression cannot be written as JSON: {e}"))
}
