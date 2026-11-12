//! The `enabled` of a node: refused where nothing can be handed on, else resolved to true or false.

use serde_json::{Value, json};

use crate::check::flat::{Flat, Kind};
use crate::document::Document;
use crate::fault::{Fault, Stage};
use crate::kernels::Kernels;
use crate::names::{Given, given, resolved, said};
use crate::registry::Registry;

/// Returns the schema of a place that takes true or false.
pub(super) fn flag() -> Value {
    json!({ "type": "boolean" })
}

/// Returns whether `flat` is enabled, or why its `enabled` is refused.
pub(super) fn enabled(
    flat: &Flat,
    document: &Document,
    registry: &Registry,
    kernels: &Kernels,
    above: Option<&Given>,
) -> Result<bool, Fault> {
    let node = flat.stored;
    let block = node.block.as_str();
    let refused = |why: String| Err(Fault::new(Stage::Args, format!("`enabled`: {why}")));
    if node.enabled == Value::Bool(true) {
        return Ok(true);
    }
    if let Kind::Use(..) = flat.kind {
        return refused("a use of a group is always enabled".to_owned());
    }
    let Some((inputs, outputs)) = registry.ports(block) else {
        return Ok(true);
    };
    match (inputs.len(), outputs.len()) {
        (0, _) => return refused(format!("`{block}` has no input to pass on")),
        (_, 1) => {}
        (_, n) => {
            return refused(format!(
                "`{block}` has {n} outputs, and a node that is not enabled has one"
            ));
        }
    }
    let defs = registry.defs();
    let given = given(document, kernels, &flat.id, node, above);
    let value = resolved(
        document,
        kernels,
        &given,
        above,
        &node.enabled,
        &flag(),
        defs,
    );
    match value {
        Ok(Value::Bool(enabled)) => Ok(enabled),
        Ok(other) => Err(Fault::new(
            Stage::Args,
            format!(
                "`enabled` is {}, where true or false is taken",
                said(&other)
            ),
        )),
        Err(fault) => refused(fault.why),
    }
}
