//! Columns: each sound node planned over empty frames with the columns of what it reads.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use polars::prelude::{DataFrame, IntoLazy, SchemaRef};

use super::flat::{Flat, Found};
use super::graph::Graph;
use super::read::Typed;
use crate::block::Input;
use crate::fault::{Fault, Stage, caught};
use crate::id::FrameId;
use crate::pipeline::plan;
use crate::registry::{Erased, Registry};

/// The columns of each output of a node, by the output's name.
pub(super) type Outputs = IndexMap<String, SchemaRef>;

/// The columns found for each node by place, and the faults of the nodes that have none.
pub(super) struct Columns {
    pub(super) found: HashMap<usize, Outputs>,
    pub(super) faults: Found,
}

/// Plans each `sound` node in order, one step at a time, so that no rows are read.
pub(super) fn columns(
    nodes: &[Flat],
    read: &[Typed],
    graph: &Graph,
    sound: &HashSet<usize>,
    registry: &Registry,
) -> Columns {
    let mut columns = Columns {
        found: HashMap::new(),
        faults: Found::new(),
    };
    for &at in graph
        .order
        .iter()
        .filter(|at| sound.contains(*at))
    {
        let reads = graph
            .reads
            .get(at)
            .map_or(&[][..], Vec::as_slice);
        let typed = read.get(at);
        let enabled = typed.is_some_and(|typed| typed.enabled);
        let block = typed.and_then(|typed| typed.block.as_ref());
        let outputs = nodes
            .get(at)
            .and_then(|node| registry.ports(&node.stored.block))
            .map_or(&[][..], |(_, outputs)| outputs);
        let found = match block {
            None => Ok(Outputs::new()),
            Some(block) => inputs(reads, &columns.found)
                .and_then(|inputs| planned(block, enabled, inputs, outputs)),
        };
        match found {
            Ok(found) => {
                columns
                    .found
                    .insert(at, found);
            }
            Err(fault) => {
                columns
                    .faults
                    .insert(at, fault);
            }
        }
    }
    columns
}

/// Returns an empty frame for each read, with the columns found for it, or the first read refused.
fn inputs(
    reads: &[(usize, FrameId)],
    found: &HashMap<usize, Outputs>,
) -> Result<Vec<Input>, Fault> {
    reads
        .iter()
        .map(|(at, frame)| {
            let columns = found
                .get(at)
                .and_then(|outputs| outputs.get(&frame.output))
                .ok_or_else(|| {
                    Fault::new(Stage::Graph, format!("reads '{frame}', which was refused"))
                })?;
            Ok(Input {
                frame: caught(|| DataFrame::empty_with_schema(columns).lazy())?,
                columns: columns.clone(),
            })
        })
        .collect()
}

/// Plans `block` on `inputs`, or passes the first on if not `enabled`, and asks for the columns.
fn planned(
    block: &Erased,
    enabled: bool,
    inputs: Vec<Input>,
    outputs: &[&str],
) -> Result<Outputs, Fault> {
    outputs
        .iter()
        .zip(plan(block, enabled, inputs)?)
        .map(|(output, mut plan)| {
            let schema = caught(|| plan.collect_schema())?.map_err(|e| {
                Fault::new(
                    Stage::Columns,
                    format!("Polars cannot tell its columns: {e}"),
                )
            })?;
            Ok((output.to_string(), schema))
        })
        .collect()
}
