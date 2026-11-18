//! `check`: the faults, the incomplete nodes and the columns of every frame, as JSON and as lines.

use std::path::Path;

use polaroid_core::{Document, Fault, FrameId, Pipeline, Registry};
use polaroid_trust::User;
use serde_json::{Map, Value, json};

use crate::opened::{incomplete, opened};
use crate::plugins::Plugins;
use crate::print::{self, Status};

/// Checks `file` with the plugins that may load, prints the JSON and the lines, returns the status.
pub fn check(
    file: &Path,
    allow: &[String],
    registry: &mut Registry,
    user: &User,
) -> Status {
    let document = match Document::load(file) {
        Ok(document) => document,
        Err(fault) => return found(&[&fault], &[], Map::new(), &[]),
    };
    let plugins = match Plugins::loaded(user, Some(file), allow) {
        Ok(plugins) => plugins,
        Err(status) => return status,
    };
    plugins.register(registry);
    let pipeline = opened(&document, file, registry, &plugins.kernels());
    found(
        &pipeline
            .faults()
            .collect::<Vec<_>>(),
        &incomplete(&pipeline),
        columns(&pipeline, registry),
        &plugins.lines(),
    )
}

/// Prints the JSON of `faults`, `incomplete` and `columns`, then `lines` and the faults as lines.
fn found(
    faults: &[&Fault],
    incomplete: &[&Fault],
    columns: Map<String, Value>,
    lines: &[String],
) -> Status {
    let found = json!({ "faults": faults, "incomplete": incomplete, "columns": columns });
    let printed = print::out(&found.to_string());
    for line in lines {
        print::err(line);
    }
    for fault in faults {
        print::err(&fault.to_string());
    }
    match (printed, faults.is_empty()) {
        (Status::Failed, _) => Status::Failed,
        (_, true) => Status::Done,
        (_, false) => Status::Faults,
    }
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
