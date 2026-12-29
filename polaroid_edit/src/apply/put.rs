//! `Put`: a value put at a place of a node or of the file, or what is there taken out.

use std::iter::repeat_n;

use polaroid_core::{Document, FrameId, Name, Node};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::pointer::put_in;
use super::wires::trim;
use crate::edit::Came;
use crate::place::{List, Place, Root};

/// Puts `value` at `place`, or takes out what is there, and says which list it made anew.
pub(super) fn put(
    document: &mut Document,
    place: &Place,
    value: Option<Value>,
) -> Result<Came, String> {
    let keys: Vec<String> = place
        .at
        .keys()
        .collect();
    let (field, rest) = keys
        .split_first()
        .ok_or("a place names a field of a node or of the file")?;
    let made = match &place.root {
        Root::Node(spot) => in_node(spot.node_mut(document)?, field, rest, value),
        Root::File => in_file(document, field, rest, value),
    };
    made.map_err(|why| format!("nothing is put at `{}`: {why}", place.at.as_str()))?;
    Ok(anew(document, field, rest))
}

/// Puts `value` below `rest` in the field `field` of a node.
fn in_node(
    node: &mut Node,
    field: &str,
    rest: &[String],
    value: Option<Value>,
) -> Result<(), String> {
    let object = Value::Object(Map::new());
    match field {
        "args" => put_in(&mut node.args, rest, value, object),
        "enabled" => put_in(&mut node.enabled, rest, value, Value::Bool(true)),
        "ui" => put_in(&mut node.ui, rest, value, Value::Null),
        "with" => through(&mut node.with, rest, value, object),
        "inputs" => wired(&mut node.inputs, rest, value),
        _ => Err(format!("no edit puts at `{field}` of a node")),
    }
}

/// Puts `value` below `rest` in the field `field` of the file; of a group, whole or a default.
fn in_file(
    document: &mut Document,
    field: &str,
    rest: &[String],
    value: Option<Value>,
) -> Result<(), String> {
    let object = Value::Object(Map::new());
    let is_of_group = rest.len() == 1
        || rest
            .get(1)
            .is_some_and(|key| key == "defaults");
    match field {
        "ui" => put_in(&mut document.ui, rest, value, Value::Null),
        "polars" => through(&mut document.polars, rest, value, Value::Null),
        "directory" => through(&mut document.directory, rest, value, Value::Null),
        "expressions" => through(&mut document.expressions, rest, value, object),
        "values" => through(&mut document.values, rest, value, object),
        "groups" if is_of_group => through(&mut document.groups, rest, value, object),
        "groups" => {
            Err("a group is put whole or by a default; its nodes are places of their own".into())
        }
        _ => Err(format!("no edit puts at `{field}` of the file")),
    }
}

/// Puts `value` below `keys` in `field` as the file writes it, and reads the field back.
fn through<T: Serialize + DeserializeOwned>(
    field: &mut T,
    keys: &[String],
    value: Option<Value>,
    empty: Value,
) -> Result<(), String> {
    let mut written = serde_json::to_value(&*field).map_err(|e| e.to_string())?;
    put_in(&mut written, keys, value, empty)?;
    *field = serde_json::from_value(written).map_err(|e| e.to_string())?;
    Ok(())
}

/// Wires the input `keys` names to the frame `value` writes, or to nothing, with no null last.
fn wired(
    inputs: &mut Vec<Option<FrameId>>,
    keys: &[String],
    value: Option<Value>,
) -> Result<(), String> {
    let at = match keys {
        [key] => key
            .parse::<usize>()
            .ok(),
        _ => None,
    };
    let at = at.ok_or("an input is put by its number, as `/inputs/1`")?;
    let frame = serde_json::from_value(value.unwrap_or_default()).map_err(|e| e.to_string())?;
    if inputs.len() <= at {
        inputs.resize(at + 1, None);
    }
    if let Some(input) = inputs.get_mut(at) {
        *input = frame;
    }
    trim(inputs);
    Ok(())
}

/// Returns what a put at `field` and `rest` made: a group put whole is a list of new nodes.
fn anew(
    document: &Document,
    field: &str,
    rest: &[String],
) -> Came {
    let ("groups", [name]) = (field, rest) else {
        return Came::default();
    };
    let name = Name::from(name.as_str());
    let nodes = document
        .groups
        .get(&name)
        .map_or(0, |group| group.nodes.len());
    Came::of(&List::Group(name), repeat_n(None, nodes))
}
