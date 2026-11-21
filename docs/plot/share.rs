//! Facets that keep their own axes: `sharex` and `sharey` false fit each panel to its own rows.

use serde_json::{Value, json};

use super::examples::speeds;
use super::pictures::{size, svg_of};
use super::spans::words;
use super::{Result, column, figures};

/// Returns a row for each point of each row and panel of `panels`, from 0 to its size.
fn points(panels: &[(&str, &str, f64)]) -> Value {
    let mut rows = Vec::new();
    for (row, panel, size) in panels {
        for step in 0..3 {
            let at = f64::from(step) / 2.0 * size;
            rows.push(json!({ "row": row, "panel": panel, "x": at, "y": at }));
        }
    }
    json!(rows)
}

/// Returns the points of the panels `a`, from 0 to 1, and `b`, a hundred times larger.
fn apart() -> Value {
    points(&[
        ("one", "a", 1.0),
        ("one", "b", 100.0),
    ])
}

/// Returns the words of the SVG of `args` over `rows`, joined by spaces.
fn read(
    rows: Value,
    args: Value,
) -> Result<String> {
    Ok(words(&drawn(rows, args)?).join(" "))
}

/// Returns the args of dots of x over y, a panel for each `panel`, with `more` put in them.
fn dots(more: Value) -> Value {
    let mut args = json!({
        "figures": { "by": [] },
        "facet": column("panel"),
        "layers": [{ "mark": "dots", "x": column("x"), "y": column("y") }],
        "width": 600, "height": 300,
    });
    if let (Some(args), Some(more)) = (args.as_object_mut(), more.as_object()) {
        args.extend(more.clone());
    }
    args
}

/// Returns the SVG of the first figure of `args` over `rows`, clean by rustd3's check.
fn drawn(
    rows: Value,
    args: Value,
) -> Result<String> {
    let size = size(&args)?;
    let figure = figures(rows, args)?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    assert_eq!(figure.check(size), []);
    svg_of(&figure, size)
}

/// Returns a Polars literal of `number`, named `name`.
fn at(
    number: f64,
    name: &str,
) -> Value {
    json!({ "Alias": [{ "Literal": { "Dyn": { "Float": number } } }, name] })
}

#[test]
fn sharing_left_out_given_true_or_without_a_facet_draws_the_same_bytes() -> Result {
    let (rows, args) = speeds();
    let mut shared = args.clone();
    shared["sharex"] = json!(true);
    shared["sharey"] = json!(true);
    assert!(drawn(rows.clone(), args)? == drawn(rows, shared)?);
    let mut alone = dots(json!({}));
    if let Some(args) = alone.as_object_mut() {
        args.remove("facet");
    }
    let mut own = alone.clone();
    own["sharey"] = json!(false);
    assert!(drawn(apart(), alone)? == drawn(apart(), own)?);
    Ok(())
}

#[test]
fn an_axis_not_shared_fits_each_panel_to_its_own_rows_under_one_title() -> Result {
    let (wide, tall) = ("0 50 100", "0 20 40 60 80 100");
    let (small_x, small_y) = ("0.0 0.5 1.0", "0.0 0.2 0.4 0.6 0.8 1.0");
    let cases = [
        (json!({}), [wide, tall], ""),
        (
            json!({ "sharey": false }),
            [wide, small_y],
            " 0 20 40 60 80 100",
        ),
        (json!({ "sharex": false }), [small_x, tall], ""),
        (
            json!({ "sharex": false, "sharey": false }),
            [small_x, small_y],
            " 0 20 40 60 80 100",
        ),
    ];
    for (more, [x, y], own_y) in cases {
        let expected = format!("{x} x {y} y panel = a {wide}{own_y} panel = b \n");
        assert_eq!(read(apart(), dots(more))?, expected);
    }
    Ok(())
}

#[test]
fn a_rect_over_the_whole_height_spans_each_panel_and_leaves_its_own_y_to_its_rows() -> Result {
    let mut args = dots(json!({ "sharex": false, "sharey": false }));
    args["layers"] = json!([
        { "mark": "rect", "x": at(0.25, "from"), "x2": at(0.75, "to") },
        { "mark": "dots", "x": column("x"), "y": column("y") },
    ]);
    let svg = drawn(apart(), args)?;
    let own_y = "0.0 0.5 1.0 x 0.0 0.2 0.4 0.6 0.8 1.0 y panel = a";
    assert!(
        words(&svg)
            .join(" ")
            .starts_with(own_y)
    );
    let heights: Vec<&str> = svg
        .split("<clipPath")
        .skip(1)
        .filter_map(|clip| {
            clip.split_once("Z'")
                .and_then(|(path, _)| path.rsplit_once(','))
                .map(|(_, height)| height)
        })
        .collect();
    assert_eq!(heights.len(), 2);
    for height in &heights {
        let span = format!(",{height}Z' fill='#1f77b4'");
        assert_eq!(
            svg.matches(&span)
                .count(),
            heights.len()
        );
    }
    Ok(())
}

#[test]
fn cells_under_own_axes_lie_on_the_positions_of_their_own_panel_under_one_colour_bar() -> Result {
    let mut rows = Vec::new();
    for (panel, size) in [("a", 1.0), ("b", 100.0)] {
        for cell in 0..6 {
            let (x, y) = (f64::from(cell % 3), f64::from(cell / 3));
            rows.push(json!({ "panel": panel, "x": x * size, "y": y * size, "heat": x + y }));
        }
    }
    let mut args = dots(json!({ "sharex": false, "sharey": false }));
    args["layers"] =
        json!([{ "mark": "cells", "x": column("x"), "y": column("y"), "hue": column("heat") }]);
    let found = read(json!(rows), args)?;
    assert!(found.contains("y panel = a 0 200 −50 0 50 100 150 panel = b"));
    assert_eq!(
        found
            .matches(" heat ")
            .count(),
        1
    );
    Ok(())
}

#[test]
fn a_panel_without_rows_under_own_axes_is_drawn_empty_from_0_to_1() -> Result {
    let rows = points(&[
        ("one", "a", 1.0),
        ("one", "b", 100.0),
        ("two", "a", 3.0),
    ]);
    let more =
        json!({ "facet_rows": column("row"), "sharex": false, "sharey": false, "height": 400 });
    let empty = "0.0 0.5 1.0 0.0 0.2 0.4 0.6 0.8 1.0 row = two \n";
    assert!(read(rows, dots(more))?.ends_with(empty));
    Ok(())
}
