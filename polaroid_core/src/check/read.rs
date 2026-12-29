//! Reading: each node's args resolved and read into its block, its `enabled`, each use's `with`.

mod enabled;
mod holes;

use std::path::Path;

use indexmap::IndexMap;
use serde_json::Value;

pub use self::enabled::always_enabled;
use self::enabled::enabled;
use super::flat::{Flat, Found, Kind};
use super::path;
use crate::document::{Group, Node};
use crate::fault::{Fault, Pointer, Stage};
use crate::id::Name;
use crate::names::{Given, Names, given, gives, reference, resolve};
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
    names: Names,
    registry: &Registry,
    pipeline_directory: Option<&Path>,
) -> Read {
    let mut read = Read {
        nodes: Vec::new(),
        faults: Found::new(),
        holes: holes::holes(names, registry),
    };
    let mut passed: Vec<Option<Given>> = Vec::new();
    for (at, flat) in nodes
        .iter()
        .enumerate()
    {
        let names = Names {
            document: flat.sees,
            ..names
        };
        let above = flat
            .parent
            .and_then(|parent| {
                passed
                    .get(parent)?
                    .as_ref()
            });
        let (typed, fault, given) = match flat.kind {
            Kind::Use(name, group) => {
                let given = given(names, &flat.id, flat.stored, above);
                let given = match read.holes.get(name) {
                    Some(Ok(_)) => given.defaulted(group),
                    _ => given,
                };
                let fault = used(flat.stored, name, group, &given, &read.holes);
                let typed = Typed {
                    args: given.resolved(),
                    ..Typed::default()
                };
                (typed, fault, Some(given))
            }
            Kind::Block => {
                let (typed, fault) = block(flat, names, registry, above, pipeline_directory);
                (typed, fault, None)
            }
        };
        let on = enabled(flat, names, registry, above);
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

/// Returns the first fault of a use: args of its own, a faulty group, or what its `with` yields.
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
    names: Names,
    registry: &Registry,
    above: Option<&Given>,
    pipeline_directory: Option<&Path>,
) -> (Typed, Option<Fault>) {
    let node = flat.stored;
    let Some(schema) = registry.schema(&node.block) else {
        return (Typed::default(), None);
    };
    let args = match resolve(names, &flat.id, node, schema, registry.defs(), above) {
        Ok(args) => args,
        Err(fault) => return (Typed::default(), Some(fault)),
    };
    let beside = pipeline_directory.unwrap_or(Path::new(""));
    let (block, fault) = match registry.read(&node.block, &args, beside) {
        Ok(block) => {
            let refused =
                refused(&block, pipeline_directory).map(|why| Fault::new(Stage::Args, why));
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

/// Returns why a path of `block` is refused: a target outside its directory, or a source that is
/// empty, a URL, or relative where there is no `pipeline_directory`.
fn refused(
    block: &Erased,
    pipeline_directory: Option<&Path>,
) -> Option<String> {
    let target = block
        .target()
        .and_then(|(target, _)| path::target(target).err());
    target.or_else(|| {
        block
            .reads()
            .iter()
            .find_map(|(source, _)| path::local(source, pipeline_directory))
    })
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
