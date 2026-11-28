//! Every choice of the spec draws: each kind of axis, fit, legend, palette, theme and look.

use serde_json::{Value, json};

use super::pictures::{size, svg_of};
use super::{Result, column, figures};

/// Returns a row for each of three kinds at each of five points, every number above 0.
fn kinds() -> Value {
    let rows: Vec<Value> = ["bolt", "nut", "washer"]
        .iter()
        .cycle()
        .zip(0..15)
        .map(|(kind, i)| {
            let n = f64::from(i);
            let y = (n * 0.7).sin() + 2.0;
            json!({ "kind": kind, "x": n + 1.0, "x2": n + 1.4, "y": y, "y2": y + 0.2 })
        })
        .collect();
    json!(rows)
}

/// Returns the args of a line, dots, a rect and two rules over `kinds`, with `more` put in.
fn every_mark(more: Value) -> Value {
    let mut args = json!({
        "figures": { "by": [] },
        "layers": [
            { "mark": "rect", "x": column("x"), "x2": column("x2"), "y": column("y"), "y2": column("y2"),
              "hue": column("kind") },
            { "mark": "line", "x": column("x"), "y": column("y"), "series": column("kind"),
              "colour": "#9a9a9a", "linewidth": 3.0 },
            { "mark": "line", "x": column("x"), "y": column("y"), "opacity": 0.5 },
            { "mark": "dots", "x": column("x"), "y": column("y"), "hue": column("kind") },
            { "mark": "dots", "x": column("x"), "y": column("y"), "colour": "teal" },
            { "mark": "rule_x", "x": column("x"), "linewidth": 0.5 },
            { "mark": "rule_y", "y": column("y"), "colour": "#d62728", "dash": [2, 2] },
        ],
        "width": 640, "height": 400,
    });
    if let (Some(args), Some(more)) = (args.as_object_mut(), more.as_object()) {
        args.extend(more.clone());
    }
    args
}

#[test]
fn every_value_of_every_choice_draws_a_figure_that_fits() -> Result {
    let choices = [
        (
            "x_axis",
            vec![
                json!({ "scale": "linear" }),
                json!({ "scale": "log" }),
                json!({ "scale": "symlog" }),
                json!({ "scale": "sqrt" }),
            ],
        ),
        (
            "y_axis",
            vec![
                json!({ "fit": "all" }),
                json!({ "fit": "visible" }),
                json!({ "fit": "robust" }),
            ],
        ),
        (
            "legend",
            [
                "auto",
                "right",
                "below",
                "top_left",
                "top_right",
                "bottom_left",
                "bottom_right",
                "none",
            ]
            .map(Value::from)
            .to_vec(),
        ),
        (
            "palette",
            [
                "tab10",
                "colorblind",
                "deep",
                "muted",
                "pastel",
                "bright",
                "dark",
            ]
            .map(Value::from)
            .to_vec(),
        ),
        (
            "theme",
            [
                "ticks",
                "white",
                "white_grid",
                "dark",
                "dark_grid",
            ]
            .map(Value::from)
            .to_vec(),
        ),
    ];
    for (field, values) in choices {
        for value in values {
            let args = every_mark(json!({ field: value }));
            let drawn = figures(kinds(), args.clone())?;
            let figure = drawn
                .first()
                .ok_or("no figure")?;
            assert_eq!(figure.check(size(&args)?), [], "{field}: {value}");
        }
    }
    Ok(())
}

#[test]
fn a_series_splits_a_line_on_long_rows_without_colouring_it() -> Result {
    let mut args = every_mark(json!({}));
    args["layers"] = json!([{ "mark": "line", "x": column("x"), "y": column("y"), "series": column("kind"),
                               "colour": "#9a9a9a", "tip": [column("kind")] }]);
    let drawn = figures(kinds(), args)?;
    let figure = drawn
        .first()
        .ok_or("no figure")?;
    let said = |mark| figure.tip(0, mark, 0);
    let kind = |kind: &str| vec![("kind".to_owned(), kind.to_owned())];
    assert_eq!(
        [
            said(0),
            said(1),
            said(2),
            said(3)
        ],
        [
            kind("bolt"),
            kind("nut"),
            kind("washer"),
            vec![]
        ]
    );
    Ok(())
}

#[test]
fn a_robust_axis_spans_the_values_from_2_to_98_percent_as_seaborns_robust() -> Result {
    let mut x = vec![-1000.0; 19];
    x.extend([-40.0; 11]);
    x.extend((0..940).map(|i| 10.0 + f64::from(i) / 94.0));
    x.extend([40.0; 11]);
    x.extend([1000.0; 19]);
    let rows = json!([{ "x": x, "y": vec![0.0; 1000] }]);
    let args = json!({
        "figures": "row",
        "layers": [{ "mark": "dots", "x": column("x"), "y": column("y") }],
        "x_axis": { "fit": "robust" },
        "width": 400, "height": 300,
    });
    let drawn = figures(rows, args.clone())?;
    let svg = svg_of(
        drawn
            .first()
            .ok_or("no figure")?,
        size(&args)?,
    )?;
    let ticks: Vec<f64> = svg
        .split("</text>")
        .filter_map(|text| text.rsplit_once('>'))
        .filter_map(|(_, word)| {
            word.replace('\u{2212}', "-")
                .parse()
                .ok()
        })
        .collect();
    let (least, most) = ticks
        .iter()
        .fold((0.0_f64, 0.0_f64), |(least, most), tick| {
            (least.min(*tick), most.max(*tick))
        });
    assert!((-100.0..=-40.0).contains(&least), "{ticks:?}");
    assert!((40.0..100.0).contains(&most), "{ticks:?}");
    Ok(())
}

#[test]
fn a_log_axis_leaves_out_zeros_and_negatives_as_if_they_were_not_there() -> Result {
    let line = |x: Vec<f64>, y: Vec<f64>| -> Result<String> {
        let args = json!({
            "figures": "row",
            "layers": [{ "mark": "line", "x": column("x"), "y": column("y") }],
            "x_axis": { "limits": [-1.0, 3.0] },
            "y_axis": { "scale": "log" },
            "width": 300, "height": 200,
        });
        let drawn = figures(json!([{ "x": x, "y": y }]), args.clone())?;
        let figure = drawn
            .first()
            .ok_or("no figure")?;
        svg_of(figure, size(&args)?)
    };
    let kept = line(vec![1.0, 2.0, 3.0], vec![1.0, 10.0, 100.0])?;
    let dropped = line(
        vec![-1.0, 0.0, 1.0, 2.0, 3.0],
        vec![-5.0, 0.0, 1.0, 10.0, 100.0],
    )?;
    assert_eq!(dropped, kept);
    Ok(())
}

#[test]
fn integers_of_a_column_or_a_literal_draw_in_every_mark_as_the_same_floats_would() -> Result {
    let plots = |n: fn(i64) -> Value| -> Result<Vec<String>> {
        let rows = json!([
            { "from": n(1), "to": n(3), "low": n(0), "high": n(2) },
            { "from": n(4), "to": n(5), "low": n(1), "high": n(3) },
        ]);
        let layers = [
            json!([{ "mark": "line", "x": column("from"), "y": literal(n(2), "two") }]),
            json!([
                { "mark": "dots", "x": literal(n(2), "two"), "y": column("low") },
                { "mark": "rule_x", "x": literal(n(3), "three") },
                { "mark": "rule_y", "y": literal(n(1), "one") },
            ]),
            json!([{
                "mark": "rect",
                "x": literal(n(0), "zero"), "x2": column("to"),
                "y": column("low"), "y2": literal(n(4), "four"),
            }]),
            json!([{ "mark": "cells", "x": column("from"), "y": literal(n(0), "zero"), "hue": column("high") }]),
        ];
        let mut svgs = Vec::new();
        for layers in layers {
            let args =
                json!({ "figures": { "by": [] }, "layers": layers, "width": 300, "height": 200 });
            let drawn = figures(rows.clone(), args.clone())?;
            let figure = drawn
                .first()
                .ok_or("no figure")?;
            assert_eq!(figure.check(size(&args)?), []);
            svgs.push(svg_of(figure, size(&args)?)?);
        }
        Ok(svgs)
    };
    assert_eq!(plots(|n| json!(n))?, plots(|n| json!(n as f64))?);
    Ok(())
}

#[test]
fn an_integer_literal_is_a_title() -> Result {
    let args = json!({
        "figures": "row",
        "layers": [{ "mark": "rule_x", "x": column("x") }],
        "title": literal(json!(7), "seven"),
        "width": 300, "height": 200,
    });
    let drawn = figures(json!([{ "x": 1.0 }]), args.clone())?;
    let figure = drawn
        .first()
        .ok_or("no figure")?;
    assert!(svg_of(figure, size(&args)?)?.contains(">7<"));
    Ok(())
}

/// Returns Polars' literal of `value`, an integer if it is written as one, named `name`.
fn literal(
    value: Value,
    name: &str,
) -> Value {
    let kind = if value.is_i64() { "Int" } else { "Float" };
    let mut written = serde_json::Map::new();
    written.insert(kind.to_owned(), value);
    json!({ "Alias": [{ "Literal": { "Dyn": written } }, name] })
}
