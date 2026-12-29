//! Finding the holes of a function or of a block's args, and the schema each hole takes.

mod walk;

use indexmap::IndexSet;
use serde_json::{Map, Value, json};

use self::walk::{Walk, anything};
use super::{Kind, Names, reference, references};
use crate::document::{Document, Group};
use crate::fault::{Fault, Pointer, Stage};
use crate::kernels::Kernels;
use crate::schema::{EXPR, expr_defs};

/// Each hole in the order it first appears, with the schemas of its places.
pub(crate) type Places = Vec<(String, Vec<Value>)>;

/// Returns the name of each hole in `value`, including those in a call's `with`, once per place.
pub fn holes_in(value: &Value) -> impl Iterator<Item = &str> {
    references(value)
        .filter(|reference| reference.kind == Kind::Hole)
        .map(|hole| hole.name)
}

/// Returns what each hole of `value` takes, in the order they first stand in it: the schemas of
/// its places, where `value` stands under `schema`, whose references lead into `defs`. A hole
/// takes anything where its places say nothing of it, as those among the options of a kernel
/// do, and where it first stands after a place that a check refuses, which ends the walk.
pub fn taken(
    document: &Document,
    defs: &Value,
    schema: &Value,
    value: &Value,
) -> Vec<(String, Value)> {
    let holes: IndexSet<&str> = holes_in(value).collect();
    let names = Names {
        document,
        kernels: &Kernels::default(),
    };
    let mut found = Places::new();
    // where two places take different kinds the check says so, and the first is what is drawn
    let _ = stand(names, defs, value, Some(schema), &"".into(), &mut found);
    typed(holes, &found)
}

/// Adds each hole in `value` at `at` to `found`, with the schema of its place in `schema`.
pub(crate) fn stand(
    names: Names,
    defs: &Value,
    value: &Value,
    schema: Option<&Value>,
    at: &Pointer,
    found: &mut Places,
) -> Result<(), Fault> {
    let mut walk = Walk {
        names,
        defs,
        seen: &mut Vec::new(),
        found,
    };
    walk.stand(value, schema, at)
        .map_err(|(at, why)| Fault {
            at: Some(at),
            ..Fault::new(Stage::Args, why)
        })
}

/// Returns each hole of the function `name` with its schema; none if `name` is already in `seen`.
pub(super) fn holes_of(
    names: Names,
    name: &str,
    seen: &mut Vec<String>,
) -> Result<Vec<(String, Value)>, (Pointer, String)> {
    let Some(body) = names
        .document
        .expressions
        .get(name)
        .filter(|_| {
            !seen
                .iter()
                .any(|on| on == name)
        })
    else {
        return Ok(Vec::new());
    };
    seen.push(name.to_owned());
    let mut found = Places::new();
    let mut walk = Walk {
        names,
        defs: expr_defs(),
        seen,
        found: &mut found,
    };
    walk.stand(body, Some(&json!({ "$ref": EXPR })), &"".into())?;
    seen.pop();
    Ok(found
        .into_iter()
        .map(|(hole, schemas)| (hole, merged(schemas)))
        .collect())
}

/// Returns the holes of a group in first-seen order: those its nodes leave open or use in a `with`.
pub fn hole_names(group: &Group) -> Vec<&str> {
    let mut found = Vec::new();
    for node in &group.nodes {
        let read = holes_in(&node.args)
            .chain(holes_in(&node.enabled))
            .filter(|hole| {
                !node
                    .with
                    .contains_key(*hole)
            })
            .chain(
                node.with
                    .values()
                    .flat_map(holes_in),
            );
        for hole in read {
            if !found.contains(&hole) {
                found.push(hole);
            }
        }
    }
    found
}

/// Returns each of `names` with its schema: the merged schemas of its places in `found`.
pub(crate) fn typed<'a>(
    names: impl IntoIterator<Item = &'a str>,
    found: &Places,
) -> Vec<(String, Value)> {
    names
        .into_iter()
        .map(|name| {
            let schemas = found
                .iter()
                .find(|(hole, _)| hole == name)
                .map(|(_, schemas)| schemas.clone());
            (name.to_owned(), merged(schemas.unwrap_or_default()))
        })
        .collect()
}

/// Merges the schemas of a hole's places: no schema if there are none, an `allOf` if several.
fn merged(schemas: Vec<Value>) -> Value {
    match schemas.as_slice() {
        [] => anything(),
        [one] => one.clone(),
        _ => json!({ "allOf": schemas }),
    }
}

/// Returns the holes as the JSON schema of an object with one required property each.
pub(crate) fn object(holes: &[(String, Value)]) -> Value {
    let required: Vec<&String> = holes
        .iter()
        .map(|(hole, _)| hole)
        .collect();
    let properties: Map<String, Value> = holes
        .iter()
        .cloned()
        .collect();
    json!({ "type": "object", "properties": properties, "required": required })
}

/// Returns the schema of the holes with each default as `default`, and only the others required.
pub(crate) fn defaulted(
    mut holes: Value,
    defaults: &Map<String, Value>,
) -> Value {
    if let Some(properties) = holes
        .get_mut("properties")
        .and_then(Value::as_object_mut)
    {
        for (hole, default) in defaults {
            match properties.get_mut(hole) {
                Some(Value::Object(schema)) => {
                    schema.insert("default".to_owned(), default.clone());
                }
                Some(schema) => *schema = json!({ "default": default }),
                None => {}
            }
        }
    }
    if let Some(required) = holes
        .get_mut("required")
        .and_then(Value::as_array_mut)
    {
        required.retain(|hole| {
            hole.as_str()
                .is_none_or(|hole| !defaults.contains_key(hole))
        });
    }
    holes
}

/// Returns `args` with null for each hole that `with` gives, so that only the open holes are left.
pub(crate) fn blanked(
    args: &Value,
    with: &Map<String, Value>,
) -> Value {
    let is_given =
        reference(args).is_some_and(|hole| hole.kind == Kind::Hole && with.contains_key(hole.name));
    match args {
        _ if is_given => Value::Null,
        Value::Array(items) => items
            .iter()
            .map(|item| blanked(item, with))
            .collect(),
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .map(|(key, field)| (key.clone(), blanked(field, with)))
                .collect(),
        ),
        plain => plain.clone(),
    }
}
