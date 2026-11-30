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
        let [
            [left, three, right, base],
            [next, five, _, other],
        ] = rects(&svg)[..]
        else {
            return Err(format!("{x}: not two bars").into());
        };
        assert!(
            ((right - left) / (next - left) - 0.8).abs() < 1e-3,
            "{x}: 0.8 of the place"
        );
        assert!((base - other).abs() < 1e-6, "{x}: one base");
        assert!(
            ((base - three) / (base - five) - 0.6).abs() < 1e-3,
            "{x}: the base is 0"
        );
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

/// Returns the left, top, right and bottom of each path of `svg` in the first two colours: the bars.
fn rects(svg: &str) -> Vec<[f64; 4]> {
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
            let points: Vec<(f64, f64)> = path
                .split('\'')
                .next()?
                .split(['L', 'Z'])
                .filter_map(|point| {
                    let (x, y) = point.split_once(',')?;
                    Some((x.parse().ok()?, y.parse().ok()?))
                })
                .collect();
            let ((x0, y0), (x1, y1)) = (*points.first()?, *points.get(2)?);
            Some([
                x0.min(x1),
                y0.min(y1),
                x0.max(x1),
                y0.max(y1),
            ])
        })
        .collect()
}

/// Returns the width of each bar of `svg`, no legend.
fn widths(svg: &str) -> Vec<f64> {
    rects(svg)
        .into_iter()
        .map(|[left, _, right, _]| right - left)
        .collect()
}

#[test]
fn bars_at_numbers_take_one_width_whatever_their_hue() -> Result {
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
    let first = widths
        .first()
        .ok_or("no bar")?;
    assert!(
        widths
            .iter()
            .all(|width| (width - first).abs() < 0.02 && *width < 20.0),
        "{widths:?}"
    );
    Ok(())
}

#[test]
fn bars_at_numbers_take_one_width_on_each_x_scale() -> Result {
    let mut rows = Vec::new();
    for (panel, ats) in [
        ("a", [0.0, 1.0, 2.0].as_slice()),
        ("b", &[0.0, 10.0]),
    ] {
        for at in ats {
            rows.push(json!({ "panel": panel, "at": at, "y": 1.0 }));
        }
    }
    let widths = |sharex: bool| -> Result<Vec<f64>> {
        let bars = json!({ "mark": "bar", "x": column("at"), "y": column("y") });
        let args = json!({ "figures": { "by": [] }, "facet": column("panel"), "layers": [bars],
                           "sharex": sharex, "width": 600, "height": 300 });
        let figure = figures(json!(rows), args.clone())?
            .into_iter()
            .next()
            .ok_or("no figure")?;
        Ok(widths(&svg_of(&figure, size(&args)?)?))
    };
    let (shared, own) = (widths(true)?, widths(false)?);
    let ([first, .., last], [own_first, .., own_last]) = (&shared[..], &own[..]) else {
        return Err(format!("not five bars: {shared:?} {own:?}").into());
    };
    assert!(
        shared.len() == 5 && (first - last).abs() < 0.02,
        "one width on the shared x: {shared:?}"
    );
    assert!(
        own.len() == 5 && (own_first - own_last).abs() > 1.0,
        "a width for each panel's own x: {own:?}"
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
