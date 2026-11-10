//! A Polars options type that args may give in part, filled from Polars' own default.

use std::borrow::Cow;

use polaroid_core::Pointer;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use serde_path_to_error::Segment;

/// Polars' options `T` in a block's args: a node may leave out any field of it, or all of it.
#[derive(Default)]
pub struct Filled<T>(pub T);

impl<'de, T: Default + Serialize + DeserializeOwned> Deserialize<'de> for Filled<T> {
    /// Lays the fields given over `T::default()` written as JSON, and reads a `T` from that.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Filled<T>, D::Error> {
        let mut filled = serde_json::to_value(T::default()).map_err(D::Error::custom)?;
        lay(&mut filled, Value::deserialize(deserializer)?);
        serde_path_to_error::deserialize(filled)
            .map(Filled)
            .map_err(|error| D::Error::custom(placed(&error)))
    }
}

impl<T: JsonSchema> JsonSchema for Filled<T> {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        format!("Filled_{}", T::schema_name()).into()
    }

    /// Returns the schema of `T` with no field required.
    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let mut schema = T::json_schema(generator);
        schema.remove("required");
        schema
    }
}

/// Lays `given` over `under`, key by key where both are objects and `under` has every key given.
fn lay(
    under: &mut Value,
    given: Value,
) {
    match (under, given) {
        (Value::Object(under), Value::Object(given))
            if given
                .keys()
                .all(|key| under.contains_key(key)) =>
        {
            for (key, field) in given {
                if let Some(place) = under.get_mut(&key) {
                    lay(place, field);
                }
            }
        }
        (under, given) => *under = given,
    }
}

/// Returns serde's reason, after the place inside the options as a pointer if it is not the top.
fn placed(error: &serde_path_to_error::Error<serde_json::Error>) -> String {
    let at = error
        .path()
        .iter()
        .fold(Pointer::from(""), |at, segment| match segment {
            Segment::Seq { index } => at.join(&index.to_string()),
            Segment::Map { key } => at.join(key),
            Segment::Enum { variant } => at.join(variant),
            Segment::Unknown => at.join("?"),
        });
    match at.as_str() {
        "" => error
            .inner()
            .to_string(),
        at => format!("`{at}`: {}", error.inner()),
    }
}
