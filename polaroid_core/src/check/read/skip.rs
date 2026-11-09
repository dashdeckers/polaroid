//! The `skip` of a node: refused where nothing can be handed on, else resolved to true or false.

use serde_json::{Value, json};

use crate::check::flat::{Flat, Kind};
use crate::document::Document;
use crate::fault::{Fault, Stage};
use crate::names::{Given, resolved, said};
use crate::registry::Registry;

/// Returns the schema of a place that takes true or false.
pub(super) fn flag() -> Value {
    json!({ "type": "boolean" })
}

/// Returns whether `flat` is skipped, or why its `skip` is refused.
pub(super) fn skipped(
    flat: &Flat,
    document: &Document,
    registry: &Registry,
    above: Option<&Given>,
) -> Result<bool, Fault> {
    let node = flat.stored;
    let block = node.block.as_str();
    let refused = |why: String| Err(Fault::new(Stage::Args, format!("`skip`: {why}")));
    if node.skip == Value::Bool(false) {
        return Ok(false);
    }
    if let Kind::Use(..) = flat.kind {
        return refused("a use of a group cannot be skipped".to_owned());
    }
    let Some((inputs, outputs)) = registry.ports(block) else {
        return Ok(false);
    };
    match (inputs.len(), outputs.len()) {
        (0, _) => return refused(format!("`{block}` has no input to pass on")),
        (_, 1) => {}
        (_, n) => {
            return refused(format!(
                "`{block}` has {n} outputs, and a skipped node has one"
            ));
        }
    }
    let defs = registry.defs();
    let skip = match resolved(document, &flat.id, node, &node.skip, &flag(), defs, above) {
        Ok(skip) => skip,
        Err(fault) => return refused(fault.why),
    };
    match skip {
        Value::Bool(skip) => Ok(skip),
        other => Err(Fault::new(
            Stage::Args,
            format!("`skip` is {}, where true or false is taken", said(&other)),
        )),
    }
}
