//! A Polars options type that args may give in part, filled from Python's defaults.

use std::borrow::Cow;

use polaroid_core::Pointer;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};
use serde_path_to_error::Segment;

use crate::Python;
use crate::characters::{bytes, copied, texted, texts};

/// Polars' options `T` in a block's args: a node may leave out any field of it, or all of it.
pub struct Filled<T>(pub T);

impl<T: Python> Default for Filled<T> {
    /// Returns Python's defaults of the options.
    fn default() -> Filled<T> {
        Filled(T::python())
    }
}

impl<'de, T: Python> Deserialize<'de> for Filled<T> {
    /// Turns each character into its byte, lays the fields over Python's defaults, and reads a `T`.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Filled<T>, D::Error> {
        let json = |options: T| serde_json::to_value(options).map_err(D::Error::custom);
        let filled = json(T::python())?;
        let variants = T::variants()
            .into_iter()
            .map(json)
            .collect::<Result<Vec<Value>, D::Error>>()?;
        let variants: Vec<&Value> = variants
            .iter()
            .collect();
        let mut given = Value::deserialize(deserializer)?;
        bytes(&mut given, T::characters(), T::nulls()).map_err(D::Error::custom)?;
        laid(filled, given, &variants)
            .map(Filled)
            .map_err(D::Error::custom)
    }
}

/// Lays `given` over `defaults` and the defaults of `variants`, and reads a `T` from that.
pub(crate) fn laid<T: DeserializeOwned>(
    mut defaults: Value,
    given: Value,
    variants: &[&Value],
) -> Result<T, String> {
    lay(&mut defaults, given, variants);
    serde_path_to_error::deserialize(defaults).map_err(|error| placed(&error))
}

impl<T: Python + JsonSchema> JsonSchema for Filled<T> {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        format!("Filled_{}", T::schema_name()).into()
    }

    /// Returns the schema of `T` with Python's defaults, no field required, and characters as text.
    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let mut schema = T::json_schema(generator);
        let mut python = serde_json::to_value(T::python()).unwrap_or_default();
        for place in T::characters() {
            texted(
                &mut schema,
                place,
                generator.definitions(),
                T::nulls().contains(place),
            );
        }
        texts(&mut python, T::characters());
        if let Value::Object(python) = &python {
            show(schema.ensure_object(), python, generator.definitions());
        }
        schema
    }
}

/// Shows each field of `python` as the default of its property in `schema`, none of them
/// required, and so at every depth, since `lay` takes an object inside it in part too.
fn show(
    schema: &mut Map<String, Value>,
    python: &Map<String, Value>,
    defs: &Map<String, Value>,
) {
    schema.remove("required");
    let Some(Value::Object(properties)) = schema.get_mut("properties") else {
        return;
    };
    for (key, default) in python {
        if let Some(Value::Object(property)) = properties.get_mut(key) {
            if let Value::Object(fields) = default {
                copied(property, defs);
                show(property, fields, defs);
            }
            property.insert("default".to_owned(), default.clone());
        }
    }
}

/// Lays `given` over `under` key by key, or over a variant's defaults when only those fit it.
fn lay(
    under: &mut Value,
    given: Value,
    variants: &[&Value],
) {
    if let Value::Object(object) = &given
        && !object.is_empty()
        && !fits(under, object)
        && let Some(variant) = variants
            .iter()
            .find(|variant| fits(variant, object))
    {
        *under = (*variant).clone();
    }
    match (under, given) {
        (under, Value::Object(given)) if fits(under, &given) => {
            for (key, field) in given {
                let deeper: Vec<&Value> = variants
                    .iter()
                    .filter_map(|variant| variant.get(&key))
                    .collect();
                if let Some(place) = under.get_mut(&key) {
                    lay(place, field, &deeper);
                }
            }
        }
        (under, given) => *under = given,
    }
}

/// Returns true when `under` is an object that has every key of `given`.
fn fits(
    under: &Value,
    given: &Map<String, Value>,
) -> bool {
    under
        .as_object()
        .is_some_and(|under| {
            given
                .keys()
                .all(|key| under.contains_key(key))
        })
}

/// Returns serde's reason, after the place inside the options as a pointer if it is not the top.
fn placed(error: &serde_path_to_error::Error<serde_json::Error>) -> String {
    let at = error
        .path()
        .iter()
        .map_while(|segment| match segment {
            Segment::Seq { index } => Some(index.to_string()),
            Segment::Map { key } => Some(key.clone()),
            Segment::Enum { variant } => Some(variant.clone()),
            Segment::Unknown => None,
        })
        .fold(Pointer::from(""), |at, key| at.join(&key));
    match at.as_str() {
        "" => error
            .inner()
            .to_string(),
        at => format!("`{at}`: {}", error.inner()),
    }
}
