//! Groups of plugins in a pipeline file: found, handed to the registry, and used by their names.

use std::path::Path;

use polaroid_builtins::blocks;
use polaroid_core::registry::block;
use polaroid_core::{Document, Pipeline, Registry, Stage, State, check};
use polaroid_library::{Found, kernels};
use polars::prelude::*;
use serde_json::{Value, json};

use super::{Frame, gives};
use crate::groups::{keep, keeping};
use crate::shared::queries::frame;
use crate::{Result, Scratch, UTILS};

/// Returns the pipeline of `fields`: the built-ins, `frame` and the groups of the plugins found.
fn plugged(
    found: &Found,
    mut fields: Value,
) -> Result<Pipeline> {
    fields["polars"] = json!(polars::VERSION);
    fields["outputs"] = json!([]);
    let document: Document = serde_json::from_value(fields)?;
    let mut registry = Registry::new(
        blocks()
            .into_iter()
            .chain([block::<Frame, _, _>("frame")]),
    );
    for (plugin, groups) in &found.groups {
        registry.plugin(plugin, groups.clone());
    }
    Ok(check(
        &document,
        &registry,
        &kernels(found, &[]),
        Path::new(""),
    ))
}

/// Returns a file of the rows of `frame` and a use `u` of `group` that keeps a `key` over 1.
fn uses(group: &str) -> Value {
    let over = json!({ "BinaryExpr": {
        "left": { "Column": "key" }, "op": "Gt", "right": { "Literal": { "Dyn": { "Int": 1 } } },
    } });
    json!({ "nodes": [
        { "id": "rows", "block": "frame" },
        { "id": "u", "block": group, "inputs": ["rows/frame"], "with": { "keep": over } },
    ] })
}

#[test]
fn a_group_found_beside_a_library_or_alone_is_used_in_a_pipeline_file_by_its_name() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    scratch.write("first/plugins/utils/groups/keep.json", keep().to_string())?;
    scratch.write("first/plugins/kit/groups/keep.json", keep().to_string())?;
    let found = scratch.find();
    let expected = frame()?
        .lazy()
        .filter(col("key").gt(lit(1)));
    for group in ["utils.keep", "kit.keep"] {
        gives(&plugged(&found, uses(group))?, "u/frame", expected.clone())?;
    }
    Ok(())
}

#[test]
fn a_group_file_that_calls_a_library_by_its_path_is_found_and_each_use_of_it_is_refused() -> Result
{
    let scratch = Scratch::new()?;
    let ffi = keeping(json!({ "Function": {
        "input": [{ "Column": "key" }],
        "function": { "FfiPlugin": { "flags": {}, "lib": "/tmp/any.so", "symbol": "s", "kwargs": [] } },
    } }));
    scratch.write("first/plugins/kit/groups/ffi.json", ffi.to_string())?;
    let found = scratch.find();
    assert_eq!(found.refused, []);
    let pipeline = plugged(&found, uses("kit.ffi"))?;
    let why = "`kit.ffi`: the group calls a library by its path with `FfiPlugin`, and a group may load none";
    let state = pipeline
        .node(&"u".into())
        .map(|node| node.state.clone());
    let fault = match state {
        Some(State::Faulty(fault)) => Some((fault.stage, fault.why)),
        _ => None,
    };
    assert_eq!(fault, Some((Stage::Graph, why.to_owned())));
    assert_eq!(
        pipeline
            .order()
            .len(),
        2
    );
    Ok(())
}

#[test]
fn a_group_file_refused_leaves_its_use_without_a_group_and_is_no_reason_of_the_kernel_table()
-> Result {
    let scratch = Scratch::new()?;
    scratch.write("first/plugins/kit/groups/broken.json", "a text")?;
    let found = scratch.find();
    let pipeline = plugged(&found, uses("kit.broken"))?;
    let faults: Vec<String> = pipeline
        .faults()
        .map(ToString::to_string)
        .collect();
    assert_eq!(faults, ["u: the plugin `kit` has no group `broken`"]);
    let table = kernels(&found, &[]);
    assert_eq!(table.list().count(), 0);
    Ok(())
}
