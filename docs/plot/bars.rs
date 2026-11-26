//! Bars: from 0 to `y` at each name or number on x, coloured and dodged by a `hue`.

use polaroid_core::{Pointer, Stage};
use serde_json::{Value, json};

use super::pictures::{picture, same, size, svg_of};
use super::spans::words;
use super::{Result, column, faults, figures};

/// Returns the faults found on each component in three weeks, a bar each, dodged by week.
pub(crate) fn faults_by_week() -> (Value, Value) {
    let mut rows = Vec::new();
    for (group, component, base) in [
        ("wheel", "tread", 4.0),
        ("wheel", "flange", 2.0),
        ("axle", "bearing", 5.0),
        ("axle", "gear", 1.0),
    ] {
        for (week, grown) in [
            ("week 1", 0.0),
            ("week 2", 1.0),
            ("week 3", 3.0),
        ] {
            let count = base + grown;
            rows.push(
                json!({ "group": group, "component": component, "week": week, "faults": count }),
            );
        }
    }
    let args = json!({
        "figures": { "by": [] },
        "layers": [
            { "mark": "bar", "x": column("component"), "y": column("faults"), "hue": column("week"),
              "dodge": true, "x_group": column("group"), "tip": [column("faults")] },
        ],
        "x_axis": { "label": "component" },
        "y_axis": { "label": "faults" },
        "palette": "deep",
        "width": 600, "height": 360,
    });
    (json!(rows), args)
}

/// Returns the SVG of the first figure of `layer` over `rows`, all rows one figure.
fn drawn(
    rows: Value,
    layer: Value,
) -> Result<String> {
    let args = json!({ "figures": { "by": [] }, "layers": [layer], "width": 400, "height": 300 });
    let figure = figures(rows, args.clone())?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    assert_eq!(figure.check(size(&args)?), []);
    svg_of(&figure, size(&args)?)
}

#[test]
fn the_faults_by_week_are_drawn_as_their_picture() -> Result {
    same("faults", &picture(faults_by_week())?)
}

#[test]
fn a_bar_rises_from_0_to_y_at_each_name_or_number_and_its_axis_holds_0() -> Result {
    let rows = json!([
        { "name": "a", "at": 2.0, "y": 3.0 },
        { "name": "b", "at": 4.0, "y": 5.0 },
    ]);
    for x in ["name", "at"] {
        let bars = json!({ "mark": "bar", "x": column(x), "y": column("y") });
        let svg = drawn(rows.clone(), bars)?;
        assert!(words(&svg).contains(&"0"), "{x}: the axis holds 0");
    }
    Ok(())
}

#[test]
fn bars_of_the_values_of_a_hue_stand_beside_each_other_and_dodge_false_is_refused() -> Result {
    let (rows, _) = faults_by_week();
    let bars = |dodge: Value| {
        let mut bars = json!({ "mark": "bar", "x": column("component"), "y": column("faults"),
                               "hue": column("week") });
        if let (Some(bars), false) = (bars.as_object_mut(), dodge.is_null()) {
            bars.insert("dodge".to_owned(), dodge);
        }
        bars
    };
    let beside = drawn(rows.clone(), bars(json!(true)))?;
    assert_eq!(drawn(rows.clone(), bars(Value::Null))?, beside);
    let found = faults(
        rows,
        json!({ "figures": "row", "layers": [bars(json!(false))] }),
    )?;
    let why = "bars of a `hue` stand beside each other: stacking them is not built yet";
    assert_eq!(
        found,
        [(
            Stage::Args,
            Some(Pointer::from("/layers/0/dodge")),
            why.to_owned()
        )]
    );
    Ok(())
}

/// Returns the width of each path of `svg` filled in the first two colours: the bars, no legend.
fn widths(svg: &str) -> Vec<f64> {
    svg.split("<path d='M")
        .skip(1)
        .filter(|path| {
            [
                "fill='#1f77b4'",
                "fill='#ff7f0e'",
            ]
            .iter()
            .any(|fill| path.contains(fill))
        })
        .filter_map(|path| {
            let points: Vec<f64> = path
                .split('\'')
                .next()?
                .split(['L', 'Z'])
                .filter_map(|point| {
                    point
                        .split(',')
                        .next()?
                        .parse()
                        .ok()
                })
                .collect();
            Some(points.get(1)? - points.first()?)
        })
        .collect()
}

#[test]
fn bars_at_numbers_take_one_width_in_the_figure_whatever_their_hue() -> Result {
    let rows = json!([
        { "kind": "a", "at": 1.0, "y": 1.0 },
        { "kind": "a", "at": 2.0, "y": 2.0 },
        { "kind": "a", "at": 3.0, "y": 3.0 },
        { "kind": "b", "at": 10.0, "y": 4.0 },
    ]);
    let bars = json!({ "mark": "bar", "x": column("at"), "y": column("y"), "hue": column("kind") });
    let args = json!({ "figures": { "by": [] }, "layers": [bars], "legend": "none",
                       "width": 400, "height": 300 });
    let figure = figures(rows, args.clone())?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    let widths = widths(&svg_of(&figure, size(&args)?)?);
    assert_eq!(widths.len(), 4, "{widths:?}");
    assert!(
        widths
            .iter()
            .all(|width| (width - widths[0]).abs() < 0.02 && *width < 20.0),
        "{widths:?}"
    );
    Ok(())
}

#[test]
fn a_bar_on_a_log_axis_is_refused_at_its_scale() -> Result {
    let rows = json!([{ "at": 1.0, "y": 3.0 }]);
    let bars = json!({ "mark": "bar", "x": column("at"), "y": column("y") });
    let args = json!({ "figures": "row", "layers": [bars], "y_axis": { "scale": "log" } });
    let why = "a bar stands on 0, which a log axis does not hold".to_owned();
    assert_eq!(
        faults(rows, args)?,
        [(Stage::Args, Some(Pointer::from("/y_axis/scale")), why)]
    );
    Ok(())
}

#[test]
fn a_bar_refuses_a_hue_of_numbers() -> Result {
    let rows = json!([{ "name": "a", "y": 3.0 }]);
    let bars = json!({ "mark": "bar", "x": column("name"), "y": column("y"), "hue": column("y") });
    let found = faults(rows, json!({ "figures": "row", "layers": [bars] }))?;
    let [(Stage::Plan, Some(at), why)] = found.as_slice() else {
        return Err(format!("not one fault of the plan: {found:?}").into());
    };
    assert_eq!(
        (at.as_str(), why.as_str()),
        (
            "/layers/0/hue",
            "a hue of numbers is for dots, lines, segments and cells"
        )
    );
    Ok(())
}
