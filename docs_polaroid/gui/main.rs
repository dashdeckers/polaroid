//! The window's tests: each one pins a rule of the handbook, and its name says the rule.

mod backend;
mod band;
mod bar;
mod card;
mod carry;
mod chain;
mod chip;
mod clipboard;
mod command;
mod demo;
mod editor;
mod entry;
mod file;
mod fold;
mod form;
mod gallery;
mod glass;
mod group;
mod kernel;
mod keys;
mod live;
mod log;
mod menu;
mod mode;
mod note;
mod number;
mod open;
mod plugins;
mod rail;
mod run;
mod says;
mod select;
mod shown;
mod sidebar;
mod stack;
mod tags;
mod token;
mod undo;
mod value;
#[allow(
    dead_code,
    unused_imports,
    reason = "the tests here use only some of it"
)]
mod window;
mod zoom;

use std::collections::VecDeque;
use std::error::Error;
use std::sync::Arc;

use iced_test::Simulator;
use polaroid_core::Document;
use polaroid_gui::theme::card::OPEN;
use polaroid_gui::theme::tile::GAP;
use polaroid_gui::{Chosen, Command, Deed, Editor, Keys, Message, Shown, Told};
use polaroid_iced::View;
use polaroid_work::{Answer, Ask, Check, Known, Worker};
use polars::VERSION;
use serde_json::{Value, json};

use self::iced_tests::kit::{drag, simulator};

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
    };
    for ask in [open, check] {
        answers.push(worker.answer(ask));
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

/// Returns the questions among `deeds`, in their order.
fn questions(deeds: Vec<Deed>) -> Vec<Ask> {
    let asked = |deed| match deed {
        Deed::Ask(ask) => Some(ask),
        _ => None,
    };
    deeds
        .into_iter()
        .filter_map(asked)
        .collect()
}

/// Has `worker` answer `asks` and what `editor` asks on each answer, until it asks no more.
fn answered(
    editor: &mut Editor,
    worker: &mut Worker,
    asks: Vec<Ask>,
) {
    let mut asks = VecDeque::from(asks);
    while let Some(ask) = asks.pop_front() {
        asks.extend(questions(
            editor.update(Message::Told(Ok(worker.answer(ask)))),
        ));
    }
}

/// Returns the editor of the file `fields`, and the worker over the built-in blocks it was told by.
fn opened(fields: Value) -> Result<(Editor, Worker)> {
    let (mut editor, deeds) = Editor::open(document(fields)?, None, Vec::new());
    // with the sidebar hidden and the canvas at its corner, so that a place on it is that place in
    // the window
    editor.update(Message::Command(Command::Names));
    editor.update(Message::View(View::default()));
    let mut worker = Worker::new(polaroid_builtins::blocks(), Err("no user".to_owned()));
    answered(&mut editor, &mut worker, questions(deeds));
    Ok((editor, worker))
}

/// Returns what the file `fields` shows once a worker told what it knows and what it finds.
fn shown(fields: Value) -> Result<Shown> {
    let document = document(fields)?;
    let (known, check) = told(&document)?;
    let keys = Keys::new(&document);
    let told = Told {
        known: Some(known),
        check: Some(check),
        ..Told::default()
    };
    Ok(Shown::new(&document, &Chosen::default(), &keys, &told, 0))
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

/// Where the card that these tests lay open stands, and the first card of most files.
const SOUND: (f32, f32) = (20.0, 20.0 + BAR);

/// How far under the top of the window the canvas begins: a place of the window is that far
/// below the place a node's `ui` says.
const BAR: f32 = polaroid_gui::theme::bar::HEIGHT;

/// Returns the `ui` of a card at `SOUND` with `more` in it.
fn at_sound(more: Value) -> Value {
    let mut ui = json!({ "x": SOUND.0, "y": SOUND.1 - BAR });
    ui.as_object_mut()
        .into_iter()
        .zip(more.as_object())
        .for_each(|(ui, more)| ui.extend(more.clone()));
    ui
}

/// Returns the `ui` of a card laid open at `SOUND`, and that of a tile right of it.
fn laid() -> (Value, Value) {
    let beside = SOUND.0 + OPEN.width + GAP;
    (
        at_sound(json!({ "open": true })),
        json!({ "x": beside, "y": SOUND.1 - BAR }),
    )
}

/// Does `act` in the window of `editor`, tells it what came of that, and returns what it asks.
fn after(
    editor: &mut Editor,
    act: impl FnOnce(&mut Simulator<'_, Message>) -> Result,
) -> Result<Vec<Ask>> {
    let mut simulator = simulator(editor.view());
    act(&mut simulator)?;
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    Ok(told
        .into_iter()
        .flat_map(|message| questions(editor.update(message)))
        .collect())
}

/// Presses the left button at each of `at` in the window of `editor`, and tells it what came.
fn press(
    editor: &mut Editor,
    at: &[(f32, f32)],
) -> Vec<Ask> {
    let pressed = after(editor, |simulator| {
        for &at in at {
            drag(simulator, at, &[], true);
        }
        Ok(())
    });
    pressed.unwrap_or_default()
}

/// Drags the left button from `from` to `to` in the window of `editor`, and tells it what came.
fn dragged(
    editor: &mut Editor,
    from: (f32, f32),
    to: (f32, f32),
) -> Vec<Ask> {
    let dragged = after(editor, |simulator| {
        drag(simulator, from, &[to], true);
        Ok(())
    });
    dragged.unwrap_or_default()
}
