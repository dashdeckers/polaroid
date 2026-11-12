//! A schema with its own `$defs`, as a kernel describes its kwargs: kept so, or a place cut out.

use serde_json::{Map, Value};

/// Returns `schema` with each def it names once in its `$defs`; a `$ref` back into a def is cut.
pub(crate) fn acyclic(schema: &Value) -> Value {
    let mut done = Map::new();
    let mut made = visited(&schema["$defs"], schema, &mut Vec::new(), &mut done);
    if let Value::Object(fields) = &mut made
        && !done.is_empty()
    {
        fields.insert("$defs".to_owned(), Value::Object(done));
    }
    made
}

/// Copies `schema`, each def it names made once into `done`; a `$ref` to a def on `way` is cut.
fn visited<'a>(
    defs: &'a Value,
    schema: &'a Value,
    way: &mut Vec<&'a str>,
    done: &mut Map<String, Value>,
) -> Value {
    let fields = match schema {
        Value::Object(fields) => fields,
        Value::Array(items) => {
            return items
                .iter()
                .map(|item| visited(defs, item, way, done))
                .collect();
        }
        plain => return plain.clone(),
    };
    let named = defined(schema);
    let is_back = named.is_some_and(|name| way.contains(&name));
    if let Some((name, def)) = named.and_then(|name| Some((name, defs.get(name)?)))
        && !is_back
        && !done.contains_key(name)
    {
        way.push(name);
        let def = visited(defs, def, way, done);
        way.pop();
        done.insert(name.to_owned(), def);
    }
    fields
        .iter()
        .filter(|(key, _)| *key != "$defs" && !(is_back && *key == "$ref"))
        .map(|(key, field)| (key.clone(), visited(defs, field, way, done)))
        .collect()
}

/// Returns the place `schema` on its own: each `$ref` in it is its def, in which a `$ref` is cut.
pub(crate) fn alone(
    defs: &Value,
    schema: &Value,
) -> Value {
    cut(defs, schema, true)
}

/// Copies `schema`, a `$ref` replaced by its def where `follow`, and else by what takes anything.
fn cut(
    defs: &Value,
    schema: &Value,
    follow: bool,
) -> Value {
    match schema {
        Value::Object(fields) => {
            let mut made = match defined(schema) {
                Some(name) if follow => match cut(defs, &defs[name], false) {
                    Value::Object(def) => def,
                    _ => Map::new(),
                },
                _ => Map::new(),
            };
            for (key, field) in fields {
                if key != "$ref" && key != "$defs" {
                    made.insert(key.clone(), cut(defs, field, follow));
                }
            }
            Value::Object(made)
        }
        Value::Array(items) => items
            .iter()
            .map(|item| cut(defs, item, follow))
            .collect(),
        plain => plain.clone(),
    }
}

/// Returns the name of the def that `schema` is a `$ref` to, if it is one.
fn defined(schema: &Value) -> Option<&str> {
    schema["$ref"]
        .as_str()
        .and_then(|path| path.strip_prefix("#/$defs/"))
}
