//! Cells of names: each name of `x` or `y` at its rank, the names written as the ticks.

use serde_json::{Value, json};

use super::pictures::{picture, same, size, svg_of};
use super::spans::words;
use super::{Result, column, figures};

/// Returns the wear of each component in each case as cells, both axes of names.
pub(crate) fn wear() -> (Value, Value) {
    let mut rows = Vec::new();
    for (i, case) in [
        "braking", "cruising", "starting", "stopping",
    ]
    .iter()
    .enumerate()
    {
        for (j, component) in [
            "tread", "flange", "bearing", "gear", "brake",
        ]
        .iter()
        .enumerate()
        {
            let level = (i as f64 * 1.3 + j as f64 * 0.7)
                .sin()
                .abs()
                * 10.0;
            rows.push(json!({ "case": case, "component": component, "level": level }));
        }
    }
    let args = json!({
        "figures": { "by": [] },
        "layers": [
            { "mark": "cells", "x": column("component"), "y": column("case"),
              "hue": column("level"), "tip": [column("level")] },
        ],
        "colour_axis": { "label": "wear level", "format": ".0f" },
        "ramp": "magma",
        "width": 560, "height": 340,
    });
    (json!(rows), args)
}

#[test]
fn the_wear_by_component_and_case_is_drawn_as_its_picture() -> Result {
    same("wear", &picture(wear())?)
}

#[test]
fn cells_of_names_stand_at_their_ranks_with_the_names_as_ticks() -> Result {
    let rows = json!([
        { "x": "b", "y": "low", "n": 1.0 },
        { "x": "a", "y": "low", "n": 2.0 },
        { "x": "b", "y": "high", "n": 3.0 },
    ]);
    let cells = json!({ "mark": "cells", "x": column("x"), "y": column("y"), "hue": column("n") });
    let args = json!({ "figures": { "by": [] }, "layers": [cells], "width": 400, "height": 300 });
    let figure = figures(rows, args.clone())?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    assert_eq!(figure.check(size(&args)?), []);
    let svg = svg_of(&figure, size(&args)?)?;
    let ticks: Vec<&str> = words(&svg)
        .into_iter()
        .filter(|word| ["a", "b", "low", "high"].contains(word))
        .collect();
    assert_eq!(ticks, ["b", "a", "low", "high"]);
    Ok(())
}

#[test]
fn cells_and_other_marks_of_names_on_one_x_are_refused() -> Result {
    let rows = json!([{ "x": "a", "y": 0.0, "n": 1.0 }]);
    let layers = json!([
        { "mark": "cells", "x": column("x"), "y": column("y"), "hue": column("n") },
        { "mark": "dots", "x": column("x"), "y": column("y") },
    ]);
    let args = json!({ "figures": { "by": [] }, "layers": layers });
    let why = figures(rows, args)
        .err()
        .map(|why| why.to_string());
    let wanted = "cells stand names at their ranks, other marks at even places: give the cells an x \
                  of their own";
    assert_eq!(why.as_deref(), Some(wanted));
    Ok(())
}
