//! A place that takes any of several kinds: the arms of an `anyOf`, or anything at all.

use std::sync::LazyLock;

use polaroid_core::schema::json_type;
use serde_json::{Value, json};

use crate::choice::{choices, picked};
use crate::field::Choice;
use crate::schema::{drawn, keyword, start};

/// The kinds a place that takes anything is offered, a list and a table of anything again.
static ANY: LazyLock<Value> = LazyLock::new(|| {
    json!([
        { "type": "string" },
        { "type": "integer" },
        { "type": "number" },
        { "type": "boolean" },
        { "type": "array", "items": {} },
        { "type": "object", "additionalProperties": {} },
    ])
});

/// Returns the arms of `schema`: of its `anyOf` but for null, every kind where it says nothing.
pub(crate) fn arms(schema: &Value) -> Vec<&Value> {
    let arms: &Value = match says_nothing(schema) {
        true => &ANY,
        false => &schema["anyOf"],
    };
    arms.as_array()
        .into_iter()
        .flatten()
        .filter(|arm| arm["type"] != "null")
        .collect()
}

/// Checks whether `schema` takes anything: it is `true`, or says no type, choice or part.
pub(crate) fn says_nothing(schema: &Value) -> bool {
    let says = "$ref type anyOf allOf oneOf enum const properties";
    match schema.as_object() {
        Some(keywords) => !says
            .split(' ')
            .any(|keyword| keywords.contains_key(keyword)),
        None => schema == &Value::Bool(true),
    }
}

/// Returns the kind an arm offers: what it starts from, under its title or the word for its type.
pub(crate) fn kind(
    defs: &Value,
    arm: &Value,
) -> Choice {
    let word = match json_type(drawn(defs, arm)) {
        "string" => "text",
        "integer" => "whole number",
        "number" => "number",
        "boolean" => "flag",
        "array" => "list",
        "object" => "table",
        _ => "value",
    };
    let text = |key: &str| keyword(defs, arm, key).and_then(Value::as_str);
    let named = arm["$ref"]
        .as_str()
        .map(|def| def.trim_start_matches("#/$defs/"));
    Choice {
        value: start(defs, arm),
        label: text("title")
            .or(named)
            .unwrap_or(word)
            .to_owned(),
        help: text("description").map(str::to_owned),
        is_greyed: false,
    }
}

/// Checks whether `held` is of the kind of `arm`: one of its choices, or a value of its type.
pub(crate) fn fits(
    defs: &Value,
    arm: &Value,
    held: &Value,
) -> bool {
    let arm = drawn(defs, arm);
    let offered = choices(defs, arm);
    match (json_type(arm), held) {
        _ if !offered.is_empty() => picked(&offered, held).is_some(),
        ("string", Value::String(_)) | ("boolean", Value::Bool(_)) => true,
        ("array", Value::Array(_)) | ("object", Value::Object(_)) => true,
        ("integer", Value::Number(number)) => !number.is_f64(),
        ("number", Value::Number(_)) => true,
        _ => false,
    }
}

/// Returns the columns of `held` where it is two or more rows of the same keys and plain cells.
pub(crate) fn columns(held: &Value) -> Option<Vec<String>> {
    let rows = held
        .as_array()
        .filter(|rows| rows.len() > 1)?
        .iter()
        .map(Value::as_object)
        .collect::<Option<Vec<_>>>()?;
    let first = rows.first()?;
    let is_like = rows
        .iter()
        .all(|row| {
            let is_plain = |cell: &Value| !cell.is_array() && !cell.is_object();
            row.len() == first.len()
                && first
                    .keys()
                    .all(|key| row.contains_key(key))
                && row
                    .values()
                    .all(is_plain)
        });
    is_like.then(|| {
        first
            .keys()
            .cloned()
            .collect()
    })
}
