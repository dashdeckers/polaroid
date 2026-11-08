//! The graph of the unfolded nodes: the order, loops, and each wire against what it reads.

mod order;
mod ports;

use std::collections::HashMap;

use self::order::{order, reads};
use self::ports::{Ports, ports};
use super::flat::{Flat, Found, Kind, Wire};
use super::why::{no_node, too_many};
use crate::document::Document;
use crate::fault::{Fault, Stage};
use crate::id::{FrameId, NodeId};
use crate::registry::Registry;

/// The order of the unfolded nodes, and the faults that the graph finds.
pub(super) struct Graph {
    /// The places of the nodes, each after the nodes it reads.
    pub(super) order: Vec<usize>,
    /// A block that the registry does not know, at stage `Args`.
    pub(super) unknown: Found,
    /// A loop, too many wires, or a wire to a frame that is not there.
    pub(super) wires: Found,
    /// The place and the frame of each read of each node, in the order of its inputs.
    pub(super) reads: Vec<Vec<(usize, FrameId)>>,
    /// The first input that is not wired, by the place of its node.
    pub(super) open: HashMap<usize, &'static str>,
}

/// The unfolded nodes with what the graph knows of each, to judge their wires.
struct Wiring<'n, 'a> {
    nodes: &'n [Flat<'a>],
    places: HashMap<&'n NodeId, usize>,
    ports: Vec<Result<Ports, String>>,
    /// The faults found before the graph; a wire to a faulty use is not judged.
    faulty: &'n [&'n Found],
}

/// Returns the order of `nodes`, the faults of their blocks and wires, and the inputs not wired.
pub(super) fn graph(
    nodes: &[Flat],
    faulty: &[&Found],
    document: &Document,
    registry: &Registry,
) -> Graph {
    let wiring = Wiring {
        nodes,
        places: nodes
            .iter()
            .enumerate()
            .map(|(at, node)| (&node.id, at))
            .collect(),
        ports: nodes
            .iter()
            .map(|node| ports(node, document, registry))
            .collect(),
        faulty,
    };
    let reads = reads(nodes, &wiring.places);
    let (order, on_loop) = order(&reads);
    let unknown = wiring
        .ports
        .iter()
        .enumerate()
        .filter_map(|(at, ports)| {
            Some((
                at,
                Fault::new(
                    Stage::Args,
                    ports
                        .clone()
                        .err()?,
                ),
            ))
        })
        .collect();
    let wires = nodes
        .iter()
        .zip(&wiring.ports)
        .enumerate()
        .filter_map(|(at, (node, ports))| {
            let (inputs, _) = ports
                .as_ref()
                .ok()?;
            let why = match on_loop.contains(&at) {
                true => format!("`{}` is on a loop", node.id),
                false => wiring.miswired(node, inputs)?,
            };
            Some((at, Fault::new(Stage::Graph, why)))
        })
        .collect();
    let open = nodes
        .iter()
        .zip(&wiring.ports)
        .enumerate()
        .filter_map(|(at, (node, ports))| {
            let (inputs, _) = ports
                .as_ref()
                .ok()?;
            let wired = |i: &usize| matches!(node.inputs.get(*i), Some(Some(_)));
            let (_, input) = inputs
                .iter()
                .enumerate()
                .find(|(i, _)| !wired(i))?;
            Some((at, *input))
        })
        .collect();
    Graph {
        order,
        unknown,
        wires,
        reads,
        open,
    }
}

impl Wiring<'_, '_> {
    /// Returns why the wires of `node` are refused: more than its `inputs`, or one to nothing.
    fn miswired(
        &self,
        node: &Flat,
        inputs: &[&str],
    ) -> Option<String> {
        let given = node.inputs.len();
        if given > inputs.len() {
            return Some(too_many(&node.stored.block, inputs.len(), given));
        }
        node.inputs
            .iter()
            .flatten()
            .find_map(|wire| match wire {
                Wire::Path(frame) => self.dangling(frame),
                Wire::Nowhere(_) => None,
            })
    }

    /// Returns why `frame` is no frame of the pipeline: its node or its output is not there.
    fn dangling(
        &self,
        frame: &FrameId,
    ) -> Option<String> {
        let Some(&at) = self
            .places
            .get(&frame.node)
        else {
            return Some(no_node(frame));
        };
        let read = self.nodes.get(at)?;
        match (read.kind, self.ports.get(at)?) {
            (Kind::Use(..), _)
                if self
                    .faulty
                    .iter()
                    .any(|found| found.contains_key(&at)) =>
            {
                None
            }
            (Kind::Use(..), _) => Some(format!("`{}` gives no `{}`", frame.node, frame.output)),
            (Kind::Block, Ok((_, outputs)))
                if !outputs.contains(
                    &frame
                        .output
                        .as_str(),
                ) =>
            {
                Some(format!(
                    "reads '{frame}', and `{}` gives no output '{}'",
                    read.stored.block, frame.output
                ))
            }
            (Kind::Block, _) => None,
        }
    }
}
