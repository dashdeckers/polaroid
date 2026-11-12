//! Reading: each node's args resolved and read into its block, its `enabled`, each use's `with`.

mod enabled;
mod holes;

use indexmap::IndexMap;
use serde_json::Value;

use self::enabled::enabled;
use super::flat::{Flat, Found, Kind};
use super::path;
use crate::document::{Document, Group, Node};
use crate::fault::{Fault, Pointer, Stage};
use crate::id::Name;
use crate::kernels::Kernels;
use crate::names::{Given, given, gives, reference, resolve};
use crate::registry::{Erased, Registry};

/// One node after reading: its resolved args, the block they read into, and whether it is enabled.
pub(super) struct Typed {
    pub(super) args: Option<Value>,
    pub(super) block: Option<Erased>,
    pub(super) enabled: bool,
}

impl Default for Typed {
    /// Returns a node with no args and no block, which is enabled.
    fn default() -> Typed {
        Typed {
            args: None,
            block: None,
            enabled: true,
        }
    }
}

/// The result of reading: each node by its place, the faults found, and the holes of each group.
pub(super) struct Read {
    pub(super) nodes: Vec<Typed>,
    pub(super) faults: Found,
    pub(super) holes: IndexMap<Name, Result<Value, Fault>>,
}

/// Reads every node in the unfolded order, so that each use comes before the nodes under it.
pub(super) fn read(
    nodes: &[Flat],
    document: &Document,
    registry: &Registry,
    kernels: &Kernels,
) -> Read {
    let mut read = Read {
        nodes: Vec::new(),
        faults: Found::new(),
        holes: holes::holes(document, registry, kernels),
    };
    let mut passed: Vec<Option<Given>> = Vec::new();
    for (at, flat) in nodes
        .iter()
        .enumerate()
    {
        let above = flat
            .parent
            .and_then(|parent| {
                passed
                    .get(parent)?
                    .as_ref()
            });
        let (typed, fault, given) = match flat.kind {
            Kind::Use(name, group) => {
                let given = given(document, kernels, &flat.id, flat.stored, above);
                let fault = used(flat.stored, name, group, &given, &read.holes);
                let typed = Typed {
                    args: given.resolved(),
                    ..Typed::default()
                };
                (typed, fault, Some(given))
            }
            Kind::Block => {
                let (typed, fault) = block(flat, document, registry, kernels, above);
                (typed, fault, None)
            }
        };
        let on = enabled(flat, document, registry, kernels, above);
        read.nodes
            .push(Typed {
                enabled: !matches!(on, Ok(false)),
                ..typed
            });
        read.faults.extend(
            fault
                .or(on.err())
                .map(|fault| (at, fault)),
        );
        passed.push(given);
    }
    read
}

/// Returns the first fault of a use: args of its own, a faulty group, or what its `with` gives.
fn used(
    node: &Node,
    name: &Name,
    group: &Group,
    given: &Given,
    holes: &IndexMap<Name, Result<Value, Fault>>,
) -> Option<Fault> {
    let has_args = node
        .args
        .as_object()
        .is_none_or(|args| !args.is_empty());
    if has_args {
        let why = "a use has no args: what it gives stands in `with`";
        return Some(Fault {
            at: Some("".into()),
            ..Fault::new(Stage::Args, why)
        });
    }
    match holes.get(name) {
        Some(Err(fault)) => Some(Fault::new(Stage::Args, format!("`{name}`: {}", fault.why))),
        _ => gives(name, group, given).err(),
    }
}

/// Resolves the args of a node and reads them into its block; an unknown block is not read.
fn block(
    flat: &Flat,
    document: &Document,
    registry: &Registry,
    kernels: &Kernels,
    above: Option<&Given>,
) -> (Typed, Option<Fault>) {
    let node = flat.stored;
    let Some(schema) = registry.schema(&node.block) else {
        return (Typed::default(), None);
    };
    let args = match resolve(
        document,
        kernels,
        &flat.id,
        node,
        schema,
        registry.defs(),
        above,
    ) {
        Ok(args) => args,
        Err(fault) => return (Typed::default(), Some(fault)),
    };
    let (block, fault) = match registry.read(&node.block, &args) {
        Ok(block) => {
            let refused = refused(&block).map(|why| Fault::new(Stage::Args, why));
            (Some(block), refused)
        }
        Err(fault) => {
            let at = fault
                .at
                .clone()
                .map(|at| cut(&node.args, at));
            (None, Some(Fault { at, ..fault }))
        }
    };
    let typed = Typed {
        args: Some(args),
        block,
        enabled: true,
    };
    (typed, fault)
}

/// Returns why `block`'s target is refused, if it is not a relative path in the output directory.
fn refused(block: &Erased) -> Option<String> {
    path::target(block.target()?.0).err()
}

/// Cuts `at` back to the reference it passes through, which is the arg a person can edit.
fn cut(
    args: &Value,
    at: Pointer,
) -> Pointer {
    let mut value = args;
    let mut kept = Pointer::from("");
    let keys: Vec<String> = at.keys().collect();
    for key in keys {
        if reference(value).is_some() {
            return kept;
        }
        let next = match value {
            Value::Object(fields) => fields.get(&key),
            Value::Array(items) => key
                .parse::<usize>()
                .ok()
                .and_then(|row| items.get(row)),
            _ => None,
        };
        let Some(next) = next else {
            return at;
        };
        value = next;
        kept = kept.join(&key);
    }
    at
}
