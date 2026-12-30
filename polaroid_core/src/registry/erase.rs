//! A block behind one erased type, with its calls kept as closures.

use std::fmt;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use polars::prelude::{DataFrame, FileWriteFormat, LazyFrame};
use serde::de::DeserializeOwned;
use serde_json::Value;
use serde_path_to_error::Segment;

use crate::block::{Block, Directory, Input, Sink, Write, WriteFiles, read_from};
use crate::fault::{Fault, Pointer, Refusal, Stage, caught};

/// A block's `plan`, given the inputs as a list.
type PlanCall = dyn Fn(Vec<Input>) -> Result<Vec<LazyFrame>, Fault> + Send + Sync;

/// A block's `write` of one file.
type WriteCall = dyn Fn(DataFrame, File) -> Result<(), Fault> + Send + Sync;

/// A block's `write` of many files into a directory.
type FilesCall = dyn Fn(DataFrame, &dyn Directory) -> Result<(), Fault> + Send + Sync;

/// A node's block, read from its args, with its type erased.
#[derive(Clone)]
pub struct Erased {
    plan: Arc<PlanCall>,
    reads: Vec<(PathBuf, bool)>,
    target: Option<(PathBuf, Writes)>,
}

/// The way a block's target is written: by Polars in a format, or by the block's own `write`.
#[derive(Clone)]
pub enum Writes {
    Sink(FileWriteFormat),
    Write(Arc<WriteCall>),
    WriteFiles(Arc<FilesCall>),
}

impl Erased {
    /// Returns the files the block reads as written, each with whether Polars reads it as a glob.
    pub fn reads(&self) -> &[(PathBuf, bool)] {
        &self.reads
    }

    /// Returns the file or directory the block writes, and how.
    pub fn target(&self) -> Option<(&Path, &Writes)> {
        self.target
            .as_ref()
            .map(|(path, writes)| (path.as_path(), writes))
    }

    /// Returns a plan for each output; a refusal is a fault at stage `Plan`.
    pub fn plan(
        &self,
        inputs: Vec<Input>,
    ) -> Result<Vec<LazyFrame>, Fault> {
        (self.plan)(inputs)
    }
}

impl fmt::Debug for Erased {
    /// Writes the files it reads and writes; its calls are closures, which print as `..`.
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let target = self
            .target
            .as_ref()
            .map(|(path, _)| path);
        f.debug_struct("Erased")
            .field("reads", &self.reads)
            .field("target", &target)
            .finish_non_exhaustive()
    }
}

/// Reads `args` into a `B` that only plans.
pub(super) fn plain<B: Block<N, M>, const N: usize, const M: usize>(
    args: &Value,
    pipeline_directory: &Path,
) -> Result<Erased, Refusal> {
    erased::<B, N, M>(args, pipeline_directory, |_| None)
}

/// Reads `args` into a `B` whose rows Polars writes.
pub(super) fn sinking<B: Sink<N>, const N: usize>(
    args: &Value,
    pipeline_directory: &Path,
) -> Result<Erased, Refusal> {
    erased::<B, N, 1>(args, pipeline_directory, |block| {
        Some((B::target(block).into(), Writes::Sink(block.format())))
    })
}

/// Reads `args` into a `B` whose own code writes one file.
pub(super) fn writing<B: Write<N>, const N: usize>(
    args: &Value,
    pipeline_directory: &Path,
) -> Result<Erased, Refusal> {
    erased::<B, N, 1>(args, pipeline_directory, |block| {
        let writer = block.clone();
        let write = move |rows, to| called(Stage::Run, || writer.write(rows, to));
        Some((B::target(block).into(), Writes::Write(Arc::new(write))))
    })
}

/// Reads `args` into a `B` whose own code writes many files into a directory.
pub(super) fn writing_files<B: WriteFiles<N>, const N: usize>(
    args: &Value,
    pipeline_directory: &Path,
) -> Result<Erased, Refusal> {
    erased::<B, N, 1>(args, pipeline_directory, |block| {
        let writer = block.clone();
        let write = move |rows, to: &dyn Directory| called(Stage::Run, || writer.write(rows, to));
        Some((B::target(block).into(), Writes::WriteFiles(Arc::new(write))))
    })
}

/// Runs `call` and turns a refusal or a panic into a fault.
pub(super) fn called<T>(
    stage: Stage,
    call: impl FnOnce() -> Result<T, Refusal>,
) -> Result<T, Fault> {
    caught(call)?.map_err(|refusal| Fault::refused(stage, refusal))
}

/// Reads `args` into a `B` that `valid` accepts, joins its reads, and erases it with its `target`.
fn erased<B: Block<N, M>, const N: usize, const M: usize>(
    args: &Value,
    pipeline_directory: &Path,
    target: impl FnOnce(&Arc<B>) -> Option<(PathBuf, Writes)>,
) -> Result<Erased, Refusal> {
    let mut block: B = typed(args)?;
    block.valid()?;
    let mut reads = Vec::new();
    for (path, glob) in block.reads() {
        reads.push((path.clone(), glob));
        *path = read_from(pipeline_directory, path, glob);
    }
    let block = Arc::new(block);
    let target = target(&block);
    let plan = move |inputs: Vec<Input>| {
        called(Stage::Plan, || {
            let given = inputs.len();
            let inputs = inputs
                .try_into()
                .map_err(|_| {
                    Refusal::of(format!(
                        "the block reads {N} inputs, and {given} were given"
                    ))
                })?;
            Ok(block
                .plan(inputs)?
                .into())
        })
    };
    Ok(Erased {
        plan: Arc::new(plan),
        reads,
        target,
    })
}

/// Reads `args` into a `T`, or refuses at the deepest key of serde's path that the args have. A
/// place that serde's reason starts with is under that key, and so is the key of a field that is
/// left out.
fn typed<T: DeserializeOwned>(args: &Value) -> Result<T, Refusal> {
    serde_path_to_error::deserialize(args).map_err(|e| {
        let at = e
            .path()
            .iter()
            .map_while(|segment| match segment {
                Segment::Seq { index } => Some(index.to_string()),
                Segment::Map { key } | Segment::Enum { variant: key } => Some(key.clone()),
                Segment::Unknown => None,
            })
            .scan(Pointer::from(""), |at, key| {
                *at = at.join(&key);
                Some(at.clone())
            })
            .take_while(|at| {
                args.pointer(at.as_str())
                    .is_some()
            })
            .last()
            .unwrap_or(Pointer::from(""));
        let said = e
            .into_inner()
            .to_string();
        // options are read in one piece, and say the place inside them before the reason
        let (inside, why) = said
            .strip_prefix('`')
            .filter(|said| said.starts_with('/'))
            .and_then(|said| said.split_once("`: "))
            .unwrap_or(("", &said));
        let at = Pointer::from(format!("{}{inside}", at.as_str()).as_str());
        let left_out = why
            .strip_prefix("missing field `")
            .and_then(|why| why.strip_suffix('`'));
        let at = left_out.map_or(at.clone(), |key| at.join(key));
        let is_empty = left_out.is_some() || why.starts_with("invalid type: null");
        // an item of a list has no name, so the list that it is in is named
        let name = at
            .keys()
            .filter(|key| {
                key.parse::<usize>()
                    .is_err()
            })
            .last()
            .filter(|_| is_empty);
        let why = name.map_or(why.to_owned(), |name| format!("`{name}` needs a value"));
        Refusal {
            at: Some(at).filter(|at| *at != Pointer::from("")),
            ..Refusal::of(why)
        }
    })
}
