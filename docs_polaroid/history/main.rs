//! The tests of the history: each one pins a rule of the handbook, and its name says the rule.

mod delete;
mod disk;
mod names;
mod set;
mod walk;
mod windows;

use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use polaroid_core::Document;
use polaroid_history::{History, Id};
use serde_json::json;

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// What the clock reads whenever these tests set a checkpoint.
const TIME: &str = "2026-12-22 15:04:31";

/// A new directory in the temporary directory, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    /// Makes a new empty directory in the temporary directory, a different one on every call.
    fn new() -> Result<Scratch> {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let call = CALLS.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("polaroid-history-{}-{call}", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Scratch(path))
    }

    /// Returns the path of the pipeline file in the directory.
    fn file(&self) -> PathBuf {
        self.0
            .join("plant.json")
    }

    /// Returns the path of `name` in the directory of the history of the pipeline file.
    fn inside(
        &self,
        name: &str,
    ) -> PathBuf {
        self.0
            .join("plant.json.history")
            .join(name)
    }

    /// Opens a window on the pipeline file.
    fn window(&self) -> Result<History> {
        Ok(History::open(&self.file())?)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Returns a pipeline whose one node takes this many `rows`, which tells it from the others.
fn pipeline(rows: u64) -> Result<Document> {
    let few = json!({ "id": "few", "block": "limit", "args": { "n": rows } });
    Ok(serde_json::from_value(
        json!({ "polars": "0.55.2", "nodes": [few] }),
    )?)
}

/// Sets a checkpoint in `window` for each of `messages`, of a pipeline of its own, rests as Save
/// does, and returns them.
fn set<const N: usize>(
    window: &mut History,
    messages: [&str; N],
) -> Result<[Id; N]> {
    let mut ids = Vec::new();
    for message in messages {
        let rows = message
            .bytes()
            .map(u64::from)
            .sum();
        window.set(&pipeline(rows)?, message, TIME)?;
        ids.extend(window.here());
    }
    window.rest()?;
    <[Id; N]>::try_from(ids).map_err(|_| "as many as there are messages".into())
}

/// Returns a line for each checkpoint, the newest first: its message, that of the one it stands
/// on, and its names, a label after a `#`.
fn drawn(window: &mut History) -> Result<Vec<String>> {
    let list = window.checkpoints()?;
    let lines = list
        .iter()
        .map(|checkpoint| {
            let on = checkpoint
                .parent
                .map(|parent| {
                    let on = list
                        .iter()
                        .find(|on| on.id == parent);
                    format!(" on {}", on.map_or("one that is gone", |on| &on.message))
                });
            let branches = checkpoint
                .branches
                .iter()
                .map(|name| format!(" {name}"));
            let labels = checkpoint
                .labels
                .iter()
                .map(|name| format!(" #{name}"));
            let names: String = branches
                .chain(labels)
                .collect();
            format!("{}{}{names}", checkpoint.message, on.unwrap_or_default())
        });
    Ok(lines.collect())
}
