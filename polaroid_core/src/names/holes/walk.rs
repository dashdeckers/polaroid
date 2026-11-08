//! The walk that finds each hole of a value, with the schema of each place it is at.

use serde_json::{Value, json};

use super::{Places, holes_of};
use crate::document::Document;
use crate::fault::Pointer;
use crate::names::cast::Taken;
use crate::names::{Kind, lifted, reference};
use crate::schema;

/// Walks a function or a block's args, and collects each hole with the schemas of its places.
pub(super) struct Walk<'a> {
    pub(super) document: &'a Document,
    /// The `$defs` that the schemas of the places point into.
    pub(super) defs: &'a Value,
    /// The functions being walked; one that is met again counts as having no holes.
    pub(super) seen: &'a mut Vec<String>,
    pub(super) found: &'a mut Places,
}

impl Walk<'_> {
    /// Adds each hole in `value`, given the schema of its place if it is known.
    pub(super) fn stand(
        &mut self,
        value: &Value,
        schema: Option<&Value>,
        at: &Pointer,
    ) -> Result<(), (Pointer, String)> {
        if let Some(hole) = lifted(value).filter(|hole| hole.kind == Kind::Hole) {
            return self.place(hole.name, anything(), &at.join("Literal"));
        }
        let inner = |key: &str| schema.and_then(|schema| schema::step(self.defs, schema, key));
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
        let taken = Taken::of(self.defs, &schema);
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
            .map(|schema| Taken::of(self.defs, schema))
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
pub(super) fn anything() -> Value {
    json!({})
}
