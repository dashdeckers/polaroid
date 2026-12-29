//! The `enabled` of a node: refused where nothing can be handed on, else resolved to true or false.

use serde_json::{Value, json};

use crate::check::flat::{Flat, Kind};
use crate::fault::{Fault, Stage};
use crate::names::{Given, Names, given, resolved, said};
use crate::registry::Registry;

/// Returns the schema of a place that takes true or false.
pub(super) fn flag() -> Value {
    json!({ "type": "boolean" })
}

/// Returns why a node of `block`, which has `ports`, so many inputs and so many outputs, is always
/// enabled, or none where it can be switched off. A use of a group has no ports of its own.
pub fn always_enabled(
    block: &str,
    ports: Option<(usize, usize)>,
) -> Option<String> {
    match ports {
        None => Some("a use of a group is always enabled".to_owned()),
        Some((0, _)) => Some(format!("`{block}` has no input to pass on")),
        Some((_, 1)) => None,
        Some((_, n)) => Some(format!(
            "`{block}` has {n} outputs, and a node that is not enabled has one"
        )),
    }
}

/// Returns whether `flat` is enabled, or why its `enabled` is refused.
pub(super) fn enabled(
    flat: &Flat,
    names: Names,
    registry: &Registry,
    above: Option<&Given>,
) -> Result<bool, Fault> {
    let node = flat.stored;
    let block = node.block.as_str();
    let refused = |why: String| Err(Fault::new(Stage::Args, format!("`enabled`: {why}")));
    if node.enabled == Value::Bool(true) {
        return Ok(true);
    }
    let ports = match (flat.kind, registry.ports(block)) {
        (Kind::Use(..), _) => None,
        (Kind::Block, Some((inputs, outputs))) => Some((inputs.len(), outputs.len())),
        (Kind::Block, None) => return Ok(true),
    };
    if let Some(why) = always_enabled(block, ports) {
        return refused(why);
    }
    let defs = registry.defs();
    let given = given(names, &flat.id, node, above);
    let value = resolved(names, &given, above, &node.enabled, &flag(), defs);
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
