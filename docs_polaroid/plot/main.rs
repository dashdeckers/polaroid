//! The block `plot`'s tests: each one pins a rule of the handbook, and its name says the rule.

mod faults;
mod run;
mod schema;

use std::error::Error;
use std::path::Path;

use polaroid_core::{
    Document,
    FrameId,
    Kernels,
    Pipeline,
    Pointer,
    Registry,
    Stage,
    caught,
    check,
};
use polars::prelude::{DataFrame, Engine, LazyFrame, OptFlags, cols};
use serde_json::{Value, json};

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// Returns a registry of the built-ins and `plot`, as the binary makes its own.
fn registry() -> Registry {
    Registry::new(
        polaroid_builtins::blocks()
            .into_iter()
            .chain(polaroid_plot::blocks()),
    )
}

/// Returns the pipeline of a `table` of `rows`, named `rows`, and a `plot` of `args`.
fn checked(
    rows: Value,
    args: Value,
) -> Result<Pipeline> {
    let nodes = json!([
        { "id": "rows", "block": "table", "inputs": [], "args": { "rows": rows } },
        { "id": "plot", "block": "plot", "inputs": ["rows/frame"], "args": args },
    ]);
    let file = json!({ "polars": polars::VERSION, "nodes": nodes });
    let document: Document = serde_json::from_value(file)?;
    Ok(check(
        &document,
        &registry(),
        &Kernels::default(),
        Some(Path::new("")),
    ))
}

/// Returns the stage, the place and the reason of each fault of the plot over `rows`.
fn faults(
    rows: Value,
    args: Value,
) -> Result<Vec<(Stage, Option<Pointer>, String)>> {
    Ok(checked(rows, args)?
        .faults()
        .map(|fault| (fault.stage, fault.at.clone(), fault.why.clone()))
        .collect())
}

/// Returns the frame `frame` of the node `node`.
fn frame(node: &str) -> FrameId {
    FrameId::new(node.into(), "frame")
}

/// Returns the plot's rows over `rows`, streamed as a run does; `keep` false drops the pictures.
fn rows(
    rows: Value,
    args: Value,
    keep: bool,
) -> Result<DataFrame> {
    let pipeline = checked(rows, args)?;
    let plan = pipeline
        .plans(&[frame("plot")])
        .into_iter()
        .next()
        .ok_or("no plan")??;
    let plan = match keep {
        true => plan,
        false => plan.drop(cols(["plot"])),
    };
    let plans = vec![plan.logical_plan];
    let all = caught(|| {
        LazyFrame::collect_all_with_engine(plans, Engine::Streaming, OptFlags::default())
    })??;
    Ok(all
        .into_iter()
        .next()
        .ok_or("no rows")?)
}

/// Returns the column `name` as a Polars expression in JSON.
fn column(name: &str) -> Value {
    json!({ "Column": name })
}

/// Returns the object `value` with the fields of `more` put in it.
fn with(
    mut value: Value,
    more: Value,
) -> Value {
    if let (Some(value), Some(more)) = (value.as_object_mut(), more.as_object()) {
        value.extend(more.clone());
    }
    value
}
