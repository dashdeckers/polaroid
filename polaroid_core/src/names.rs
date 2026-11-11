//! Names in args: what `{"$expr": ..}`, `{"$value": ..}` and a hole `{"$arg": ..}` mean.

mod cast;
mod given;
mod holes;
mod literal;
mod resolve;
mod swap;

use std::fmt;

use serde_json::{Map, Value};

pub(crate) use self::given::said;
pub use self::given::{Given, gives};
pub(crate) use self::holes::{Places, blanked, hole_names, object, stand, typed};
pub(crate) use self::resolve::{alone, resolved};
pub use self::resolve::{given, holes, resolve};
pub(crate) use self::swap::unread;
use crate::fault::Pointer;

/// The kind of thing a reference names: an expression, a value, or a hole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Expression,
    Value,
    Hole,
}

/// A reference as the file writes it: `{"$expr": name}`, `{"$value": name}` or `{"$arg": name}`.
#[derive(Clone, Debug, PartialEq)]
pub struct Reference<'a> {
    pub kind: Kind,
    pub name: &'a str,
    /// The holes a call fills, by name.
    pub with: Option<&'a Map<String, Value>>,
    /// A JSON pointer to the part it reads; empty for all of it.
    pub at: &'a str,
    /// `keys` or `values` of an object, each as a list.
    pub part: Option<&'a str>,
}

impl Kind {
    /// Returns the key a reference of this kind keeps its name under.
    fn key(self) -> &'static str {
        match self {
            Kind::Expression => "$expr",
            Kind::Value => "$value",
            Kind::Hole => "$arg",
        }
    }

    /// Returns the kind whose key is in `fields`, if any.
    fn of(fields: &Map<String, Value>) -> Option<Kind> {
        [
            Kind::Expression,
            Kind::Value,
            Kind::Hole,
        ]
        .into_iter()
        .find(|kind| fields.contains_key(kind.key()))
    }
}

impl fmt::Display for Reference<'_> {
    /// Writes it as a person reads it, without what a call gives: `@bands.cheap.hi`, `$x`.
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let sign = match self.kind {
            Kind::Hole => '$',
            Kind::Expression | Kind::Value => '@',
        };
        write!(f, "{sign}{}", self.name)?;
        for key in Pointer::from(self.at).keys() {
            match key.parse::<usize>() {
                Ok(row) => write!(f, "[{row}]")?,
                Err(_) => write!(f, ".{key}")?,
            }
        }
        self.part
            .map_or(Ok(()), |part| write!(f, ".{part}"))
    }
}

/// Returns the reference `value` is, or none if it has a field its kind does not take.
pub fn reference(value: &Value) -> Option<Reference<'_>> {
    let fields = value.as_object()?;
    let kind = Kind::of(fields)?;
    let taken: &[&str] = match kind {
        Kind::Expression => &["with"],
        Kind::Value => &["at", "part"],
        Kind::Hole => &["at"],
    };
    let text = |key: &str| {
        fields
            .get(key)
            .and_then(Value::as_str)
    };
    let is_reference = fields
        .iter()
        .all(|(key, field)| match key.as_str() {
            "with" => taken.contains(&"with") && field.is_object(),
            "at" => {
                taken.contains(&"at")
                    && field
                        .as_str()
                        .is_some_and(is_pointer)
            }
            key => (key == kind.key() || taken.contains(&key)) && field.is_string(),
        });
    Some(Reference {
        kind,
        name: text(kind.key()).filter(|_| is_reference)?,
        with: fields
            .get("with")
            .and_then(Value::as_object),
        at: text("at").unwrap_or_default(),
        part: text("part"),
    })
}

/// Checks whether `at` is a JSON pointer: empty, or starting with a slash.
fn is_pointer(at: &str) -> bool {
    at.is_empty() || at.starts_with('/')
}

/// Returns the part of `named` that `reference` reads: all of it, the part at `at`, or a `part`.
fn meant(
    named: &Value,
    reference: &Reference,
) -> Result<Value, String> {
    let root = Reference {
        at: "",
        part: None,
        ..reference.clone()
    };
    let mut found = named;
    for key in Pointer::from(reference.at).keys() {
        let part = match found {
            Value::Object(fields) => fields.get(&key),
            Value::Array(rows) => match key.parse::<usize>() {
                Ok(row) => rows.get(row),
                Err(_) => return Err(format!("`{root}` is a list: name a row, as `{root}[0]`")),
            },
            _ => None,
        };
        found = part.ok_or_else(|| format!("there is no `{reference}`"))?;
    }
    match (reference.part, found) {
        (None, _) => Ok(found.clone()),
        (Some("keys"), Value::Object(fields)) => Ok(fields
            .keys()
            .cloned()
            .collect()),
        (Some("values"), Value::Object(fields)) => Ok(fields
            .values()
            .cloned()
            .collect()),
        (Some("keys" | "values"), _) => Err(format!(
            "there is no `{reference}`: an object alone has those"
        )),
        (Some(part), _) => Err(format!(
            "`{root}` has its `keys` and its `values`, but no `{part}`"
        )),
    }
}

/// Writes a circle of names as a reason: "`a` uses `b`, which uses `a`".
pub(crate) fn circle(links: impl IntoIterator<Item = impl fmt::Display>) -> String {
    let mut links = links
        .into_iter()
        .map(|link| format!("`{link}`"));
    let first = links
        .next()
        .unwrap_or_default();
    let rest: Vec<String> = links.collect();
    format!("{first} uses {}", rest.join(", which uses "))
}

/// Returns the reference that `value` puts under a literal: `{"Literal": {"$arg": "x"}}`.
fn lifted(value: &Value) -> Option<Reference<'_>> {
    let fields = value
        .as_object()
        .filter(|fields| fields.len() == 1)?;
    reference(fields.get("Literal")?)
}

/// Returns the reference key at the top of `value`, even if `value` is not a valid reference.
fn key(value: &Value) -> Option<&'static str> {
    value
        .as_object()
        .and_then(Kind::of)
        .map(Kind::key)
}

/// Returns the items of a list or the fields of an object.
pub(crate) fn children(value: &Value) -> Box<dyn Iterator<Item = &Value> + '_> {
    match value {
        Value::Array(items) => Box::new(items.iter()),
        Value::Object(fields) => Box::new(fields.values()),
        _ => Box::new(std::iter::empty()),
    }
}

/// Returns every reference in `value`, outer first, including those in a call's `with`.
fn references(value: &Value) -> Box<dyn Iterator<Item = Reference<'_>> + '_> {
    Box::new(
        reference(value)
            .into_iter()
            .chain(children(value).flat_map(references)),
    )
}

/// Checks whether `value` has a reference key anywhere.
fn has_reference(value: &Value) -> bool {
    key(value).is_some() || children(value).any(has_reference)
}
