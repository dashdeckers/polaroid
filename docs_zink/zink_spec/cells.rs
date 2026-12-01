//! Cells: an even grid of numbers coloured along a ramp, over the numbers of the whole frame.

use serde_json::{Value, json};

use super::examples::heat;
use super::pictures::{size, svg_of};
use super::{Result, column, figures, refused, with};

/// Returns cells of `x` and `y` coloured by `heat`, a figure for each `part`, with a colour bar.
fn cells() -> Value {
    json!({
        "figures": { "by": [column("part")] },
        "layers": [{ "mark": "cells", "x": column("x"), "y": column("y"),
                     "hue": column("heat"), "tip": [column("heat")] }],
        "colour_axis": { "format": "d" },
        "width": 400, "height": 300,
    })
}

/// Returns a row for each cell at `xs` and `ys` of the part `part`, each of heat `heat`.
fn grid(
    part: &str,
    xs: &[f64],
    ys: &[f64],
    heat: f64,
) -> Vec<Value> {
    xs.iter()
        .flat_map(|x| {
            ys.iter()
                .map(move |y| json!({ "part": part, "x": x, "y": y, "heat": heat }))
        })
        .collect()
}

#[test]
fn a_cell_off_the_even_grid_is_refused_at_its_axis_as_it_draws() -> Result {
    let rows = grid("a", &[0.0, 1.0, 3.0], &[0.0, 1.0], 1.0);
    let why = figures(json!(rows), cells())
        .err()
        .map(|refused| refused.to_string());
    let off = "cells lie on an even grid, and 1 is off the steps of 1.5 from 0";
    assert_eq!(why.as_deref(), Some(off));
    Ok(())
}

#[test]
fn two_rows_at_one_cell_are_refused_as_the_row_draws_naming_the_cell() -> Result {
    let mut rows = grid("a", &[0.0, 1.0], &[0.0], 1.0);
    rows.extend(grid("a", &[1.0], &[0.0], 2.0));
    let why = "two cells are at x 1 and y 0: take one of them above the plot";
    assert_eq!(
        refused(json!(rows), cells())?,
        Some(("/layers/0/x".to_owned(), why.to_owned()))
    );
    let named = json!([
        { "part": "a", "x": "left", "y": "low", "heat": 1.0 },
        { "part": "a", "x": "left", "y": "low", "heat": 2.0 },
    ]);
    let why = "two cells are at x left and y low: take one of them above the plot";
    assert_eq!(
        refused(named, cells())?,
        Some(("/layers/0/x".to_owned(), why.to_owned()))
    );
    Ok(())
}

#[test]
fn a_cell_with_no_row_is_left_empty_and_says_nothing() -> Result {
    let mut rows = grid("a", &[0.0, 1.0], &[0.0], 1.0);
    rows.extend(grid("a", &[0.0], &[1.0], 2.0));
    let drawn = figures(json!(rows), cells())?;
    let figure = drawn
        .first()
        .ok_or("no figure")?;
    assert_eq!(figure.tip(0, 0, 2), [("heat".to_owned(), "2".to_owned())]);
    assert_eq!(figure.tip(0, 0, 3), []);
    Ok(())
}

#[test]
fn the_colours_of_every_figure_span_the_numbers_of_the_whole_frame() -> Result {
    let mut rows = grid("cool", &[0.0, 1.0], &[0.0, 1.0], 0.0);
    rows.extend(grid("hot", &[0.0, 1.0], &[0.0, 1.0], 10.0));
    let drawn = figures(json!(rows), cells())?;
    let cool = drawn
        .first()
        .ok_or("no figure")?;
    let svg = svg_of(cool, size(&cells())?)?;
    assert!(svg.contains(">10</text>"), "{svg}");
    Ok(())
}

#[test]
fn rank_and_log_of_polars_give_the_cells_their_rows_and_numbers() -> Result {
    let (rows, args) = heat();
    let drawn = figures(rows, args)?;
    let tips: Vec<Vec<(String, String)>> = drawn
        .iter()
        .map(|figure| figure.tip(0, 0, 17))
        .collect();
    let cruising = vec![("case".to_owned(), "cruising".to_owned())];
    assert_eq!(tips, [cruising.clone(), cruising]);
    Ok(())
}

/// Returns the SVG of the cells of `rows`, one figure, with `more` put in the args.
fn drawn(
    rows: Value,
    more: Value,
) -> Result<String> {
    let args = with(cells(), more);
    let drawn = figures(rows, args.clone())?;
    let figure = drawn
        .first()
        .ok_or("no figure")?;
    assert_eq!(figure.check(size(&args)?), []);
    svg_of(figure, size(&args)?)
}

/// Returns a row of the part `a` at `x` and `y` with `heat`.
fn cell(
    x: Value,
    y: f64,
    heat: Value,
) -> Value {
    json!({ "part": "a", "x": x, "y": y, "heat": heat })
}

#[test]
fn every_ramp_and_kind_of_colour_axis_draws_cells_that_fit() -> Result {
    let rows: Vec<Value> = (0..9)
        .map(|i| cell(json!(i % 3), f64::from(i / 3), json!(f64::from(i + 1))))
        .collect();
    for ramp in [
        "viridis", "magma", "inferno", "plasma",
    ] {
        for scale in [
            "linear", "log", "symlog", "sqrt",
        ] {
            let more = json!({ "ramp": ramp, "colour_axis": { "scale": scale } });
            drawn(json!(rows), more)?;
        }
    }
    Ok(())
}

#[test]
fn a_log_colour_axis_leaves_out_a_cell_at_0_or_below_as_if_it_were_null() -> Result {
    let rows = |first: Value| {
        json!([
            cell(json!(0), 0.0, first),
            cell(json!(1), 0.0, json!(1.0)),
            cell(json!(0), 1.0, json!(10.0)),
            cell(json!(1), 1.0, json!(100.0)),
        ])
    };
    let log = json!({ "colour_axis": { "scale": "log" } });
    let at_0 = drawn(rows(json!(0.0)), log.clone())?;
    assert_eq!(at_0, drawn(rows(json!(-5.0)), log.clone())?);
    assert_eq!(at_0, drawn(rows(Value::Null), log)?);
    Ok(())
}

#[test]
fn a_cell_with_a_null_position_is_left_out() -> Result {
    let mut rows: Vec<Value> = (0..4)
        .map(|i| cell(json!(i % 2), f64::from(i / 2), json!(f64::from(i))))
        .collect();
    let kept = drawn(json!(rows), json!({}))?;
    rows.push(cell(Value::Null, 0.0, json!(2.0)));
    assert_eq!(drawn(json!(rows), json!({}))?, kept);
    Ok(())
}
