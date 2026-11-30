//! Dots: a size, a marker for each value of `shape` or one `marker`, hollow ones, a hue of numbers.

use polaroid_core::Stage;
use serde_json::{Value, json};
use zink_figure::Figure;
use zink_list::kurbo::Size;

use super::panels::hits;
use super::pictures::{picture, same, svg_of};
use super::{Result, column, faults, figures, with};

/// Returns spectra at five speeds, a line each coloured by speed, their peaks hollow by sensor.
pub(crate) fn runs() -> (Value, Value) {
    let orders: Vec<f64> = (0..121)
        .map(|i| 1.0 + f64::from(i) * 0.05)
        .collect();
    let bump = |order: f64, at: f64| (-((order - at) / 0.25).powi(2)).exp();
    let rows: Vec<Value> = [40.0, 60.0, 80.0, 100.0, 120.0]
        .iter()
        .map(|speed: &f64| {
            let (hub, bearing) = (speed / 400.0, speed / 900.0);
            let amplitude: Vec<f64> = orders
                .iter()
                .map(|order| 0.2 + hub * bump(*order, 3.0) + bearing * bump(*order, 5.0))
                .collect();
            json!({ "speed": speed, "order": orders, "amplitude": amplitude,
                    "peak_order": [3.0, 5.0], "peak": [0.2 + hub, 0.2 + bearing],
                    "sensor": ["hub", "bearing"] })
        })
        .collect();
    let args = json!({
        "figures": { "by": [] },
        "layers": [
            { "mark": "line", "x": column("order"), "y": column("amplitude"),
              "hue": column("speed") },
            { "mark": "dots", "x": column("peak_order"), "y": column("peak"),
              "hue": column("speed"), "shape": column("sensor"), "fillstyle": "none",
              "size": 11 },
        ],
        "x_axis": { "label": "order" },
        "y_axis": { "label": "amplitude" },
        "colour_axis": { "label": "speed (km/h)" },
        "width": 640, "height": 400,
    });
    (json!(rows), args)
}

/// Returns the figure `i` of a layer over `rows`, a figure for each `case`, drawn at 300 by 200.
fn figure(
    rows: &Value,
    layer: Value,
    i: usize,
) -> Result<Figure<'static>> {
    let args = json!({ "figures": { "by": [column("case")] }, "layers": [layer],
                       "width": 300, "height": 200 });
    Ok(figures(rows.clone(), args)?
        .into_iter()
        .nth(i)
        .ok_or("no such figure")?)
}

/// Returns the SVG of the figure `i` of a layer over `rows`, a figure for each `case`.
fn drawn(
    rows: &Value,
    layer: Value,
    i: usize,
) -> Result<String> {
    svg_of(&figure(rows, layer, i)?, Size::new(300.0, 200.0))
}

#[test]
fn the_runs_are_drawn_as_their_picture() -> Result {
    same("runs", &picture(runs())?)
}

#[test]
fn a_shape_gives_each_value_a_marker_it_keeps_in_every_figure() -> Result {
    let rows = json!([
        { "case": "a", "x": 0.0, "y": 0.0, "kind": "bolt" },
        { "case": "b", "x": 1.0, "y": 1.0, "kind": "nut" },
    ]);
    let dots = |more: Value| {
        with(
            json!({ "mark": "dots", "x": column("x"), "y": column("y") }),
            more,
        )
    };
    let shaped = drawn(&rows, dots(json!({ "shape": column("kind") })), 1)?;
    assert_eq!(shaped, drawn(&rows, dots(json!({ "marker": "cross" })), 1)?);
    assert_ne!(shaped, drawn(&rows, dots(json!({})), 1)?);
    let hollow = drawn(&rows, dots(json!({ "fillstyle": "none", "size": 20 })), 0)?;
    let filled = drawn(&rows, dots(json!({ "size": 20 })), 0)?;
    let rings = |svg: &str| {
        svg.matches("ZM")
            .count()
    };
    assert!(rings(&hollow) > rings(&filled));
    Ok(())
}

#[test]
fn a_hue_of_numbers_colours_dots_and_lines_along_the_ramp_of_the_whole_frame() -> Result {
    let rows = json!([
        { "case": "a", "x": [0.0, 1.0], "y": [0.0, 1.0], "n": 0.0 },
        { "case": "b", "x": [0.0, 1.0], "y": [1.0, 0.0], "n": 1.0 },
    ]);
    let (least, most) = ("#440154", "#fde725");
    for mark in ["dots", "line"] {
        let layer = json!({ "mark": mark, "x": column("x"), "y": column("y"), "hue": column("n") });
        let [a, b] = [0, 1].map(|i| drawn(&rows, layer.clone(), i));
        let (a, b) = (a?, b?);
        let count = |svg: &str, colour: &str| {
            svg.matches(colour)
                .count()
        };
        assert!(count(&a, least) > count(&b, least), "{mark}");
        assert!(count(&b, most) > count(&a, most), "{mark}");
        assert!(a.contains(">n</text>"), "{mark}: the colour bar's title");
    }
    Ok(())
}

#[test]
fn each_refusal_of_a_dot_is_at_its_field() -> Result {
    let rows = json!([{ "x": 0.0, "y": 1.0, "kind": "a" }]);
    let dots = json!({ "mark": "dots", "x": column("x"), "y": column("y") });
    let dotted = |more: Value| json!({ "figures": "row", "layers": [with(dots.clone(), more)] });
    let rect = json!({ "mark": "rect", "x": column("x"), "x2": column("x"), "hue": column("y") });
    let cases = [
        (
            dotted(json!({ "size": 0 })),
            Stage::Args,
            "/layers/0/size",
            "a size is more than 0 pixels, not 0",
        ),
        (
            dotted(json!({ "shape": column("kind"), "marker": "star" })),
            Stage::Args,
            "/layers/0/marker",
            "a layer with a `shape` takes its markers from it",
        ),
        (
            json!({ "figures": "row", "layers": [rect] }),
            Stage::Plan,
            "/layers/0/hue",
            "a hue of numbers is for dots, lines, segments and cells",
        ),
    ];
    for (args, stage, at, why) in cases {
        let found = faults(rows.clone(), args)?;
        let [(found_stage, Some(found_at), found_why)] = found.as_slice() else {
            return Err(format!("{at}: not one fault at a field: {found:?}").into());
        };
        assert_eq!(
            (*found_stage, found_at.as_str(), found_why.as_str()),
            (stage, at, why)
        );
    }
    Ok(())
}

#[test]
fn a_hue_beside_the_markers_of_another_column_shows_plain_dots_in_its_legend() -> Result {
    let rows = json!([
        { "case": "c", "x": 0.0, "y": 0.0, "h": "p", "s": "u" },
        { "case": "c", "x": 1.0, "y": 1.0, "h": "q", "s": "v" },
    ]);
    let dots = |more: Value| {
        let dots =
            json!({ "mark": "dots", "x": column("x"), "y": column("y"), "hue": column("h") });
        with(dots, more)
    };
    let marked = drawn(&rows, dots(json!({ "shape": column("s") })), 0)?;
    let plain = drawn(&rows, dots(json!({})), 0)?;
    let q = "fill='#ff7f0e'";
    let paths = |svg: &str| -> Vec<String> {
        svg.split("<path ")
            .filter(|path| path.contains(q))
            .map(str::to_owned)
            .collect()
    };
    let common: Vec<String> = paths(&marked)
        .into_iter()
        .filter(|path| paths(&plain).contains(path))
        .collect();
    assert_eq!(common.len(), 1, "the legend's dot of q, and not its cross");
    Ok(())
}

#[test]
fn a_dot_of_a_null_number_is_not_drawn_and_a_line_of_one_is_drawn_in_the_themes_grey() -> Result {
    let rows = json!([
        { "case": "a", "x": [0.0, 1.0], "y": [0.0, 1.0], "n": 0.0 },
        { "case": "a", "x": [0.0, 1.0], "y": [1.0, 0.0], "n": null },
        { "case": "a", "x": [0.0, 1.0], "y": [0.5, 0.5], "n": 1.0 },
    ]);
    let layer = |mark: &str| json!({ "mark": mark, "x": column("x"), "y": column("y"), "hue": column("n") });
    let (dots, _) = hits(&figure(&rows, layer("dots"), 0)?, Size::new(300.0, 200.0));
    assert_eq!(
        dots.len(),
        4,
        "the two dots of the null number are not drawn"
    );
    let line = figure(&rows, layer("line"), 0)?;
    let grey = format!(
        "stroke='{}'",
        line.get_theme()
            .get_gray()
            .format_hex()
    );
    let svg = svg_of(&line, Size::new(300.0, 200.0))?;
    let greys = svg
        .matches(&grey)
        .count();
    assert_eq!(greys, 1, "the line of the null number");
    Ok(())
}

#[test]
fn where_hue_and_shape_are_one_column_the_legend_shows_each_values_marker() -> Result {
    let rows = json!([
        { "case": "c", "x": 0.0, "y": 0.0, "h": "p" },
        { "case": "c", "x": 1.0, "y": 1.0, "h": "q" },
    ]);
    let dots = |more: Value| {
        let dots =
            json!({ "mark": "dots", "x": column("x"), "y": column("y"), "hue": column("h") });
        with(dots, more)
    };
    let marked = drawn(&rows, dots(json!({ "shape": column("h") })), 0)?;
    let plain = drawn(&rows, dots(json!({})), 0)?;
    let q = "fill='#ff7f0e'";
    let paths = |svg: &str| -> Vec<String> {
        svg.split("<path ")
            .filter(|path| path.contains(q))
            .map(str::to_owned)
            .collect()
    };
    let common = paths(&marked)
        .into_iter()
        .filter(|path| paths(&plain).contains(path))
        .count();
    assert_eq!(paths(&marked).len(), paths(&plain).len());
    assert_eq!(common, 0, "the dot of q and its legend's are its cross");
    Ok(())
}
