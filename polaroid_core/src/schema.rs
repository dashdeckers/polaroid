//! A JSON schema walked one key at a time, and Polars' own schema of an expression.

use std::sync::LazyLock;

use polars::prelude::Expr;
use schemars::generate::SchemaSettings;
use serde_json::{Map, Value};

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
pub(crate) fn open<'a>(
    defs: &'a Value,
    schema: &'a Value,
) -> &'a Value {
    let schema = follow(defs, schema);
    optional(schema).map_or(schema, |some| follow(defs, some))
}

/// Checks whether `schema` is a `$ref` to Polars' `Expr`, nullable or not.
pub(crate) fn is_expr(
    defs: &Value,
    schema: &Value,
) -> bool {
    let some = optional(follow(defs, schema)).unwrap_or(&Value::Null);
    schema["$ref"] == EXPR || some["$ref"] == EXPR
}

/// Returns the JSON type of `schema`, leaving out `null`.
pub(crate) fn json_type(schema: &Value) -> &str {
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

/// Returns `schema` whole on its own: each `$ref` into its own `$defs` replaced by that def.
pub(crate) fn inlined(schema: &Value) -> Value {
    whole(&schema["$defs"], schema, &mut Vec::new())
}

/// Replaces each `$ref` by its def; one met again on its own way, or naming none, takes anything.
fn whole<'a>(
    defs: &'a Value,
    schema: &'a Value,
    way: &mut Vec<&'a str>,
) -> Value {
    let fields = match schema {
        Value::Object(fields) => fields,
        Value::Array(items) => {
            return items
                .iter()
                .map(|item| whole(defs, item, way))
                .collect();
        }
        plain => return plain.clone(),
    };
    let named = schema["$ref"]
        .as_str()
        .and_then(|path| path.strip_prefix("#/$defs/"))
        .filter(|name| !way.contains(name));
    let mut made = match named.and_then(|name| Some((name, defs.get(name)?))) {
        Some((name, def)) => {
            way.push(name);
            let def = whole(defs, def, way);
            way.pop();
            def.as_object()
                .cloned()
                .unwrap_or_default()
        }
        None => Map::new(),
    };
    for (key, field) in fields {
        if key != "$ref" && key != "$defs" {
            made.insert(key.clone(), whole(defs, field, way));
        }
    }
    Value::Object(made)
}

/// Follows a `$ref` into `defs`.
fn follow<'a>(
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
fn variants(schema: &Value) -> Vec<(&str, Option<&Value>)> {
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
