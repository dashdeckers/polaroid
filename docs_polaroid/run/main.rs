//! The runner's tests: each one pins a rule of the handbook, and its name says the rule.

mod blocks;
mod door;
mod locate;
mod output;
mod run;
mod sources;

use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{fs, io};

use polaroid_core::{Document, Fault, FrameId, Kernels, NodeId, Pipeline, check};
use polaroid_run::{Mode, Output, run};
use polars::prelude::DataFrame;
use serde_json::{Value, json};

use crate::blocks::registry;
use crate::core_tests::blocks::Scratch;

/// The core's test blocks, read from their own files; the runner's tests use only some of them.
#[path = "../core"]
#[allow(
    dead_code,
    unused_imports,
    reason = "the tests here use only some of them"
)]
mod core_tests {
    pub mod blocks;
}

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// Returns a new path in the temporary directory, a different one on every call; `Scratch` uses it.
fn temporary() -> PathBuf {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, Ordering::Relaxed);
    let file = format!("polaroid-run-{}-{call}.json", std::process::id());
    std::env::temp_dir().join(file)
}

/// Returns a new directory with the pipeline file `plant.json` in it, and the path of that file.
fn planted() -> Result<(Scratch, PathBuf)> {
    let scratch = Scratch::new();
    let pipeline = scratch
        .0
        .join("plant.json");
    fs::write(&pipeline, "{}")?;
    Ok((scratch, pipeline))
}

/// Returns a new directory with a pipeline file in it, and its `out` opened as the output.
fn place() -> Result<(Scratch, Output)> {
    let (scratch, pipeline) = planted()?;
    let output = Output::open(
        &scratch
            .0
            .join("out"),
        &pipeline,
    )?;
    Ok((scratch, output))
}

/// Writes `text` into the file at `path`, making its directories.
fn put(
    path: &Path,
    text: &str,
) -> io::Result<()> {
    if let Some(directory) = path.parent() {
        fs::create_dir_all(directory)?;
    }
    fs::write(path, text)
}

/// Returns the text of the file at `path`, or nothing if it cannot be read.
fn text(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

/// Returns all under `directory` but `.polaroid_run`: a file's bytes, a link's target, a directory.
fn files(directory: &Path) -> io::Result<BTreeMap<PathBuf, Vec<u8>>> {
    let mut found = BTreeMap::new();
    let mut todo = vec![directory.to_path_buf()];
    while let Some(next) = todo.pop() {
        for entry in fs::read_dir(next)? {
            let path = entry?.path();
            let kind = fs::symlink_metadata(&path)?;
            let seen = if path.ends_with(".polaroid_run") {
                continue;
            } else if kind.is_symlink() {
                format!("a link to {}", fs::read_link(&path)?.display()).into_bytes()
            } else if kind.is_dir() {
                todo.push(path.clone());
                b"a directory".to_vec()
            } else {
                fs::read(&path)?
            };
            found.insert(path, seen);
        }
    }
    Ok(found)
}

/// Returns the names in the `.polaroid_run` directory of `output`, in order.
fn kept(output: &Output) -> io::Result<Vec<String>> {
    let mut names = fs::read_dir(
        output
            .directory()
            .join(".polaroid_run"),
    )?
    .map(|entry| {
        entry.map(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
    })
    .collect::<io::Result<Vec<String>>>()?;
    names.sort();
    Ok(names)
}

/// Returns the pipeline of the file `fields`, checked with the runner's test blocks.
fn checked_file(fields: Value) -> Result<Pipeline> {
    checked_in(fields, Path::new(""))
}

/// Returns the pipeline of the file `fields`, checked in `pipeline_directory`.
fn checked_in(
    fields: Value,
    pipeline_directory: &Path,
) -> Result<Pipeline> {
    let mut file = json!({ "polars": polars::VERSION });
    if let (Some(file), Some(fields)) = (file.as_object_mut(), fields.as_object()) {
        file.extend(fields.clone());
    }
    let document: Document = serde_json::from_value(file)?;
    Ok(check(
        &document,
        &registry(),
        &Kernels::default(),
        Some(pipeline_directory),
    ))
}

/// Returns the pipeline of `nodes`, checked with the runner's test blocks.
fn checked(nodes: Value) -> Result<Pipeline> {
    checked_file(json!({ "nodes": nodes }))
}

/// Returns a node `id` of `block` that reads `inputs`, with `args`.
fn node(
    id: &str,
    block: &str,
    inputs: Value,
    args: Value,
) -> Value {
    json!({ "id": id, "block": block, "inputs": inputs, "args": args })
}

/// Returns a node `id` that makes the numbers `n`.
fn rows(
    id: &str,
    n: &[i64],
) -> Value {
    node(id, "rows", json!([]), json!({ "columns": { "n": n } }))
}

/// Returns a node `id` of `block` that writes the rows of `rows` to `path`, a file or a directory.
fn writer(
    id: &str,
    block: &str,
    path: &str,
) -> Value {
    let key = if block == "write_each" {
        "directory"
    } else {
        "path"
    };
    node(id, block, json!(["rows/frame"]), json!({ key: path }))
}

/// Returns a pipeline of the rows 1 and 2 and the `writers` of them.
fn writing(writers: Vec<Value>) -> Result<Pipeline> {
    let mut nodes = vec![rows("rows", &[1, 2])];
    nodes.extend(writers);
    checked(Value::Array(nodes))
}

/// Runs the writers `ids` of `pipeline` into `output`, and returns the fault if it fails.
fn wrote(
    pipeline: &Pipeline,
    ids: &[&str],
    output: &Output,
    mode: Mode,
) -> Option<Fault> {
    let writers: Vec<NodeId> = ids
        .iter()
        .map(|&id| id.into())
        .collect();
    run(pipeline, &[], &writers, output, mode).err()
}

/// Returns the frame written `node/output`.
fn frame(text: &str) -> Result<FrameId> {
    Ok(FrameId::try_from(text.to_owned())?)
}

/// Returns the numbers in the column `n` of `rows`.
fn numbers(rows: &DataFrame) -> Result<Vec<i64>> {
    Ok(rows
        .column("n")?
        .i64()?
        .into_no_null_iter()
        .collect())
}
