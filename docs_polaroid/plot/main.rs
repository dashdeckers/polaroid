//! The plot's tests: each one pins a rule of the handbook, and its name says the rule.

mod args;
mod bars;
mod between;
mod block;
mod cells;
mod choices;
mod columns;
mod demo;
mod dots;
mod examples;
mod facets;
mod figures;
mod legends;
mod limits;
mod marks;
mod names;
mod own;
mod panels;
mod picture;
mod pictures;
mod ranked;
mod segments;
mod share;
mod spans;
mod split;
mod wrap;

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
use polaroid_plot::{Plot, draw};
use polars::prelude::{DataFrame, Engine, LazyFrame, OptFlags, cols};
use serde_json::{Value, json};
use zink_figure::Figure;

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
        Path::new(""),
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

/// Returns the frame `output` of the node `node`.
fn frame(node: &str) -> FrameId {
    FrameId::new(node.into(), "frame")
}

/// Returns the names of the columns the check finds for the plot over `rows`.
fn columns(
    rows: Value,
    args: Value,
) -> Result<Vec<String>> {
    Ok(checked(rows, args)?
        .columns(&frame("plot"))?
        .iter_names()
        .map(|name| name.to_string())
        .collect())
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

/// Returns the figure of each row of the plot over `rows`, as the editor draws them.
fn figures(
    table: Value,
    args: Value,
) -> Result<Vec<Figure<'static>>> {
    let pipeline = checked(table.clone(), args.clone())?;
    let input = pipeline.columns(&frame("rows"))?;
    let gathered = rows(table, args.clone(), false)?;
    let plot: Plot = serde_json::from_value(args)?;
    draw(&plot, &input, &gathered).map_err(|refusal| refusal.why.into())
}

/// Returns the place and the reason of the refusal of drawing the plot over `table`, if refused.
fn refused(
    table: Value,
    args: Value,
) -> Result<Option<(String, String)>> {
    let pipeline = checked(table.clone(), args.clone())?;
    let input = pipeline.columns(&frame("rows"))?;
    let gathered = rows(table, args.clone(), false)?;
    let plot: Plot = serde_json::from_value(args)?;
    Ok(draw(&plot, &input, &gathered)
        .err()
        .map(|refusal| {
            let at = refusal
                .at
                .map(|at| {
                    at.as_str()
                        .to_owned()
                })
                .unwrap_or_default();
            (at, refusal.why)
        }))
}

/// Returns the column `name` as a Polars expression in JSON.
fn column(name: &str) -> Value {
    json!({ "Column": name })
}

/// Returns the first value of the column `name`, as Polars' `first()` writes it in JSON.
fn first(name: &str) -> Value {
    json!({ "Agg": { "First": column(name) } })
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

/// Sets `key` of the object at `at` in `args` to `value`, failing where there is no object.
fn set(
    args: &mut Value,
    at: &str,
    key: &str,
    value: Value,
) -> Result {
    args.pointer_mut(at)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| format!("no object at {at}"))?
        .insert(key.to_owned(), value);
    Ok(())
}
