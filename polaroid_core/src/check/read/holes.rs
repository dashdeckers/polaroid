//! The holes of each group, each typed by its place in the args of a block of the group.

use std::collections::HashMap;

use indexmap::IndexMap;
use recursive::recursive;
use serde_json::Value;

use super::enabled::flag;
use crate::document::{Document, Group, Node};
use crate::fault::{Fault, Pointer, Stage};
use crate::id::Name;
use crate::kernels::Kernels;
use crate::names::{self, Given, Places};
use crate::registry::Registry;

/// A walk over the groups that types the holes of each group once.
struct Typing<'a> {
    document: &'a Document,
    registry: &'a Registry,
    kernels: &'a Kernels,
    /// The groups on the way down; a use of one of them closes a circle.
    chain: Vec<&'a Name>,
    /// The holes of each group typed so far, as the schema of an object.
    done: HashMap<&'a Name, Result<Value, Fault>>,
}

/// Returns the holes of every group as the schema of an object, each group checked alone.
pub(super) fn holes(
    document: &Document,
    registry: &Registry,
    kernels: &Kernels,
) -> IndexMap<Name, Result<Value, Fault>> {
    let mut typing = Typing {
        document,
        registry,
        kernels,
        chain: Vec::new(),
        done: HashMap::new(),
    };
    for name in document
        .groups
        .keys()
    {
        typing.group(name);
    }
    document
        .groups
        .keys()
        .filter_map(|name| {
            Some((
                name.clone(),
                typing
                    .done
                    .remove(name)?,
            ))
        })
        .collect()
}

impl<'a> Typing<'a> {
    /// Types the holes of the group `name`, unless that is done.
    #[recursive]
    fn group(
        &mut self,
        name: &'a Name,
    ) {
        let document = self.document;
        let Some(group) = document
            .groups
            .get(name)
            .filter(|_| {
                !self
                    .done
                    .contains_key(name)
            })
        else {
            return;
        };
        self.chain
            .push(name);
        let mut found = Places::new();
        let walked = group
            .nodes
            .iter()
            .enumerate()
            .try_for_each(|(i, node)| {
                let at = Pointer::from("")
                    .join("nodes")
                    .join(&i.to_string());
                self.node(node, &at, &mut found)
            });
        self.chain.pop();
        let holes = walked.map(|()| names::object(&names::typed(names::hole_names(group), &found)));
        self.done
            .insert(name, holes);
    }

    /// Adds to `found` each hole that `node` leaves to its group, with the schema of its place.
    fn node(
        &mut self,
        node: &'a Node,
        at: &Pointer,
        found: &mut Places,
    ) -> Result<(), Fault> {
        let (document, registry, kernels) = (self.document, self.registry, self.kernels);
        let defs = registry.defs();
        let with_at = |key: &str| {
            at.join("with")
                .join(key)
        };
        names::alone(document, kernels, &node.args, &at.join("args"))?;
        names::alone(document, kernels, &node.enabled, &at.join("enabled"))?;
        for (key, given) in &node.with {
            names::alone(document, kernels, given, &with_at(key))?;
        }
        let roots = match document
            .groups
            .get_key_value(node.block.as_str())
        {
            Some((inner, group)) => self
                .used(inner, group, node)
                .map_err(|why| Fault {
                    at: Some(at.clone()),
                    ..Fault::new(Stage::Args, why)
                })?,
            None => {
                let flag = flag();
                let mut own = Places::new();
                for (key, value, schema) in [
                    ("args", &node.args, registry.schema(&node.block)),
                    ("enabled", &node.enabled, Some(&flag)),
                ] {
                    let at = at.join(key);
                    names::stand(document, kernels, defs, value, schema, &at, &mut own)?;
                    let open = names::blanked(value, &node.with);
                    names::stand(document, kernels, defs, &open, schema, &at, found)?;
                }
                let given = own
                    .iter()
                    .map(|(hole, _)| hole.as_str());
                names::object(&names::typed(given, &own))
            }
        };
        node.with
            .iter()
            .try_for_each(|(key, given)| {
                let root = roots["properties"].get(key);
                names::stand(document, kernels, defs, given, root, &with_at(key), found)
            })
    }

    /// Returns the holes of the group `inner` that `node` uses, or why that use is refused.
    fn used(
        &mut self,
        inner: &'a Name,
        group: &Group,
        node: &Node,
    ) -> Result<Value, String> {
        if let Some(on) = self
            .chain
            .iter()
            .position(|on| *on == inner)
        {
            let way = self
                .chain
                .iter()
                .skip(on);
            return Err(names::circle(way.chain([&inner])));
        }
        self.group(inner);
        let holes = match self.done.get(inner) {
            Some(Err(fault)) => return Err(format!("`{inner}`: {}", fault.why)),
            Some(Ok(holes)) => holes.clone(),
            None => Value::Null,
        };
        names::gives(inner, group, &Given::written(node)).map_err(|fault| fault.why)?;
        Ok(holes)
    }
}
