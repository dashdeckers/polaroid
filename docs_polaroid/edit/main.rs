//! The tests of edits: each one pins a rule of the handbook, and its name says the rule.

mod drop;
mod fragment;
mod group;
mod hole;
mod lay;
mod lift;
mod names;
mod nodes;
mod put;
mod questions;
mod tidy;

use std::error::Error;

use polaroid_core::Document;
use polaroid_edit::{Applied, Around, Edit, List, Place, Root, Spot, apply};
use polars::VERSION;
use serde_json::{Value, json};

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// Returns the document of `fields`, for this version of Polars.
fn document(mut fields: Value) -> Result<Document> {
    fields
        .as_object_mut()
        .ok_or("a file is an object")?
        .insert("polars".to_owned(), json!(VERSION));
    Ok(serde_json::from_value(fields)?)
}

/// Returns what `edit` makes of the file `fields`, with nothing around it.
fn applied(
    fields: Value,
    edit: &Edit,
) -> Result<Applied> {
    Ok(apply(&document(fields)?, &Around::default(), edit)?)
}

/// Returns the file `fields` after `edit`, as it is written.
fn after(
    fields: Value,
    edit: Edit,
) -> Result<Value> {
    Ok(serde_json::to_value(applied(fields, &edit)?.document)?)
}

/// Returns why `edit` is refused in the file `fields`.
fn refused(
    fields: Value,
    edit: Edit,
) -> Result<String> {
    match apply(&document(fields)?, &Around::default(), &edit) {
        Ok(_) => Err("the edit was made".into()),
        Err(why) => Ok(why),
    }
}

/// Returns the place `at` in the node that stands at `node` in the file.
fn in_node(
    node: usize,
    at: &str,
) -> Place {
    let spot = Spot {
        list: List::File,
        at: node,
    };
    Place {
        root: Root::Node(spot),
        at: at.into(),
    }
}

/// Returns the place `at` in the file.
fn in_file(at: &str) -> Place {
    Place {
        root: Root::File,
        at: at.into(),
    }
}

/// Returns the edit that puts `value` at `place`.
fn put(
    place: Place,
    value: Value,
) -> Edit {
    Edit::Put(place, Some(value))
}
