//! Finding the holes of a function or a group, and the schema each hole takes.

use serde_json::{Map, Value, json};

use super::cast::Taken;
use super::{Kind, lifted, reference, references};
use crate::document::{Document, Group};
use crate::fault::Pointer;
use crate::schema::{self, EXPR, expr_defs};

/// Returns the name of each hole in `value`, including those in a call's `with`, once per place.
pub(super) fn holes_in(value: &Value) -> impl Iterator<Item = &str> {
    references(value)
        .filter(|reference| reference.kind == Kind::Hole)
        .map(|hole| hole.name)
}

/// Returns the holes of a group in first-seen order: those its nodes leave open or use in a `with`.
pub(super) fn hole_names(group: &Group) -> Vec<&str> {
    let mut found = Vec::new();
    for node in &group.nodes {
        let read = holes_in(&node.args)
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

/// A walk through a function that collects each hole with the schemas of its places.
struct Walk<'a> {
    document: &'a Document,
    /// The functions being walked; one that is met again counts as having no holes.
    seen: &'a mut Vec<String>,
    /// Each hole in the order it first appears, with the schemas of its places.
    found: Vec<(String, Vec<Value>)>,
}

/// Returns each hole of the function `name` with its schema; none if `name` is already in `seen`.
pub(super) fn holes_of(
    document: &Document,
    name: &str,
    seen: &mut Vec<String>,
) -> Result<Vec<(String, Value)>, (Pointer, String)> {
    let Some(body) = document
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
    let mut walk = Walk {
        document,
        seen,
        found: Vec::new(),
    };
    walk.stand(body, Some(&json!({ "$ref": EXPR })), &"".into())?;
    let found = walk.found;
    seen.pop();
    Ok(found
        .into_iter()
        .map(|(hole, schemas)| (hole, merged(schemas)))
        .collect())
}

impl Walk<'_> {
    /// Adds each hole in `value`, given the schema of its place if it is known.
    fn stand(
        &mut self,
        value: &Value,
        schema: Option<&Value>,
        at: &Pointer,
    ) -> Result<(), (Pointer, String)> {
        if let Some(hole) = lifted(value).filter(|hole| hole.kind == Kind::Hole) {
            return self.place(hole.name, anything(), &at.join("Literal"));
        }
        let inner = |key: &str| schema.and_then(|schema| schema::step(expr_defs(), schema, key));
        match (reference(value), value) {
            (Some(hole), _) if hole.kind == Kind::Hole => {
                let reads_a_part = !hole.at.is_empty();
                let schema = schema
                    .filter(|_| !reads_a_part)
                    .map_or_else(anything, Value::clone);
                self.place(hole.name, schema, at)
            }
            (Some(call), _) if call.kind == Kind::Expression => {
                let callee = holes_of(self.document, call.name, self.seen)?;
                call.with
                    .into_iter()
                    .flatten()
                    .try_for_each(|(key, given)| {
                        let taken = callee
                            .iter()
                            .find(|(hole, _)| hole == key)
                            .map(|(_, schema)| schema);
                        self.stand(
                            given,
                            taken,
                            &at.join("with")
                                .join(key),
                        )
                    })
            }
            (Some(_), _) => Ok(()),
            (None, Value::Array(items)) => items
                .iter()
                .enumerate()
                .try_for_each(|(row, item)| {
                    let row = row.to_string();
                    self.stand(item, inner(&row), &at.join(&row))
                }),
            (None, Value::Object(fields)) => fields
                .iter()
                .try_for_each(|(key, field)| self.stand(field, inner(key), &at.join(key))),
            (None, _) => Ok(()),
        }
    }

    /// Adds a place of the hole `name`, and refuses it if an earlier place takes another kind.
    fn place(
        &mut self,
        name: &str,
        schema: Value,
        at: &Pointer,
    ) -> Result<(), (Pointer, String)> {
        let taken = Taken::of(expr_defs(), &schema);
        let says_nothing = schema == anything();
        let Some((_, schemas)) = self
            .found
            .iter_mut()
            .find(|(hole, _)| hole == name)
        else {
            let schemas = match says_nothing {
                true => Vec::new(),
                false => vec![schema],
            };
            self.found
                .push((name.to_owned(), schemas));
            return Ok(());
        };
        let before = schemas
            .iter()
            .map(|schema| Taken::of(expr_defs(), schema))
            .find(|before| *before != Taken::Any);
        if let Some(before) = before
            && taken != Taken::Any
            && before != taken
        {
            let why = format!("`${name}` stands where {before} is taken, and where {taken}");
            return Err((at.clone(), why));
        }
        if !says_nothing && !schemas.contains(&schema) {
            schemas.push(schema);
        }
        Ok(())
    }
}

/// Returns the schema that takes anything.
fn anything() -> Value {
    json!({})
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
pub(super) fn object(holes: &[(String, Value)]) -> Value {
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
