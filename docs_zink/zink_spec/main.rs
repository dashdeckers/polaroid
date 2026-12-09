//! zink_spec's tests: each one pins a rule of the plot spec, and its name says the rule.

mod args;
mod bars;
mod between;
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
mod plan;
mod ranked;
mod segments;
mod share;
mod spans;
mod split;
mod table;
mod view;
mod wrap;

use std::error::Error;

use polars::prelude::{DataFrame, Engine, IntoLazy, LazyFrame, OptFlags, SchemaRef, cols};
use serde_json::{Value, json};
use zink_figure::Figure;
use zink_spec::{Plot, draw, plan, valid};

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// What a refusal is of: the spec alone, read from JSON and judged by `valid`, or `plan`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Of {
    Spec,
    Plan,
}

/// A refusal: what it is of, the place in the spec it is at, if one, and why.
type Refusal = (Of, Option<String>, String);

/// Returns the plot of `args`, read from JSON.
fn plot(args: Value) -> Result<Plot> {
    Ok(serde_json::from_value(args)?)
}

/// Returns the refusal of the spec alone: of reading `args`, or of `valid`.
fn spec_refusal(args: &Value) -> Option<Refusal> {
    match serde_json::from_value::<Plot>(args.clone()) {
        Err(wrong) => Some((Of::Spec, None, wrong.to_string())),
        Ok(plot) => valid(&plot)
            .err()
            .map(|error| (Of::Spec, error.at, error.why)),
    }
}

/// Returns the refusal of the plot over `rows`: of the spec alone, else of `plan` over its columns.
fn refusal(
    rows: Value,
    args: Value,
) -> Result<Option<Refusal>> {
    if let Some(refused) = spec_refusal(&args) {
        return Ok(Some(refused));
    }
    let (frame, input) = input(&rows)?;
    let refused = plan(&plot(args)?, frame, &input).err();
    Ok(refused.map(|error| (Of::Plan, error.at, error.why)))
}

/// Returns the frame of `rows` as a plan, and its columns.
fn input(rows: &Value) -> Result<(LazyFrame, SchemaRef)> {
    let frame = table::frame(rows)?;
    let columns = frame
        .schema()
        .clone();
    Ok((frame.lazy(), columns))
}

/// Returns the plan of the plot over `rows`; a refusal is an error.
fn planned(
    rows: Value,
    args: Value,
) -> Result<LazyFrame> {
    let (frame, input) = input(&rows)?;
    Ok(plan(&plot(args)?, frame, &input)?)
}

/// Returns the columns of the plan of the plot over `rows`, with their types.
fn schema(
    rows: Value,
    args: Value,
) -> Result<SchemaRef> {
    Ok(planned(rows, args)?.collect_schema()?)
}

/// Returns the names of the columns of the plan of the plot over `rows`.
fn columns(
    rows: Value,
    args: Value,
) -> Result<Vec<String>> {
    Ok(schema(rows, args)?
        .iter_names()
        .map(|name| name.to_string())
        .collect())
}

/// Returns the plot's rows over `rows`, streamed; `keep` false drops `plot`.
fn rows(
    rows: Value,
    args: Value,
    keep: bool,
) -> Result<DataFrame> {
    let plan = planned(rows, args)?;
    let plan = match keep {
        true => plan,
        false => plan.drop(cols(["plot"])),
    };
    let plans = vec![plan.logical_plan];
    let all = LazyFrame::collect_all_with_engine(plans, Engine::Streaming, OptFlags::default())?;
    Ok(all
        .into_iter()
        .next()
        .ok_or("no rows")?)
}

/// Returns the figure of each row of the plot over `table`, drawn from its rows without `plot`.
fn figures(
    table: Value,
    args: Value,
) -> Result<Vec<Figure<'static>>> {
    let (_, input) = input(&table)?;
    let gathered = rows(table, args.clone(), false)?;
    let plot = plot(args)?;
    draw(&plot, &input, &gathered).map_err(|refusal| refusal.why.into())
}

/// Returns the place and the reason of the refusal of drawing the plot over `table`, if refused.
fn refused(
    table: Value,
    args: Value,
) -> Result<Option<(String, String)>> {
    let (_, input) = input(&table)?;
    let gathered = rows(table, args.clone(), false)?;
    let plot = plot(args)?;
    Ok(draw(&plot, &input, &gathered)
        .err()
        .map(|refusal| {
            let at = refusal
                .at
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
