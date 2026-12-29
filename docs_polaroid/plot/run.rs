//! The column `plot` in a run: a row that cannot be drawn fails it, and the runner leaves it out.

use std::collections::HashMap;

use polaroid_run::collect_with;
use polars::prelude::PlSmallStr;
use serde_json::{Value, json};

use super::{Result, checked, column, frame, rows};

/// Returns two rows of lists; the second has a `y` shorter than its `x`.
fn uneven() -> (Value, Value) {
    let table = json!([
        { "x": [0.0, 1.0], "y": [1.0, 2.0] },
        { "x": [0.0, 1.0, 2.0], "y": [1.0] },
    ]);
    let args = json!({
        "figures": "row",
        "layers": [{ "mark": "line", "x": column("x"), "y": column("y") }],
        "width": 300, "height": 200, "format": "png",
    });
    (table, args)
}

#[test]
fn a_row_that_cannot_be_drawn_fails_the_run_with_its_row_and_its_channel() -> Result {
    let (table, args) = uneven();
    let failed = rows(table, args, true)
        .err()
        .ok_or("the rows were drawn")?
        .to_string();
    let why = "row 1, `/layers/0/y`: this has lists of other lengths than `/layers/0/x`";
    assert!(failed.contains(why), "{failed}");
    Ok(())
}

#[test]
fn the_runner_collects_a_plot_frame_without_plot_and_draws_no_picture() -> Result {
    let (table, args) = uneven();
    let pipeline = checked(table, args)?;
    let without = HashMap::from([(frame("plot"), vec![PlSmallStr::from("plot")])]);
    let collected = |without: &HashMap<_, _>| {
        collect_with(
            &pipeline,
            &[frame("plot")],
            without,
            &HashMap::new(),
            |_, _, _, _| (),
        )
    };
    let (rows, _) = collected(&without)?;
    let names: Vec<String> = rows
        .iter()
        .flat_map(|rows| {
            rows.get_column_names()
                .into_iter()
                .map(ToString::to_string)
        })
        .collect();
    assert_eq!(names, ["x", "y"]);
    let fault = collected(&HashMap::new())
        .err()
        .ok_or("every picture was drawn")?;
    assert!(
        fault
            .why
            .contains("row 1"),
        "{}",
        fault.why
    );
    Ok(())
}

#[test]
fn a_frame_below_the_plot_asked_beside_it_draws_its_pictures_and_fails_the_collect() -> Result {
    let (table, args) = uneven();
    let nodes = json!([
        { "id": "rows", "block": "table", "inputs": [], "args": { "rows": table } },
        { "id": "plot", "block": "plot", "inputs": ["rows/frame"], "args": args },
        { "id": "below", "block": "slice", "inputs": ["plot/frame"], "args": { "offset": 0 } },
    ]);
    let document = serde_json::from_value(json!({ "polars": polars::VERSION, "nodes": nodes }))?;
    let pipeline = polaroid_core::check(
        &document,
        &super::registry(),
        &polaroid_core::Kernels::default(),
        Some(std::path::Path::new("")),
    );
    let without = HashMap::from([(frame("plot"), vec![PlSmallStr::from("plot")])]);
    let both = [frame("plot"), frame("below")];
    let fault = collect_with(&pipeline, &both, &without, &HashMap::new(), |_, _, _, _| ())
        .err()
        .ok_or("the pictures were not drawn")?;
    assert!(
        fault
            .why
            .contains("row 1"),
        "{}",
        fault.why
    );
    Ok(())
}
