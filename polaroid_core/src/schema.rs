//! A JSON schema walked one key at a time, and Polars' own schema of an expression.

mod own;

use std::sync::LazyLock;

use polars::prelude::Expr;
use schemars::generate::SchemaSettings;
use serde_json::Value;

pub(crate) use self::own::{acyclic, alone};
use crate::fault::Pointer;

/// The `$ref` that points at Polars' expression.
pub(crate) const EXPR: &str = "#/$defs/Expr";

/// Returns the `$defs` of Polars' schema of an expression, `Expr` among them.
pub fn expr_defs() -> &'static Value {
    static DEFS: LazyLock<Value> = LazyLock::new(|| {
        let mut generator = SchemaSettings::draft2020_12().into_generator();
        generator.subschema_for::<Expr>();
        serde_json::to_value(generator.definitions()).unwrap_or_default()
    });
    &DEFS
}

/// Returns the schema at the pointer `at`, or none if the pointer leads nowhere.
pub fn field<'a>(
    defs: &'a Value,
    schema: &'a Value,
    at: &Pointer,
) -> Option<&'a Value> {
    at.keys()
        .try_fold(schema, |schema, key| step(defs, schema, &key))
}

/// Returns the schema one key further in: of a variant, a property, a map's entry or a list's item.
pub fn step<'a>(
    defs: &'a Value,
    schema: &'a Value,
    key: &str,
) -> Option<&'a Value> {
    let schema = open(defs, schema);
    if let Some((_, payload)) = variants(schema)
        .into_iter()
        .find(|(name, _)| *name == key)
    {
        return payload;
    }
    match json_type(schema) {
        "object" => schema["properties"]
            .get(key)
            .or(schema
                .get("additionalProperties")
                .filter(|map| map.is_object())),
        "array" => {
            let i = key
                .parse::<usize>()
                .ok()?;
            match schema["prefixItems"].as_array() {
                Some(items) => items.get(i),
                None => schema.get("items"),
            }
        }
        _ => None,
    }
}

/// Returns the schema behind a `$ref` and a nullable.
pub fn open<'a>(
    defs: &'a Value,
    schema: &'a Value,
) -> &'a Value {
    let schema = follow(defs, schema);
    optional(schema).map_or(schema, |some| follow(defs, some))
}

/// Checks whether `schema` is a `$ref` to Polars' `Expr`, nullable or not, or an `allOf` with
/// such a part.
pub fn is_expr(
    defs: &Value,
    schema: &Value,
) -> bool {
    if let Some(parts) = schema["allOf"].as_array() {
        return parts
            .iter()
            .any(|part| is_expr(defs, part));
    }
    let some = optional(follow(defs, schema)).unwrap_or(&Value::Null);
    schema["$ref"] == EXPR || some["$ref"] == EXPR
}

/// Returns the JSON type of `schema`, leaving out `null`.
pub fn json_type(schema: &Value) -> &str {
    match &schema["type"] {
        Value::String(kind) => kind,
        Value::Array(kinds) => kinds
            .iter()
            .filter_map(Value::as_str)
            .find(|kind| *kind != "null")
            .unwrap_or_default(),
        _ => "",
    }
}

/// Checks whether `schema` takes null: as a type, as an option, or in every part of an `allOf`.
pub fn takes_null(
    defs: &Value,
    schema: &Value,
) -> bool {
    let schema = follow(defs, schema);
    if let Some(parts) = schema["allOf"]
        .as_array()
        .filter(|parts| !parts.is_empty())
    {
        return parts
            .iter()
            .all(|part| takes_null(defs, part));
    }
    let options = schema["anyOf"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|option| &option["type"]);
    let kinds = match &schema["type"] {
        Value::Array(kinds) => kinds
            .iter()
            .collect(),
        kind => vec![kind],
    };
    kinds
        .into_iter()
        .chain(options)
        .any(|kind| kind == "null")
}

/// Follows a `$ref` into `defs`.
pub fn follow<'a>(
    defs: &'a Value,
    schema: &'a Value,
) -> &'a Value {
    match schema["$ref"].as_str() {
        Some(path) => &defs[path.trim_start_matches("#/$defs/")],
        None => schema,
    }
}

/// Returns the option of a nullable `schema` that is not null.
fn optional(schema: &Value) -> Option<&Value> {
    let is_null = |option: &Value| option["type"] == "null";
    let nullable = schema["anyOf"]
        .as_array()
        .filter(|options| {
            options
                .iter()
                .any(is_null)
        });
    match (nullable, &schema["type"]) {
        (Some(options), _) => options
            .iter()
            .find(|option| !is_null(option)),
        (_, Value::Array(_)) => Some(schema),
        _ => None,
    }
}

/// Returns each variant of an enum, with the schema of its payload if it has one.
pub fn variants(schema: &Value) -> Vec<(&str, Option<&Value>)> {
    let cases = match (schema["oneOf"].as_array(), schema.get("enum")) {
        (Some(cases), _) => cases.as_slice(),
        (None, Some(_)) => std::slice::from_ref(schema),
        (None, None) => &[],
    };
    cases
        .iter()
        .flat_map(|case| {
            let named = case["const"].as_str();
            let listed = case["enum"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str);
            let tagged = case["properties"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(name, payload)| (name.as_str(), Some(payload)));
            named
                .into_iter()
                .chain(listed)
                .map(|name| (name, None))
                .chain(tagged)
        })
        .collect()
}
