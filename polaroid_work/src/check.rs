//! A check as data: the core's pipeline without its plans, small however large the data is.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use polaroid_core::names::{self, Names};
use polaroid_core::{Document, Fault, FrameId, Name, NodeId, Pipeline, Registry, State};
use polars::prelude::Schema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a check found, as data: the window's whole knowledge of the pipeline.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Check {
    pub revision: u64,
    /// The faults of the file as a whole.
    pub file: Vec<Fault>,
    /// Every node by its path, in the order of the pipeline.
    pub nodes: IndexMap<NodeId, Found>,
    /// The nodes that a whole Run has write, or the fault for which it writes nothing.
    pub writers: Result<Vec<NodeId>, Fault>,
    /// The holes of each group as a schema, or why they cannot be told.
    pub holes: IndexMap<Name, Result<Value, Fault>>,
    /// The holes of each named expression, in the order a call gives them.
    pub functions: IndexMap<Name, Result<Value, Fault>>,
    /// What the form and the ports of each node asked for need.
    pub shown: HashMap<NodeId, Detail>,
}

/// A node as the check found it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Found {
    /// The name of its block, or of the group it is a card of.
    pub block: String,
    /// The frame each input reads, or none where it is not wired or leads to no node.
    pub inputs: Vec<Option<FrameId>>,
    /// False where its `enabled` resolved to false: it hands its first input on.
    pub is_enabled: bool,
    /// Whether it is sound, enabled and of a block that writes.
    pub writes: bool,
    pub state: State,
}

/// What a form and the ports of a node need: its columns, and its args with every name resolved.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Detail {
    /// The columns each input reads, in the order of the inputs; none where it is not wired.
    pub inputs: Vec<Option<Result<Schema, Fault>>>,
    /// The columns of each output, by its name.
    pub outputs: IndexMap<String, Result<Schema, Fault>>,
    pub args: Option<Value>,
}

impl Check {
    /// Returns what `pipeline` found of the file of `names` at `revision`, in detail for `shown`.
    pub(crate) fn of(
        pipeline: &Pipeline,
        registry: &Registry,
        names: Names,
        revision: u64,
        shown: &[NodeId],
    ) -> Check {
        let document = names.document;
        let writes: HashSet<NodeId> = pipeline
            .writes()
            .map(|writing| writing.frame.node)
            .collect();
        let found = |id: &NodeId| {
            let node = pipeline.node(id)?;
            let found = Found {
                block: node.block.clone(),
                inputs: node.inputs.clone(),
                is_enabled: node.enabled,
                writes: writes.contains(id),
                state: node.state.clone(),
            };
            Some((id.clone(), found))
        };
        let holes = |name: &Name| {
            let holes = pipeline.holes(name)?;
            Some((
                name.clone(),
                holes
                    .cloned()
                    .map_err(Fault::clone),
            ))
        };
        let told = |id: &NodeId| Some((id.clone(), detail(pipeline, registry, document, id)?));
        let groups = registry
            .groups()
            .map(|(name, _)| name);
        Check {
            revision,
            file: pipeline
                .file()
                .to_vec(),
            nodes: pipeline
                .order()
                .iter()
                .filter_map(found)
                .collect(),
            writers: pipeline
                .writers()
                .map_err(Fault::clone),
            holes: document
                .groups
                .keys()
                .chain(groups)
                .filter_map(holes)
                .collect(),
            functions: document
                .expressions
                .keys()
                .map(|name| (name.clone(), names::holes(names, name)))
                .collect(),
            shown: shown
                .iter()
                .filter_map(told)
                .collect(),
        }
    }
}

/// Returns the columns the node `id` reads and gives, and its resolved args, if it is there.
fn detail(
    pipeline: &Pipeline,
    registry: &Registry,
    document: &Document,
    id: &NodeId,
) -> Option<Detail> {
    let node = pipeline.node(id)?;
    let columns = |frame: &FrameId| {
        pipeline
            .columns(frame)
            .map(|columns| Schema::clone(&columns))
    };
    let output = |output: String| {
        let columns = columns(&FrameId::new(id.clone(), &output));
        (output, columns)
    };
    Some(Detail {
        inputs: node
            .inputs
            .iter()
            .map(|frame| {
                frame
                    .as_ref()
                    .map(columns)
            })
            .collect(),
        outputs: outputs(registry, document, &node.block)
            .map(output)
            .collect(),
        args: node.args.clone(),
    })
}

/// Returns the names of the outputs of `block`: a block's own, or the `output` nodes of a group.
fn outputs<'a>(
    registry: &'a Registry,
    document: &'a Document,
    block: &'a str,
) -> impl Iterator<Item = String> + 'a {
    let (_, own) = registry
        .ports(block)
        .unwrap_or_default();
    let ports = document
        .groups
        .iter()
        .chain(registry.groups())
        .filter(move |(name, _)| name.as_str() == block)
        .flat_map(|(_, group)| &group.nodes)
        .filter(|node| node.block == "output")
        .map(|node| node.id.to_string());
    own.iter()
        .map(|output| (*output).to_owned())
        .chain(ports)
}
