//! The blocks a program knows, by name: each behind one erased type, with the schema of its args.

mod erase;
mod schema;
mod unknown;

use std::path::Path;

use indexmap::IndexMap;
use polars::prelude::LazyFrame;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::Deserialize;
use serde_json::Value;

pub use self::erase::{Erased, Writes};
use self::erase::{called, plain, sinking, writing, writing_files};
use self::schema::{flattens, schemas};
use self::unknown::unknown;
use crate::block::{Block, Input, Sink, Write, WriteFiles};
use crate::fault::{Fault, Refusal, Stage};
use crate::schema::open;

/// Every block a program knows, by name, in the order they were registered.
pub struct Registry {
    entries: IndexMap<&'static str, (Entry, Value)>,
    /// The `$defs` that every schema of the registry points into.
    defs: Value,
}

/// A block type registered under a name, by `block`, `sink`, `write` or `write_files`.
pub struct Entry {
    name: &'static str,
    inputs: &'static [&'static str],
    outputs: &'static [&'static str],
    schema: fn(&mut SchemaGenerator) -> Schema,
    read: fn(&Value, &Path) -> Result<Erased, Refusal>,
}

/// Hands its frame on, into a group or out of it.
#[derive(Deserialize, JsonSchema)]
struct GroupPort {}

impl Block for GroupPort {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame])
    }
}

/// Registers `B` under `name`, as a block that only plans.
pub fn block<B: Block<N, M>, const N: usize, const M: usize>(name: &'static str) -> Entry {
    Entry::of::<B, N, M>(name, plain::<B, N, M>)
}

/// Registers `B` under `name`, as a block whose rows Polars writes.
pub fn sink<B: Sink<N>, const N: usize>(name: &'static str) -> Entry {
    Entry::of::<B, N, 1>(name, sinking::<B, N>)
}

/// Registers `B` under `name`, as a block whose own code writes one file.
pub fn write<B: Write<N>, const N: usize>(name: &'static str) -> Entry {
    Entry::of::<B, N, 1>(name, writing::<B, N>)
}

/// Registers `B` under `name`, as a block whose own code writes many files into a directory.
pub fn write_files<B: WriteFiles<N>, const N: usize>(name: &'static str) -> Entry {
    Entry::of::<B, N, 1>(name, writing_files::<B, N>)
}

impl Entry {
    /// Makes the entry of `B`, with `read` to read its args.
    fn of<B: Block<N, M>, const N: usize, const M: usize>(
        name: &'static str,
        read: fn(&Value, &Path) -> Result<Erased, Refusal>,
    ) -> Entry {
        Entry {
            name,
            inputs: &B::INPUTS,
            outputs: &B::OUTPUTS,
            schema: |generator| generator.subschema_for::<B>(),
            read,
        }
    }
}

impl Registry {
    /// Makes a registry of `input`, `output` and `entries`, and panics at a mistake in one.
    pub fn new(entries: impl IntoIterator<Item = Entry>) -> Registry {
        let entries: Vec<Entry> = [
            block::<GroupPort, 1, 1>("input"),
            block::<GroupPort, 1, 1>("output"),
        ]
        .into_iter()
        .chain(entries)
        .collect();
        let (schemas, defs) = schemas(&entries);
        let mut registered = IndexMap::new();
        for (entry, schema) in entries
            .into_iter()
            .zip(schemas)
        {
            if let Some(why) = mistake(&entry, &schema, &defs, &registered) {
                panic!("block `{}`: {why}", entry.name);
            }
            registered.insert(entry.name, (entry, schema));
        }
        Registry {
            entries: registered,
            defs,
        }
    }

    /// Returns the name of every block, in the order they were registered.
    pub fn names(&self) -> impl Iterator<Item = &'static str> {
        self.entries
            .keys()
            .copied()
    }

    /// Returns the names of the inputs and of the outputs of the block `name`.
    pub fn ports(
        &self,
        name: &str,
    ) -> Option<(&'static [&'static str], &'static [&'static str])> {
        self.entries
            .get(name)
            .map(|(entry, _)| (entry.inputs, entry.outputs))
    }

    /// Reads `args` of a document `check` accepted into the block `name`; a fault is at an arg.
    pub fn read(
        &self,
        name: &str,
        args: &Value,
        pipeline_directory: &Path,
    ) -> Result<Erased, Fault> {
        let Some((entry, schema)) = self
            .entries
            .get(name)
        else {
            return Err(Fault::new(
                Stage::Args,
                format!("no block is called `{name}`"),
            ));
        };
        called(Stage::Args, || {
            unknown(&self.defs, schema, args)?;
            (entry.read)(args, pipeline_directory)
        })
    }
}

/// Returns the first mistake in `entry`, given the blocks registered before it.
fn mistake(
    entry: &Entry,
    schema: &Value,
    defs: &Value,
    registered: &IndexMap<&str, (Entry, Value)>,
) -> Option<String> {
    let slashed = entry
        .outputs
        .iter()
        .find(|output| output.contains('/'));
    [
        registered
            .contains_key(entry.name)
            .then(|| "the name is taken".to_owned()),
        entry
            .name
            .contains('/')
            .then(|| "its name has a `/`".to_owned()),
        misnamed("input", entry.inputs),
        misnamed("output", entry.outputs),
        slashed.map(|output| format!("the output `{output}` has a `/`")),
        flattens(open(defs, schema)).then(|| "it flattens a map or an enum".to_owned()),
    ]
    .into_iter()
    .flatten()
    .next()
}

/// Returns a reason if a port of one `kind` has no name, or has the name of another.
fn misnamed(
    kind: &str,
    ports: &[&str],
) -> Option<String> {
    ports
        .iter()
        .enumerate()
        .find_map(|(i, port)| match port.is_empty() {
            true => Some(format!("one of its {kind}s has no name")),
            false => ports
                .iter()
                .take(i)
                .any(|before| before == port)
                .then(|| format!("two of its {kind}s are called `{port}`")),
        })
}
