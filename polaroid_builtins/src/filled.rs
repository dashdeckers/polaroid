//! A Polars options type that args may give in part, filled from Polars' own default.

use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

/// A Polars options type that args may give in part; Polars' `T::default()` fills the rest.
pub struct Filled<T>(pub T);

impl<'de, T: Default + Serialize + DeserializeOwned> Deserialize<'de> for Filled<T> {
    /// Lays the fields given over `T::default()` written as JSON, and reads a `T` from that.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Filled<T>, D::Error> {
        let mut filled = serde_json::to_value(T::default()).map_err(D::Error::custom)?;
        lay(&mut filled, Value::deserialize(deserializer)?);
        serde_path_to_error::deserialize(filled)
            .map(Filled)
            .map_err(|e| D::Error::custom(format!("`{}`: {}", e.path(), e.inner())))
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
