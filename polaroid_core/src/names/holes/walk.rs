//! The walk that finds each hole of a value, with the schema of each place it is at.

use serde_json::{Value, json};

use super::{Places, holes_of};
use crate::fault::Pointer;
use crate::names::cast::Taken;
use crate::names::{Kind, Names, Reference, lifted, reference};
use crate::schema::{self, EXPR};

/// Walks a function or a block's args, and collects each hole with the schemas of its places.
pub(super) struct Walk<'a> {
    pub(super) names: Names<'a>,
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
                let callee = holes_of(self.names, call.name, self.seen)?;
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
            (Some(call), _) if call.kind == Kind::Kernel => self.kernel(&call, at),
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

    /// Adds each hole in a kernel's call: an input takes an expression, a kwarg its schema.
    fn kernel(
        &mut self,
        call: &Reference,
        at: &Pointer,
    ) -> Result<(), (Pointer, String)> {
        let inputs = json!({ "type": "array", "items": { "$ref": EXPR } });
        let kwargs = self
            .names
            .kernels
            .get(call.name)
            .and_then(|made| made.as_ref().ok())
            .map(|(takes, _)| schema::alone(&takes.kwargs["$defs"], &takes.kwargs));
        let given = call
            .kwargs
            .unwrap_or(&Value::Null);
        self.stand(&json!(call.inputs), Some(&inputs), &at.join("inputs"))?;
        self.stand(given, kwargs.as_ref(), &at.join("kwargs"))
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
