//! `check`: a document, a registry and kernels in, a `Pipeline` out, its steps run in order.

mod columns;
mod file;
mod flat;
mod graph;
mod path;
mod read;
mod spread;
mod targets;
mod unfold;
mod why;

use std::path::{Path, PathBuf};

use serde_json::Value;

use self::flat::{Flat, Found, Kind, Wire};
pub use self::path::{POLAROID_DIRECTORY, overlaps, relative};
pub use self::read::always_enabled;
use crate::document::Document;
use crate::fault::Fault;
use crate::id::FrameId;
use crate::kernels::Kernels;
use crate::names::Names;
use crate::pipeline::{Checked, Pipeline, State};
use crate::registry::Registry;

/// Returns the pipeline of `document`, with a fault for each thing that is wrong. A file with no
/// place yet has no `pipeline_directory`, and its relative sources are refused.
pub fn check(
    document: &Document,
    registry: &Registry,
    kernels: &Kernels,
    pipeline_directory: Option<&Path>,
) -> Pipeline {
    let beside = pipeline_directory;
    let pipeline_directory = beside.map_or_else(PathBuf::new, Path::to_path_buf);
    let is_block = |name: &str| {
        registry
            .ports(name)
            .is_some()
    };
    if let Some(fault) = document.refused(is_block) {
        return Pipeline {
            file: vec![fault],
            pipeline_directory,
            ..Pipeline::default()
        };
    }
    let directory = file::directory(document);
    let unfolded = unfold::unfold(document, registry);
    let names = Names { document, kernels };
    let read = read::read(&unfolded.nodes, names, registry, beside);
    let alone = [&unfolded.faults, &read.faults];
    let graph = graph::graph(&unfolded.nodes, &alone, registry);
    let mut precedence = vec![
        &unfolded.faults,
        &graph.unknown,
        &read.faults,
        &graph.wires,
    ];
    let sound = spread::spread(&graph, &precedence).sound;
    let clashes = targets::clashes(
        &unfolded.nodes,
        &read.nodes,
        &sound,
        directory
            .as_deref()
            .ok(),
    );
    precedence.push(&clashes);
    let spread = spread::spread(&graph, &precedence);
    precedence.push(&spread.faults);
    let mut columns = columns::columns(
        &unfolded.nodes,
        &read.nodes,
        &graph,
        &spread.sound,
        registry,
    );
    precedence.push(&columns.faults);
    let order = graph
        .order
        .iter()
        .filter_map(|at| {
            unfolded
                .nodes
                .get(*at)
        })
        .map(|node| node.id.clone())
        .collect();
    let mut pipeline = Pipeline {
        order,
        keep: unfolded.keep,
        directory: directory
            .is_ok()
            .then(|| {
                document
                    .directory
                    .clone()
            }),
        file: directory
            .err()
            .into_iter()
            .chain(file::expressions(document))
            .collect(),
        holes: read.holes,
        pipeline_directory,
        ..Pipeline::default()
    };
    for ((at, node), typed) in unfolded
        .nodes
        .iter()
        .enumerate()
        .zip(read.nodes)
    {
        let reads = graph
            .reads
            .get(at)
            .map_or(&[][..], Vec::as_slice);
        let state = state(at, node, &precedence, &spread.incomplete);
        let checked = checked(node, typed.args, typed.enabled, reads, state);
        if let (false, Some(block)) = (matches!(checked.state, State::Faulty(_)), typed.block) {
            pipeline
                .blocks
                .insert(node.id.clone(), block);
        }
        if let Some(outputs) = columns
            .found
            .remove(&at)
        {
            pipeline
                .columns
                .insert(node.id.clone(), outputs);
        }
        pipeline
            .nodes
            .insert(node.id.clone(), checked);
    }
    pipeline
}

/// Makes the `Checked` of `node` with its args, `enabled`, the frames it `reads`, and its state.
fn checked(
    node: &Flat,
    args: Option<Value>,
    enabled: bool,
    reads: &[(usize, FrameId)],
    state: State,
) -> Checked {
    Checked {
        block: node
            .stored
            .block
            .clone(),
        is_use: matches!(node.kind, Kind::Use(..)),
        inputs: node
            .inputs
            .iter()
            .map(|wire| match wire {
                Some(Wire::Path(frame))
                    if reads
                        .iter()
                        .any(|(_, read)| read == frame) =>
                {
                    Some(frame.clone())
                }
                _ => None,
            })
            .collect(),
        args,
        enabled,
        state,
    }
}

/// Returns the state of the node at `at`: faulty by `precedence`, else incomplete, else sound.
fn state(
    at: usize,
    node: &Flat,
    precedence: &[&Found],
    incomplete: &Found,
) -> State {
    let mine = |fault: &Fault| Fault {
        node: Some(node.id.clone()),
        ..fault.clone()
    };
    let fault = precedence
        .iter()
        .find_map(|found| found.get(&at));
    match (fault, incomplete.get(&at)) {
        (Some(fault), _) => State::Faulty(mine(fault)),
        (None, Some(fault)) => State::Incomplete(mine(fault)),
        (None, None) => State::Sound,
    }
}
