//! Cells: an even grid of numbers coloured along a ramp, over the numbers of the whole frame.

use serde_json::{Value, json};

use super::examples::heat;
use super::pictures::{size, svg_of};
use super::{Result, column, figures};

/// Returns cells of `x` and `y` coloured by `heat`, a figure for each `part`, with a colour bar.
fn cells() -> Value {
    json!({
        "figures": { "by": [column("part")] },
        "layers": [{ "mark": "cells", "x": column("x"), "y": column("y"),
                     "colour": column("heat"), "tip": [column("heat")] }],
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
