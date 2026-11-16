//! `check`: the faults, the incomplete nodes and the columns of every frame, as JSON and as lines.

use std::path::Path;

use polaroid_core::{Fault, FrameId, Pipeline, Registry, State};
use polaroid_trust::User;
use serde_json::{Map, Value, json};

use crate::opened::{opened, plugins};
use crate::print::{self, Status};

/// Checks `file` with the plugins that may load, prints the JSON and the lines, and the status.
pub fn check(
    file: &Path,
    allow: &[String],
    registry: &Registry,
    user: &Result<User, String>,
) -> Status {
    let plugins = match plugins(Some(file), allow, user) {
        Ok(plugins) => plugins,
        Err(status) => return status,
    };
    let opened = opened(file, registry, &plugins.kernels());
    let (faults, incomplete, columns) = match &opened {
        Ok(pipeline) => (
            pipeline
                .faults()
                .collect(),
            incomplete(pipeline),
            columns(pipeline, registry),
        ),
        Err(fault) => (vec![fault], Vec::new(), Map::new()),
    };
    let found = json!({ "faults": faults, "incomplete": incomplete, "columns": columns });
    let printed = print::out(&found.to_string());
    for line in plugins.lines() {
        print::err(&line);
    }
    for fault in &faults {
        print::err(&fault.to_string());
    }
    match (printed, faults.is_empty()) {
        (Status::Failed, _) => Status::Failed,
        (_, true) => Status::Done,
        (_, false) => Status::Faults,
    }
}

/// Returns the fault of each incomplete node, in order.
fn incomplete(pipeline: &Pipeline) -> Vec<&Fault> {
    pipeline
        .order()
        .iter()
        .filter_map(|id| {
            match &pipeline
                .node(id)?
                .state
            {
                State::Incomplete(fault) => Some(fault),
                _ => None,
            }
        })
        .collect()
}

/// Returns each frame of the nodes in order that has columns, with each column's name and type.
fn columns(
    pipeline: &Pipeline,
    registry: &Registry,
) -> Map<String, Value> {
    pipeline
        .order()
        .iter()
        .filter_map(|id| Some((id, pipeline.node(id)?)))
        .flat_map(|(id, node)| {
            let (_, outputs) = registry
                .ports(&node.block)
                .unwrap_or_default();
            outputs
                .iter()
                .map(|output| FrameId::new(id.clone(), output))
        })
        .filter_map(|frame| {
            let columns = pipeline
                .columns(&frame)
                .ok()?;
            let pairs = columns
                .iter()
                .map(|(name, kind)| {
                    json!([
                        name.as_str(),
                        kind.to_string()
                    ])
                })
                .collect();
            Some((frame.to_string(), Value::Array(pairs)))
        })
        .collect()
}
