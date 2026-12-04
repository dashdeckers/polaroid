//! The window's tests: each one pins a rule of the handbook, and its name says the rule.

mod editor;
mod keys;
mod shown;

use std::error::Error;
use std::sync::Arc;

use polaroid_core::Document;
use polaroid_edit::List;
use polaroid_gui::{Keys, Shown};
use polaroid_work::{Answer, Ask, Check, Known, Worker};
use polars::VERSION;
use serde_json::{Value, json};

/// What the toolkit's tests share, read from its own file; these tests use only some of it.
#[path = "../iced"]
#[allow(dead_code, reason = "the tests here use only some of it")]
mod iced_tests {
    pub mod kit;
}

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// Returns the document of `fields`, for this version of Polars, as a question holds it.
fn document(mut fields: Value) -> Result<Arc<Document>> {
    fields
        .as_object_mut()
        .ok_or("a file is an object")?
        .insert("polars".to_owned(), json!(VERSION));
    Ok(Arc::new(serde_json::from_value(fields)?))
}

/// Returns what a worker over the built-in blocks knows, and what it finds of `document`.
fn told(document: &Arc<Document>) -> Result<(Known, Check)> {
    let mut worker = Worker::new(polaroid_builtins::blocks(), Err("no user".to_owned()));
    let mut answers = Vec::new();
    let open = Ask::Open {
        file: None,
        allow: Vec::new(),
    };
    let check = Ask::Check {
        revision: 0,
        document: Arc::clone(document),
        shown: Vec::new(),
    };
    for ask in [open, check] {
        worker.answer(ask, &mut |answer| answers.push(answer));
    }
    match <[Answer; 2]>::try_from(answers) {
        Ok(
            [
                Answer::Known(known),
                Answer::Checked(check),
            ],
        ) => Ok((known, check)),
        other => Err(format!("the file is not opened and checked: {other:?}").into()),
    }
}

/// Returns what the file `fields` shows once a worker told what it knows and what it finds.
fn shown(fields: Value) -> Result<Shown> {
    let document = document(fields)?;
    let (known, check) = told(&document)?;
    let keys = Keys::new(&document);
    Ok(Shown::new(
        &document,
        keys.of(&List::File),
        Some(&known),
        Some(&check),
    ))
}

/// Returns a table of three rows as the node `id`, with what `ui` says of it.
fn rows(
    id: &str,
    ui: Value,
) -> Value {
    let rows = json!({ "n": [3, 1, 2] });
    json!({ "id": id, "block": "table", "args": { "rows": rows }, "ui": ui })
}

/// Returns a limit of two rows as the node `id`, reading `input`, with what `ui` says of it.
fn limit(
    id: &str,
    input: Value,
    ui: Value,
) -> Value {
    json!({ "id": id, "block": "limit", "inputs": [input], "args": { "n": 2 }, "ui": ui })
}
