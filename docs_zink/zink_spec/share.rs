//! Facets that keep their own axes: `sharex` and `sharey` false fit each panel to its own rows.

use serde_json::{Value, json};

use super::examples::{sparkline, speeds};
use super::pictures::picture;
use super::spans::{at, words};
use super::{Result, column, with};

/// Returns a row for each point of each row and panel of `panels`, from 0 to its size.
pub(crate) fn points(panels: &[(&str, &str, f64)]) -> Value {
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
pub(crate) fn read(
    rows: Value,
    args: Value,
) -> Result<String> {
    let joined = words(&picture((rows, args))?).join(" ");
    Ok(joined
        .trim_end()
        .to_owned())
}

/// Returns the width and height of the first plot area of `svg`, as its clip writes them.
fn area(svg: &str) -> Option<(&str, &str)> {
    let clip = svg
        .split("<clipPath")
        .nth(1)?;
    let (_, corner) = clip.split_once("L0,")?;
    let (width, _) = clip
        .split_once(",0L")?
        .1
        .split_once(',')?;
    let (height, _) = corner.split_once('Z')?;
    Some((width, height))
}

/// Returns the args of dots of x over y, a panel for each `panel`, with `more` put in them.
pub(crate) fn dots(more: Value) -> Value {
    let args = json!({
        "figures": { "by": [] },
        "facet": column("panel"),
        "layers": [{ "mark": "dots", "x": column("x"), "y": column("y") }],
        "width": 600, "height": 300,
    });
    with(args, more)
}

#[test]
fn sharing_left_out_true_or_false_where_nothing_is_shared_draws_the_same_bytes() -> Result {
    let (rows, args) = speeds();
    let shared = with(args.clone(), json!({ "sharex": true, "sharey": true }));
    assert!(picture((rows.clone(), args))? == picture((rows, shared))?);
    let mut alone = dots(json!({}));
    if let Some(args) = alone.as_object_mut() {
        args.remove("facet");
    }
    let own = with(alone.clone(), json!({ "sharey": false }));
    assert!(picture((apart(), alone))? == picture((apart(), own))?);
    let (rows, args) = sparkline();
    let own = with(args.clone(), json!({ "sharex": false, "sharey": false }));
    assert!(picture((rows.clone(), args))? == picture((rows, own))?);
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
        let expected = format!("{x} x {y} y panel = a {wide}{own_y} panel = b");
        assert_eq!(read(apart(), dots(more))?, expected);
    }
    Ok(())
}

#[test]
fn an_axis_not_shared_is_fitted_for_each_panel_alone_also_for_bars_at_numbers() -> Result {
    let bars = json!({ "mark": "bar", "x": column("x"), "y": column("y") });
    let said = read(apart(), dots(json!({ "sharex": false, "layers": [bars] })))?;
    let (ticks, _) = said
        .split_once(" x ")
        .ok_or("no x title")?;
    let most = ticks
        .split(' ')
        .filter_map(|tick| {
            tick.replace('−', "-")
                .parse()
                .ok()
        })
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        most < 2.0,
        "the first panel's x reaches only its own 0 to 1: {said}"
    );
    Ok(())
}

#[test]
fn a_rect_over_the_whole_height_spans_each_panel_and_leaves_its_own_y_to_its_rows() -> Result {
    let layers = json!([
        { "mark": "rect", "x": at(0.25, "from"), "x2": at(0.75, "to") },
        { "mark": "dots", "x": column("x"), "y": column("y") },
    ]);
    let args = dots(json!({ "sharex": false, "sharey": false, "layers": layers }));
    let svg = picture((apart(), args))?;
    let own_y = "0.0 0.5 1.0 x 0.0 0.2 0.4 0.6 0.8 1.0 y panel = a";
    assert!(
        words(&svg)
            .join(" ")
            .starts_with(own_y)
    );
    let (_, height) = area(&svg).ok_or("no plot area")?;
    let span = format!(",{height}Z' fill='#1f77b4'");
    assert_eq!(
        svg.matches(&span)
            .count(),
        2
    );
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
    let cells =
        json!({ "mark": "cells", "x": column("x"), "y": column("y"), "hue": column("heat") });
    let args = dots(json!({ "sharex": false, "sharey": false, "layers": [cells] }));
    let found = read(json!(rows), args)?;
    assert!(found.contains("y panel = a 0 200 −50 0 50 100 150 panel = b"));
    assert_eq!(
        found
            .matches("heat")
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
    let empty = "0.0 0.5 1.0 0.0 0.2 0.4 0.6 0.8 1.0 row = two";
    assert!(read(rows, dots(more))?.ends_with(empty));
    Ok(())
}

#[test]
fn rules_over_the_whole_height_or_width_cross_each_panel_on_its_own_scale() -> Result {
    let layers = json!([
        { "mark": "rule_x", "x": at(0.5, "middle"), "colour": "#ff0000" },
        { "mark": "rule_y", "y": at(0.5, "level"), "colour": "#00ff00" },
        { "mark": "dots", "x": column("x"), "y": column("y") },
    ]);
    let args = dots(json!({ "sharex": false, "sharey": false, "layers": layers }));
    let svg = picture((apart(), args))?;
    let (width, height) = area(&svg).ok_or("no plot area")?;
    let paths = |colour: &str| -> Vec<&str> {
        svg.split("<path d='")
            .filter_map(|path| path.split_once("' fill='none' stroke='"))
            .filter(|(_, rest)| rest.starts_with(colour))
            .map(|(path, _)| path)
            .collect()
    };
    let (across, along) = (paths("#ff0000"), paths("#00ff00"));
    assert_eq!((across.len(), along.len()), (2, 2));
    assert!(
        across
            .iter()
            .all(|path| path.ends_with(&format!(",{height}")))
    );
    assert!(
        along
            .iter()
            .all(|path| path.starts_with("M0,") && path.contains(&format!("L{width},")))
    );
    assert!(across.first() != across.last() && along.first() != along.last());
    Ok(())
}

#[test]
fn limits_hold_in_every_panel_of_own_axes() -> Result {
    let more = json!({ "sharey": false, "y_axis": { "limits": [0, 50] } });
    let found = read(apart(), dots(more))?;
    let y = "0 10 20 30 40 50";
    assert_eq!(
        found,
        format!("0 50 100 x {y} y panel = a 0 50 100 {y} panel = b")
    );
    Ok(())
}
