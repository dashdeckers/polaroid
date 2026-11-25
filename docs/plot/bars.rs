//! Bars: from 0 to `y` at each name or number on x, coloured and dodged by a `hue`.

use polaroid_core::Stage;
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
fn bars_of_the_values_of_a_hue_stand_beside_each_other_when_dodged() -> Result {
    let (rows, _) = faults_by_week();
    let bars = |dodge: bool| {
        json!({ "mark": "bar", "x": column("component"), "y": column("faults"),
                "hue": column("week"), "dodge": dodge })
    };
    let (over, beside) = (drawn(rows.clone(), bars(false))?, drawn(rows, bars(true))?);
    assert_ne!(over, beside);
    assert_eq!(words(&over), words(&beside));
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
