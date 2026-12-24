//! Plans built when asked: each block's `plan` called once on the real plans of what it reads.

use std::collections::HashMap;

use polars::prelude::{DataFrame, IntoLazy, LazyFrame, SchemaRef, ensure_matching_schema};

use super::{Checked, Pipeline, State, Writing, plan};
use crate::block::Input;
use crate::fault::{Fault, Stage};
use crate::id::{FrameId, NodeId};

/// The plans of each node's frames by the output's name, or the fault that stopped them.
type Plans = HashMap<NodeId, Result<HashMap<String, LazyFrame>, Fault>>;

impl Pipeline {
    /// Returns the columns of `frame` that `check` found, or the fault that says why.
    pub fn columns(
        &self,
        frame: &FrameId,
    ) -> Result<SchemaRef, Fault> {
        let frame = self.led(frame)?;
        self.columns
            .get(&frame.node)
            .and_then(|outputs| outputs.get(&frame.output))
            .cloned()
            .ok_or_else(|| self.missing(&frame))
    }

    /// Returns the plans of `frames` in the order asked, with each node planned once.
    pub fn plans(
        &self,
        frames: &[FrameId],
    ) -> Vec<Result<LazyFrame, Fault>> {
        self.plans_with(frames, &HashMap::new())
    }

    /// Returns the plans of `frames` as `plans` does, with each frame of `kept` read from its rows.
    pub fn plans_with(
        &self,
        frames: &[FrameId],
        kept: &HashMap<FrameId, DataFrame>,
    ) -> Vec<Result<LazyFrame, Fault>> {
        let wanted: Vec<Result<FrameId, Fault>> = frames
            .iter()
            .map(|frame| {
                let frame = self.led(frame)?;
                self.columns(&frame)?;
                Ok(frame)
            })
            .collect();
        let needed = self.needed(
            wanted
                .iter()
                .flatten(),
            kept,
        );
        let mut plans = Plans::new();
        for id in self
            .order
            .iter()
            .filter(|id| needed.contains(*id))
        {
            let planned = self.planned(id, &plans, kept);
            plans.insert(id.clone(), planned);
        }
        wanted
            .into_iter()
            .map(|frame| self.taken(&plans, kept, &frame?))
            .collect()
    }

    /// Returns each sound node that writes and is enabled, in order.
    pub fn writes(&self) -> impl Iterator<Item = Writing<'_>> {
        self.order
            .iter()
            .filter(|id| {
                self.nodes
                    .get(*id)
                    .is_some_and(|node| node.state == State::Sound && node.enabled)
            })
            .filter_map(|id| {
                let (target, writes) = self
                    .blocks
                    .get(id)?
                    .target()?;
                let output = self
                    .columns
                    .get(id)?
                    .keys()
                    .next()?;
                Some(Writing {
                    frame: FrameId::new(id.clone(), output),
                    target,
                    writes,
                })
            })
    }

    /// Returns the nodes that a Run has write, or the first fault of the file: a file with a fault
    /// writes nothing.
    pub fn writers(&self) -> Result<Vec<NodeId>, &Fault> {
        match self.faults().next() {
            Some(fault) => Err(fault),
            None => Ok(self
                .writes()
                .map(|writing| writing.frame.node)
                .collect()),
        }
    }

    /// Returns the plans of the frames of the node `id`, or the fault of it or of a node above.
    fn planned(
        &self,
        id: &NodeId,
        plans: &Plans,
        kept: &HashMap<FrameId, DataFrame>,
    ) -> Result<HashMap<String, LazyFrame>, Fault> {
        let inputs = self
            .inputs(id)
            .map(|frame| {
                Ok(Input {
                    frame: self.taken(plans, kept, frame)?,
                    columns: self.columns(frame)?,
                })
            })
            .collect::<Result<Vec<Input>, Fault>>()?;
        let (Some(node), Some(block), Some(outputs)) = (
            self.nodes.get(id),
            self.blocks.get(id),
            self.columns.get(id),
        ) else {
            return Ok(HashMap::new());
        };
        let planned = plan(block, node.enabled, inputs).map_err(|fault| Fault {
            node: Some(id.clone()),
            ..fault
        })?;
        Ok(outputs
            .keys()
            .cloned()
            .zip(planned)
            .collect())
    }

    /// Returns the kept rows of `frame` if their columns are as checked, or its plan among `plans`.
    fn taken(
        &self,
        plans: &Plans,
        kept: &HashMap<FrameId, DataFrame>,
        frame: &FrameId,
    ) -> Result<LazyFrame, Fault> {
        if let Some(rows) = kept.get(frame) {
            ensure_matching_schema(&**rows.schema(), &*self.columns(frame)?).map_err(|e| {
                let why = format!(
                    "the rows kept for '{frame}' differ from the check's, the kept rows first: {e}"
                );
                Fault {
                    node: Some(frame.node.clone()),
                    ..Fault::new(Stage::Columns, why)
                }
            })?;
            return Ok(rows.clone().lazy());
        }
        plans
            .get(&frame.node)
            .ok_or_else(|| self.missing(frame))?
            .as_ref()
            .map_err(Fault::clone)?
            .get(&frame.output)
            .cloned()
            .ok_or_else(|| self.missing(frame))
    }

    /// Returns `frame` as the pipeline names it: a use's output is the frame of its `output` node.
    pub fn led(
        &self,
        frame: &FrameId,
    ) -> Result<FrameId, Fault> {
        let is_use = self
            .nodes
            .get(&frame.node)
            .is_some_and(|node| node.is_use);
        if !is_use {
            return Ok(frame.clone());
        }
        let output = frame.node.join(
            &frame
                .output
                .as_str()
                .into(),
        );
        match self
            .nodes
            .get(&output)
        {
            Some(node) if node.block == "output" => Ok(FrameId::new(output, "frame")),
            _ => Err(self.missing(frame)),
        }
    }

    /// Returns why `frame` has no columns: no node, a faulty or incomplete one, or no such output.
    fn missing(
        &self,
        frame: &FrameId,
    ) -> Fault {
        let id = &frame.node;
        let graph = |why: String| Fault {
            node: Some(id.clone()),
            ..Fault::new(Stage::Graph, why)
        };
        match self.nodes.get(id) {
            None => graph(format!("there is no node '{id}'")),
            Some(Checked {
                state: State::Faulty(fault) | State::Incomplete(fault),
                ..
            }) => fault.clone(),
            Some(node) => graph(format!(
                "`{}` gives no output '{}'",
                node.block, frame.output
            )),
        }
    }
}
