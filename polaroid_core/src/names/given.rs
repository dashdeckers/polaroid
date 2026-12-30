//! The `with` of a node or a use, and the checks of what a call gives a function and of defaults.

use indexmap::IndexMap;
use serde_json::{Map, Value, json};

use super::cast::Taken;
use super::holes::{hole_names, holes_of, object};
use super::{Names, has_reference};
use crate::document::{Group, Node};
use crate::fault::{Fault, Pointer, Stage};
use crate::id::{Name, NodeId};
use crate::schema::{self, expr_defs};

/// The holes that the `with` of a node or a use fills: each resolved value, or why it failed.
#[derive(Clone, Debug, PartialEq)]
pub struct Given {
    /// The node whose `with` it is.
    pub(super) by: NodeId,
    pub(super) holes: IndexMap<String, Result<Value, String>>,
}

impl Given {
    /// Returns the `with` of `node` as written, with no entry resolved.
    pub(crate) fn written(node: &Node) -> Given {
        let holes = node
            .with
            .iter()
            .map(|(hole, given)| (hole.clone(), Ok(given.clone())))
            .collect();
        Given {
            by: node.id.clone(),
            holes,
        }
    }

    /// Returns each hole with what it is given as one object, or none if an entry did not resolve.
    pub(crate) fn resolved(&self) -> Option<Value> {
        self.holes
            .iter()
            .map(|(hole, given)| Some((hole.clone(), given.clone().ok()?)))
            .collect::<Option<Map<String, Value>>>()
            .map(Value::Object)
    }

    /// Returns it with the group's default for each hole it leaves out.
    pub(crate) fn defaulted(
        mut self,
        group: &Group,
    ) -> Given {
        for (hole, default) in &group.defaults {
            self.holes
                .entry(hole.clone())
                .or_insert_with(|| Ok(default.clone()));
        }
        self
    }
}

/// Checks that a use of the group `name` gives each hole with no default, nothing else, resolved.
pub fn gives(
    name: &Name,
    group: &Group,
    given: &Given,
) -> Result<(), Fault> {
    let refused = |why: String| Err(Fault::new(Stage::Args, why));
    let holes = hole_names(group);
    if let Some(hole) = holes
        .iter()
        .find(|hole| {
            !given
                .holes
                .contains_key(**hole)
                && !group
                    .defaults
                    .contains_key(**hole)
        })
    {
        return refused(format!("`{name}` takes `{hole}`, which is not given"));
    }
    if let Some(entry) = given
        .holes
        .keys()
        .find(|entry| !holes.contains(&entry.as_str()))
    {
        return refused(format!("`{name}` takes no `{entry}`"));
    }
    let faulty = given
        .holes
        .iter()
        .find_map(|(hole, given)| {
            given
                .as_ref()
                .err()
                .map(|why| (hole, why))
        });
    match faulty {
        Some((hole, why)) => refused(format!("`${hole}`: {why}")),
        None => Ok(()),
    }
}

/// Checks each default of `group` in order: plain JSON, of the kind its hole in `holes` takes.
pub(crate) fn defaults(
    group: &Group,
    holes: &Value,
    defs: &Value,
) -> Result<(), Fault> {
    let open = json!({ "type": "object", "properties": holes["properties"] });
    let at = Pointer::from("").join("defaults");
    group
        .defaults
        .iter()
        .try_for_each(|(hole, default)| {
            let alone = Map::from_iter([(hole.clone(), default.clone())]);
            let why = match has_reference(default) {
                true => Err(format!(
                    "`defaults`: `{hole}` has a reference key, and a default is plain JSON"
                )),
                false => fits("defaults", &open, defs, &alone),
            };
            why.map_err(|why| Fault {
                at: Some(at.join(hole)),
                ..Fault::new(Stage::Args, why)
            })
        })
}

/// Checks that a call of the function `name` gives each hole the kind it takes, and nothing else.
pub(super) fn called(
    names: Names,
    name: &str,
    given: &Map<String, Value>,
) -> Result<(), String> {
    let holes = holes_of(names, name, &mut Vec::new()).map_err(|(_, why)| why)?;
    fits(name, &object(&holes), expr_defs(), given)
}

/// Checks that `given` has what the object `schema` requires, each of its kind, and nothing else.
pub(super) fn fits(
    name: &str,
    schema: &Value,
    defs: &Value,
    given: &Map<String, Value>,
) -> Result<(), String> {
    let schema = schema::open(defs, schema);
    let none = Map::new();
    let places = schema["properties"]
        .as_object()
        .unwrap_or(&none);
    let required: Vec<&str> = schema["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let unlisted = required
        .iter()
        .copied()
        .filter(|place| !places.contains_key(*place));
    let anything = json!({});
    for place in places
        .keys()
        .map(String::as_str)
        .chain(unlisted)
    {
        let Some(given) = given.get(place) else {
            if required.contains(&place) {
                return Err(format!("`{name}` takes `{place}`, which is not given"));
            }
            continue;
        };
        let kind = places
            .get(place)
            .unwrap_or(&anything);
        let taken = Taken::of(defs, kind);
        let is_open = has_reference(given);
        let is_null = given.is_null() && schema::takes_null(defs, kind);
        if !is_open && !is_null && !taken.takes(given) {
            return Err(format!(
                "`{name}`: `{place}` is {}, where {taken} is taken",
                said(given)
            ));
        }
    }
    let extra = &schema["additionalProperties"];
    let takes_more = *extra == true || extra.is_object() || !schema["properties"].is_object();
    match given
        .keys()
        .find(|key| !takes_more && !places.contains_key(*key))
    {
        Some(unknown) => Err(format!("`{name}` takes no `{unknown}`")),
        None => Ok(()),
    }
}

/// Returns why a call or a node of `name` is refused for giving more inputs than it `takes`.
pub(crate) fn too_many(
    name: &str,
    takes: usize,
    given: usize,
) -> String {
    let inputs = match takes {
        1 => "input",
        _ => "inputs",
    };
    format!("`{name}` takes {takes} {inputs}, and {given} are given")
}

/// Says `value` in words: the number 5, the text "x", a list, an object, or its JSON.
pub(crate) fn said(value: &Value) -> String {
    match value {
        Value::Number(number) => format!("the number {number}"),
        Value::String(text) => format!("the text {text:?}"),
        Value::Array(_) => "a list".to_owned(),
        Value::Object(_) => "an object".to_owned(),
        plain => plain.to_string(),
    }
}
