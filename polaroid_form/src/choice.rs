//! The choices a schema offers: the values of an `enum`, the cases of a `oneOf`, tagged or not.

use serde_json::{Value, json};

use crate::field::Choice;
use crate::schema::started;

/// Returns the choices `schema` offers, or none where any case of it is no choice.
pub(crate) fn choices(
    defs: &Value,
    schema: &Value,
) -> Vec<Choice> {
    cases(schema)
        .iter()
        .map(|case| offered(defs, case, &mut Vec::new()))
        .collect::<Option<Vec<_>>>()
        .unwrap_or_default()
        .concat()
}

/// Returns what the first choice of `schema` writes, without reading the cases after it.
pub(crate) fn first<'a>(
    defs: &'a Value,
    schema: &'a Value,
    inside: &mut Vec<&'a str>,
) -> Option<Value> {
    let first = cases(schema).first()?;
    Some(
        offered(defs, first, inside)?
            .first()?
            .value
            .clone(),
    )
}

/// Returns whether any of `choices` writes a tag, which has fields under it.
pub(crate) fn is_tagged(choices: &[Choice]) -> bool {
    choices
        .iter()
        .any(|choice| {
            choice
                .value
                .is_object()
        })
}

/// Returns the cases of `schema`: those of its `oneOf`, or itself where it is an `enum`.
fn cases(schema: &Value) -> &[Value] {
    match (schema["oneOf"].as_array(), schema.get("enum")) {
        (Some(cases), _) => cases.as_slice(),
        (None, Some(_)) => std::slice::from_ref(schema),
        (None, None) => &[],
    }
}

/// Returns the index of the choice that `held` is: the same value, or an object of the same tag.
pub fn picked(
    choices: &[Choice],
    held: &Value,
) -> Option<usize> {
    let tag = |value: &Value| {
        let fields = value.as_object()?;
        fields
            .keys()
            .next()
            .cloned()
    };
    let is_same = |value: &Value| match (value.as_f64(), held.as_f64()) {
        (Some(one), Some(other)) => one == other,
        _ => value == held || (tag(value).is_some() && tag(value) == tag(held)),
    };
    choices
        .iter()
        .position(|choice| is_same(&choice.value))
}

/// Returns the choices of one case: its `const`, each value of its `enum`, or its tag.
fn offered<'a>(
    defs: &'a Value,
    case: &'a Value,
    inside: &mut Vec<&'a str>,
) -> Option<Vec<Choice>> {
    let help = case["description"]
        .as_str()
        .map(str::to_owned);
    let choice = |value: Value, label: String| Choice {
        value,
        label: case["title"]
            .as_str()
            .map_or(label, str::to_owned),
        help: help.clone(),
        is_greyed: false,
    };
    if let Some(value) = case.get("const") {
        return Some(vec![choice(
            value.clone(),
            text(value),
        )]);
    }
    if let Some(values) = case["enum"].as_array() {
        return Some(
            values
                .iter()
                .map(|value| choice(value.clone(), text(value)))
                .collect(),
        );
    }
    let (tag, payload) = case["properties"]
        .as_object()
        .filter(|tagged| tagged.len() == 1 && case["required"] == json!([tagged.keys().next()]))?
        .iter()
        .next()?;
    let value = json!({ tag: started(defs, payload, inside) });
    Some(vec![choice(value, tag.clone())])
}

/// Returns a value as a choice shows it: text as it is, anything else as JSON.
pub(crate) fn text(value: &Value) -> String {
    match value.as_str() {
        Some(text) => text.to_owned(),
        None => value.to_string(),
    }
}
