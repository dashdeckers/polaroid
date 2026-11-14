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
    reads: Vec<PathBuf>,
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
    /// Returns the files the block reads.
    pub fn reads(&self) -> &[PathBuf] {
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
    let (block, reads) = valid(args, pipeline_directory)?;
    Ok(erased::<B, N, M>(Arc::new(block), reads, None))
}

/// Reads `args` into a `B` whose rows Polars writes.
pub(super) fn sinking<B: Sink<N>, const N: usize>(
    args: &Value,
    pipeline_directory: &Path,
) -> Result<Erased, Refusal> {
    writer(args, pipeline_directory, B::target, |block| {
        Writes::Sink(block.format())
    })
}

/// Reads `args` into a `B` whose own code writes one file.
pub(super) fn writing<B: Write<N>, const N: usize>(
    args: &Value,
    pipeline_directory: &Path,
) -> Result<Erased, Refusal> {
    writer(args, pipeline_directory, B::target, |block| {
        Writes::Write(Arc::new(move |rows, to| {
            called(Stage::Run, || block.write(rows, to))
        }))
    })
}

/// Reads `args` into a `B` whose own code writes many files into a directory.
pub(super) fn writing_files<B: WriteFiles<N>, const N: usize>(
    args: &Value,
    pipeline_directory: &Path,
) -> Result<Erased, Refusal> {
    writer(args, pipeline_directory, B::target, |block| {
        Writes::WriteFiles(Arc::new(move |rows, to: &dyn Directory| {
            called(Stage::Run, || block.write(rows, to))
        }))
    })
}

/// Runs `call` and turns a refusal or a panic into a fault.
pub(super) fn called<T>(
    stage: Stage,
    call: impl FnOnce() -> Result<T, Refusal>,
) -> Result<T, Fault> {
    caught(call)?.map_err(|refusal| Fault::refused(stage, refusal))
}

/// Erases `block`, keeping the files it reads as written and the file it writes.
fn erased<B: Block<N, M>, const N: usize, const M: usize>(
    block: Arc<B>,
    reads: Vec<PathBuf>,
    target: Option<(PathBuf, Writes)>,
) -> Erased {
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
    Erased {
        plan: Arc::new(plan),
        reads,
        target,
    }
}

/// Reads `args` into a `B` that writes its `target` as `writes` says.
fn writer<B: Block<N, 1>, const N: usize>(
    args: &Value,
    pipeline_directory: &Path,
    target: fn(&B) -> &Path,
    writes: impl FnOnce(Arc<B>) -> Writes,
) -> Result<Erased, Refusal> {
    let (block, reads) = valid(args, pipeline_directory)?;
    let block = Arc::new(block);
    let target = target(&block).to_path_buf();
    let writes = writes(block.clone());
    Ok(erased::<B, N, 1>(block, reads, Some((target, writes))))
}

/// Reads `args` into a `B` that `valid` accepts, joins its reads, and returns them as written too.
fn valid<B: Block<N, M>, const N: usize, const M: usize>(
    args: &Value,
    pipeline_directory: &Path,
) -> Result<(B, Vec<PathBuf>), Refusal> {
    let mut block: B = typed(args)?;
    block.valid()?;
    let mut written = Vec::new();
    for path in block.reads() {
        written.push(path.clone());
        *path = read_from(pipeline_directory, path);
    }
    Ok((block, written))
}

/// Reads `args` into a `T`, or refuses at the deepest key of serde's path that the args have.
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
            .last();
        Refusal {
            at,
            ..Refusal::of(
                e.into_inner()
                    .to_string(),
            )
        }
    })
}
