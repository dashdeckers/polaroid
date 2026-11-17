//! The holes of each group, each typed by its place in the args of a block of the group.

use std::collections::HashMap;

use indexmap::IndexMap;
use recursive::recursive;
use serde_json::Value;

use super::enabled::flag;
use crate::check::file::whole;
use crate::check::flat::{group, sees};
use crate::document::{Group, Node};
use crate::fault::{Fault, Pointer, Stage};
use crate::id::Name;
use crate::names::{self, Given, Names, Places};
use crate::registry::Registry;

/// A walk over the groups that types the holes of each group once.
struct Typing<'a> {
    names: Names<'a>,
    registry: &'a Registry,
    /// The groups on the way down; a use of one of them closes a circle.
    chain: Vec<&'a Name>,
    /// The holes of each group typed so far, as the schema of an object.
    done: HashMap<&'a Name, Result<Value, Fault>>,
}

/// Returns the holes of every group of the file and then of a plugin, each checked alone.
pub(super) fn holes(
    names: Names,
    registry: &Registry,
) -> IndexMap<Name, Result<Value, Fault>> {
    let mut typing = Typing {
        names,
        registry,
        chain: Vec::new(),
        done: HashMap::new(),
    };
    let groups: Vec<(&Name, &Group)> = names
        .document
        .groups
        .iter()
        .chain(registry.groups())
        .collect();
    for (name, _) in &groups {
        typing.group(name);
    }
    groups
        .into_iter()
        .filter_map(|(name, group)| {
            let holes = typing
                .done
                .remove(name)?;
            Some((
                name.clone(),
                holes.map(|holes| names::defaulted(holes, &group.defaults)),
            ))
        })
        .collect()
}

impl<'a> Typing<'a> {
    /// Types the holes of the group `name` and checks its defaults, unless that is done.
    #[recursive]
    fn group(
        &mut self,
        name: &'a Name,
    ) {
        let Some((_, group)) = group(name.as_str(), false, self.names.document, self.registry)
            .filter(|_| {
                !self
                    .done
                    .contains_key(name)
            })
        else {
            return;
        };
        if let Some(why) = whole(name, group) {
            self.done
                .insert(name, Err(Fault::new(Stage::Graph, why)));
            return;
        }
        let in_plugin = name
            .as_str()
            .contains('.');
        let names = Names {
            document: sees(self.names.document, in_plugin),
            ..self.names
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
                self.node(names, in_plugin, node, &at, &mut found)
            });
        self.chain.pop();
        let holes = walked
            .map(|()| names::object(&names::typed(names::hole_names(group), &found)))
            .and_then(|holes| names::defaults(group, &holes, self.registry.defs()).map(|()| holes));
        self.done
            .insert(name, holes);
    }

    /// Adds to `found` each hole that `node`, seeing `names`, leaves to its group, with its schema.
    fn node(
        &mut self,
        names: Names<'a>,
        in_plugin: bool,
        node: &'a Node,
        at: &Pointer,
        found: &mut Places,
    ) -> Result<(), Fault> {
        let registry = self.registry;
        let defs = registry.defs();
        let with_at = |key: &str| {
            at.join("with")
                .join(key)
        };
        names::alone(names, &node.args, &at.join("args"))?;
        names::alone(names, &node.enabled, &at.join("enabled"))?;
        for (key, given) in &node.with {
            names::alone(names, given, &with_at(key))?;
        }
        let roots = match group(&node.block, in_plugin, self.names.document, registry) {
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
                    names::stand(names, defs, value, schema, &at, &mut own)?;
                    let open = names::blanked(value, &node.with);
                    names::stand(names, defs, &open, schema, &at, found)?;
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
                names::stand(names, defs, given, root, &with_at(key), found)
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
