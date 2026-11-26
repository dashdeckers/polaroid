//! The picture of one row, as the editor draws the figure shown: the bytes a Run writes for it.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use polaroid_plot::{Plot, picture};
use polaroid_run::collect_with;
use polars::prelude::{DataFrame, PlSmallStr, Schema};
use serde_json::{Value, json};

use super::{Result, checked, column, frame, rows};

/// Returns the input columns, the rows as `collect_with` gives them less `plot`, and the pictures.
fn drawn(
    table: Value,
    args: &Value,
) -> Result<(Schema, DataFrame, Vec<Vec<u8>>)> {
    let pipeline = checked(table.clone(), args.clone())?;
    let input = (*pipeline.columns(&frame("rows"))?).clone();
    let without = HashMap::from([(frame("plot"), vec![PlSmallStr::from("plot")])]);
    let (gathered, _) = collect_with(
        &pipeline,
        &[frame("plot")],
        &without,
        &HashMap::new(),
        |_, _, _, _| (),
    )?;
    let gathered = gathered
        .into_iter()
        .next()
        .ok_or("no rows")?;
    let pictures = rows(table, args.clone(), true)?
        .column("plot")?
        .binary()?
        .iter()
        .map(|bytes| {
            bytes
                .map(<[u8]>::to_vec)
                .ok_or("a row without a picture")
        })
        .collect::<std::result::Result<_, _>>()?;
    Ok((input, gathered, pictures))
}

/// Returns the picture of `row`, its refusal as an error.
fn one(
    plot: &Plot,
    input: &Schema,
    rows: &DataFrame,
    row: usize,
) -> Result<Vec<u8>> {
    picture(plot, input, rows, row).map_err(|refusal| refusal.why.into())
}

/// Returns three figures of dots by `kind`, the last drawing only `b`, in `format`.
fn kinds(format: &str) -> (Value, Value) {
    let table = json!([
        { "figure": "one", "kind": "a", "x": 0.0, "y": 1.0 },
        { "figure": "one", "kind": "b", "x": 1.0, "y": 2.0 },
        { "figure": "two", "kind": "c", "x": 0.0, "y": 2.0 },
        { "figure": "three", "kind": "b", "x": 0.0, "y": 3.0 },
    ]);
    let args = json!({
        "figures": { "by": [column("figure")] },
        "layers": [{ "mark": "dots", "x": column("x"), "y": column("y"), "hue": column("kind") }],
        "legend": "right", "width": 300, "height": 200, "format": format,
    });
    (table, args)
}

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
fn the_picture_of_a_row_is_the_bytes_a_run_writes_for_it() -> Result {
    for format in ["svg", "png"] {
        let (table, args) = kinds(format);
        let (input, gathered, pictures) = drawn(table, &args)?;
        let plot: Plot = serde_json::from_value(args)?;
        assert_eq!(pictures.len(), 3);
        for (row, written) in pictures
            .iter()
            .enumerate()
        {
            assert!(
                one(&plot, &input, &gathered, row)? == *written,
                "{format}, row {row}"
            );
        }
    }
    Ok(())
}

#[test]
fn the_picture_of_one_row_keeps_the_colours_and_panels_of_the_whole_frame() -> Result {
    let (table, args) = kinds("svg");
    let (input, gathered, _) = drawn(table, &args)?;
    let plot: Plot = serde_json::from_value(args)?;
    let three = String::from_utf8(one(&plot, &input, &gathered, 2)?)?;
    assert!(three.contains("#ff7f0e") && !three.contains("#1f77b4"));
    let alone = String::from_utf8(one(&plot, &input, &gathered.slice(2, 1), 0)?)?;
    assert!(alone.contains("#1f77b4"));
    Ok(())
}

#[test]
fn a_row_that_cannot_be_drawn_is_refused_at_its_channel_and_the_others_draw() -> Result {
    let (table, args) = uneven();
    let (input, gathered) = (
        (*checked(table.clone(), args.clone())?.columns(&frame("rows"))?).clone(),
        rows(table, args.clone(), false)?,
    );
    let plot: Plot = serde_json::from_value(args)?;
    assert!(one(&plot, &input, &gathered, 0)?.starts_with(b"\x89PNG"));
    let refused = picture(&plot, &input, &gathered, 1)
        .err()
        .ok_or("row 1 was drawn")?;
    assert_eq!(
        refused
            .at
            .map(|at| at
                .as_str()
                .to_owned()),
        Some("/layers/0/y".to_owned())
    );
    assert!(picture(&plot, &input, &gathered, 2).is_err());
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
        std::path::Path::new(""),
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

/// Returns the shortest of five times `work` takes.
fn fastest(mut work: impl FnMut() -> Result) -> Result<Duration> {
    let mut times = Vec::new();
    for _ in 0..5 {
        let started = Instant::now();
        work()?;
        times.push(started.elapsed());
    }
    Ok(times
        .into_iter()
        .min()
        .unwrap_or_default())
}

#[test]
fn the_picture_of_one_of_200_figures_takes_under_twice_the_time_of_its_row_alone() -> Result {
    let table: Vec<Value> = (0..100_000)
        .map(|i| {
            let x = f64::from(i % 500);
            let sensor = format!("s{}", i % 5);
            json!({ "case": i / 500, "sensor": sensor, "x": x, "y": (x / 50.0).sin() })
        })
        .collect();
    let args = json!({
        "figures": { "by": [column("case")] },
        "layers": [{ "mark": "line", "x": column("x"), "y": column("y"), "hue": column("sensor") }],
        "width": 600, "height": 400, "format": "png",
    });
    let input =
        (*checked(Value::Array(table.clone()), args.clone())?.columns(&frame("rows"))?).clone();
    let gathered = rows(Value::Array(table), args.clone(), false)?;
    let plot: Plot = serde_json::from_value(args)?;
    let single = gathered.slice(100, 1);
    let whole = fastest(|| one(&plot, &input, &gathered, 100).map(drop))?;
    let alone = fastest(|| one(&plot, &input, &single, 0).map(drop))?;
    eprintln!(
        "the picture of one of {} figures: {whole:?}, of the same figure gathered alone {alone:?}",
        gathered.height()
    );
    assert!(whole < alone * 2, "{whole:?} against {alone:?}");
    Ok(())
}
