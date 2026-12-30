//! Names in args: what `{"$expr": ..}`, `{"$value": ..}`, a hole `{"$arg": ..}` and `$kernel` mean.

mod cast;
mod fill;
mod given;
mod holes;
mod kernel;
mod literal;
mod named;
mod part;
mod resolve;
mod swap;

use std::fmt;

use serde_json::{Map, Value};

pub use self::fill::fill;
pub use self::given::{Given, gives};
pub(crate) use self::given::{defaults, said, too_many};
pub(crate) use self::holes::{Places, blanked, defaulted, object, stand, typed};
pub use self::holes::{hole_names, holes_in, taken};
pub use self::literal::series;
pub(crate) use self::named::unread;
use self::part::is_pointer;
pub(crate) use self::resolve::{alone, resolved};
pub use self::resolve::{given, holes, resolve};
use crate::document::Document;
use crate::fault::Pointer;
use crate::kernels::Kernels;

/// The names a reference may resolve to: the file's expressions, values and groups, and kernels.
#[derive(Clone, Copy)]
pub struct Names<'a> {
    pub document: &'a Document,
    pub kernels: &'a Kernels,
}

/// The kind of thing a reference names: an expression, a value, a hole, or a kernel to call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Expression,
    Value,
    Hole,
    Kernel,
}

/// A reference as the file writes it, such as `{"$expr": name}`, `{"$arg": name}` or `$kernel`.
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
    /// The expressions a kernel is called on.
    pub inputs: Option<&'a [Value]>,
    /// The kwargs a kernel is called with, which must resolve to an object.
    pub kwargs: Option<&'a Value>,
}

impl Kind {
    /// Returns the key a reference of this kind keeps its name under.
    pub fn key(self) -> &'static str {
        match self {
            Kind::Expression => "$expr",
            Kind::Value => "$value",
            Kind::Hole => "$arg",
            Kind::Kernel => "$kernel",
        }
    }

    /// Returns the kind whose key is in `fields`, if any.
    fn of(fields: &Map<String, Value>) -> Option<Kind> {
        [
            Kind::Expression,
            Kind::Value,
            Kind::Hole,
            Kind::Kernel,
        ]
        .into_iter()
        .find(|kind| fields.contains_key(kind.key()))
    }
}

impl fmt::Display for Reference<'_> {
    /// Writes it as a person reads it, without what a call gives: `@bands.cheap.hi`, `$x`, `t.sum`.
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let sign = match self.kind {
            Kind::Hole => "$",
            Kind::Expression | Kind::Value => "@",
            Kind::Kernel => "",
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
        Kind::Kernel => &["inputs", "kwargs"],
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
            "inputs" => taken.contains(&"inputs") && field.is_array(),
            "kwargs" => taken.contains(&"kwargs"),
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
        inputs: fields
            .get("inputs")
            .and_then(Value::as_array)
            .map(Vec::as_slice),
        kwargs: fields.get("kwargs"),
    })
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

/// Returns the name `value` is where an expression is taken: a reference, or one under a
/// literal, as a value is written there.
pub fn name(value: &Value) -> Option<Reference<'_>> {
    reference(value).or_else(|| lifted(value))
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
