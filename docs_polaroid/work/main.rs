//! The worker's tests: each one pins a rule of the handbook, and its name says the rule.

mod blocks;
mod check;
mod child;
mod collect;
mod open;
mod picture;
mod rows;
mod wire;

use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use polaroid_core::{Document, Fault, FrameId};
use polaroid_trust::User;
use polaroid_work::{Answer, Ask, Check, Column, Head, Known, Want, Worker};
use polars::VERSION;
use serde_json::{Value, json};

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// A new directory in the temporary directory, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    /// Makes a new empty directory in the temporary directory, a different one on every call.
    fn new() -> Result<Scratch> {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let call = CALLS.fetch_add(1, Ordering::Relaxed);
        let name = format!("polaroid-work-{}-{call}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path)?;
        Ok(Scratch(path))
    }

    /// Returns the path of `relative` in the directory.
    fn path(
        &self,
        relative: &str,
    ) -> PathBuf {
        self.0
            .join(relative)
    }

    /// Writes `contents` into the file `relative`, making its directories.
    fn write(
        &self,
        relative: &str,
        contents: impl AsRef<[u8]>,
    ) -> Result {
        let path = self.path(relative);
        fs::create_dir_all(
            path.parent()
                .ok_or("a file has a directory")?,
        )?;
        Ok(fs::write(path, contents)?)
    }

    /// Puts the library of `polaroid_utils` that cargo built beside the pipeline file in `work`, as
    /// the plugin `plugin`.
    fn install(
        &self,
        plugin: &str,
    ) -> Result {
        let name = format!("{DLL_PREFIX}polaroid_utils{DLL_SUFFIX}");
        let exe = std::env::current_exe()?;
        let built = exe
            .parent()
            .ok_or("the test runs in cargo's target directory")?
            .join(&name);
        self.write(&format!("work/plugins/{plugin}/{name}"), fs::read(built)?)
    }

    /// Returns a worker over the built-in blocks, whose user directory is `user` in here.
    fn worker(&self) -> Result<Worker> {
        let user = User::new(
            Some(
                self.path("user")
                    .into(),
            ),
            None,
            None,
        );
        Ok(Worker::new(polaroid_builtins::blocks(), Ok(user?)))
    }

    /// Returns what a new worker knows once it opened the pipeline file in `work`, `allow` allowed.
    fn opened(
        &self,
        allow: &[&str],
    ) -> Result<(Worker, Known)> {
        let mut worker = self.worker()?;
        let open = Ask::Open {
            file: Some(self.path("work/pipeline.json")),
            allow: allow
                .iter()
                .map(|name| (*name).to_owned())
                .collect(),
        };
        match answer(&mut worker, open)? {
            Answer::Known(known) => Ok((worker, known)),
            other => Err(format!("the file is not opened: {other:?}").into()),
        }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

/// Returns the document of `fields`, for this version of Polars, as a question holds it.
fn document(mut fields: Value) -> Result<Arc<Document>> {
    fields
        .as_object_mut()
        .ok_or("a file is an object")?
        .insert("polars".to_owned(), json!(VERSION));
    Ok(Arc::new(serde_json::from_value(fields)?))
}

/// Returns the one answer `worker` has to `ask`.
fn answer(
    worker: &mut Worker,
    ask: Ask,
) -> Result<Answer> {
    let mut answers = Vec::new();
    worker.answer(ask, &mut |answer| answers.push(answer));
    match <[Answer; 1]>::try_from(answers) {
        Ok([answer]) => Ok(answer),
        Err(answers) => Err(format!("one answer is expected, and {} came", answers.len()).into()),
    }
}

/// Returns what `worker` finds of the file `fields` at revision 4, in detail for `shown`.
fn checked(
    worker: &mut Worker,
    fields: Value,
    shown: &[&str],
) -> Result<Check> {
    let check = Ask::Check {
        revision: 4,
        document: document(fields)?,
        shown: shown
            .iter()
            .map(|id| (*id).into())
            .collect(),
    };
    match answer(worker, check)? {
        Answer::Checked(check) => Ok(check),
        other => Err(format!("the file is not checked: {other:?}").into()),
    }
}

/// Returns a group whose filter keeps the rows where its hole `keep` is true.
fn keep() -> Value {
    json!({ "nodes": [
        { "id": "rows", "block": "input" },
        { "id": "kept", "block": "filter", "inputs": ["rows/frame"],
          "args": { "predicates": [{ "$arg": "keep" }] } },
        { "id": "frame", "block": "output", "inputs": ["kept/frame"] },
    ] })
}

/// Returns a table of three rows as the node `rows`.
fn rows() -> Value {
    let rows = json!({ "n": [3, 1, 2], "s": ["a", "b", "c"] });
    json!({ "id": "rows", "block": "table", "args": { "rows": rows } })
}

/// Returns the frame written `text`, such as `rows/frame`.
fn frame(text: &str) -> Result<FrameId> {
    Ok(FrameId::try_from(text.to_owned())?)
}

/// What a collect answered: the head or the fault of each frame, the facts, and what was written.
struct Collected {
    frames: Vec<std::result::Result<Head, Fault>>,
    facts: Vec<Column>,
    written: std::result::Result<(), Fault>,
    size: u64,
}

/// Returns what `worker` answers a collect of `frames` of the file `fields` at revision 7, as
/// `change` changes the ask.
fn collected(
    worker: &mut Worker,
    fields: Value,
    frames: &[&str],
    change: impl FnOnce(&mut Ask),
) -> Result<Collected> {
    let wants = frames
        .iter()
        .map(|text| {
            Ok(Want {
                frame: frame(text)?,
                without: Vec::new(),
            })
        })
        .collect::<Result<_>>()?;
    let mut ask = Ask::Collect {
        revision: 7,
        document: document(fields)?,
        frames: wants,
        facts: Vec::new(),
        writers: Vec::new(),
        is_handed_over: false,
    };
    change(&mut ask);
    match answer(worker, ask)? {
        Answer::Collected {
            revision: 7,
            frames,
            facts,
            written,
            size,
            ..
        } => Ok(Collected {
            frames: frames
                .into_iter()
                .map(|(_, head)| head)
                .collect(),
            facts,
            written,
            size,
        }),
        other => Err(format!("the file is not collected: {other:?}").into()),
    }
}

/// Returns a file of a table, its first two rows, and a writer of them into `top.csv`.
fn file() -> Value {
    json!({ "nodes": [
        rows(),
        { "id": "top", "block": "limit", "inputs": ["rows/frame"], "args": { "n": 2 } },
        { "id": "save", "block": "write_csv", "inputs": ["top/frame"],
          "args": { "path": "top.csv" } },
    ] })
}
