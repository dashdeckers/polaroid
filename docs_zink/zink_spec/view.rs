//! The view of a figure, and what its picture says: a part of each axis drawn, and where its
//! panels and its points are.

use serde::Deserialize;
use serde_json::{Value, json};

use super::{Of, Result, column, columns, refusal, rows, spec_refusal, with};

/// What a picture says: the area of each panel, and each point's place and words.
#[derive(Deserialize)]
struct Hover {
    areas: Vec<[f64; 4]>,
    points: Vec<(f64, f64, String)>,
}

/// A line through eleven points from (0, 0) to (10, 100), whose picture says where they are.
fn ramp() -> (Value, Value) {
    let x: Vec<f64> = (0..=10)
        .map(f64::from)
        .collect();
    let y: Vec<f64> = x
        .iter()
        .map(|x| 10.0 * x)
        .collect();
    let args = json!({
        "figures": "row",
        "layers": [{ "mark": "line", "x": column("x"), "y": column("y") }],
        "hover": true, "format": "svg", "width": 400, "height": 300,
    });
    (json!([{ "x": x, "y": y }]), args)
}

/// Returns what the first picture of the plot over `table` says.
fn hover(
    table: Value,
    args: Value,
) -> Result<Hover> {
    let said = rows(table, args, true)?;
    let said = said
        .column("hover")?
        .str()?
        .get(0)
        .ok_or("the picture says nothing")?;
    Ok(serde_json::from_str(said)?)
}

/// Returns the words of each point `said` has, in the order they are said.
fn words(said: &Hover) -> Vec<&str> {
    said.points
        .iter()
        .map(|(_, _, words)| words.as_str())
        .collect()
}

#[test]
fn a_plot_that_asks_adds_a_column_of_where_its_panels_and_points_are_and_what_each_says() -> Result
{
    let (table, args) = ramp();
    let quiet = with(args.clone(), json!({ "hover": false }));
    assert_eq!(columns(table.clone(), quiet)?, ["x", "y", "plot"]);
    assert_eq!(
        columns(table.clone(), args.clone())?,
        ["x", "y", "plot", "hover"]
    );
    let said = hover(table, args)?;
    let [[left, top, right, bottom]] = said.areas[..] else {
        return Err("one panel has one area".into());
    };
    assert!(
        0.0 < left && left < right && right <= 1.0,
        "across the width"
    );
    assert!(0.0 < top && top < bottom && bottom < 1.0, "down the height");
    assert_eq!(words(&said).len(), 11);
    assert_eq!(words(&said)[..2], ["x: 0, y: 0", "x: 1, y: 10"]);
    for pair in said
        .points
        .windows(2)
    {
        assert!(
            pair[0].0 < pair[1].0 && pair[0].1 > pair[1].1,
            "the line rises to the right"
        );
    }
    Ok(())
}

#[test]
fn a_view_draws_of_each_axis_the_part_it_names_of_what_the_whole_figure_gives_it() -> Result {
    let (table, args) = ramp();
    let whole = hover(table.clone(), args.clone())?;
    let middle = with(args.clone(), json!({ "view": { "x": [0.25, 0.75] } }));
    let middle = hover(table.clone(), middle)?;
    assert_eq!(
        words(&middle),
        [
            "x: 3, y: 30",
            "x: 4, y: 40",
            "x: 5, y: 50",
            "x: 6, y: 60",
            "x: 7, y: 70"
        ]
    );
    let at = |said: &Hover, words: &str| {
        said.points
            .iter()
            .find(|point| point.2 == words)
            .map(|point| (point.0, point.1))
            .ok_or("no such point")
    };
    let (before, after) = (at(&whole, "x: 5, y: 50")?, at(&middle, "x: 5, y: 50")?);
    assert!(
        (before.0 - after.0).abs() < 1e-4,
        "the middle of the axis stays in its middle"
    );
    assert!(
        (before.1 - after.1).abs() < 1e-4,
        "an axis the view leaves out is drawn whole"
    );
    assert!(at(&middle, "x: 3, y: 30")?.0 < at(&whole, "x: 3, y: 30")?.0);
    let corner = json!({ "view": { "x": [0.25, 0.75], "y": [0.0, 0.5] } });
    let corner = hover(table, with(args, corner))?;
    assert_eq!(
        words(&corner),
        [
            "x: 3, y: 30",
            "x: 4, y: 40",
            "x: 5, y: 50"
        ]
    );
    Ok(())
}

#[test]
fn a_part_of_a_log_axis_is_told_along_the_axis_not_along_its_numbers() -> Result {
    let table = json!([{ "x": [1.0, 10.0, 100.0, 1000.0], "y": [1.0, 2.0, 3.0, 4.0] }]);
    let more = json!({
        "x_axis": { "scale": "log", "limits": [1, 1000] },
        "view": { "x": [0.0, 0.5] },
    });
    let said = hover(table, with(ramp().1, more))?;
    assert_eq!(words(&said), ["x: 1, y: 1", "x: 10, y: 2"]);
    Ok(())
}

#[test]
fn an_axis_of_names_is_drawn_whole_in_any_view() -> Result {
    let table = json!([
        { "name": "a", "count": 1.0 },
        { "name": "b", "count": 2.0 },
        { "name": "c", "count": 3.0 },
    ]);
    let args = json!({
        "figures": { "by": [] },
        "layers": [{ "mark": "bar", "x": column("name"), "y": column("count") }],
        "hover": true, "view": { "x": [0.4, 0.6] },
    });
    let said = hover(table, args)?;
    assert_eq!(
        words(&said),
        [
            "name: a, count: 1",
            "name: b, count: 2",
            "name: c, count: 3"
        ]
    );
    // the names of cells are ticks on an axis of numbers, and are drawn whole as well
    let cells: Vec<Value> = (0..5)
        .flat_map(|band| ["a", "b"].map(|fan| json!({ "band": band, "fan": fan, "level": 1.0 })))
        .collect();
    let args = json!({
        "figures": { "by": [] },
        "layers": [{ "mark": "cells", "x": column("band"), "y": column("fan"),
                     "hue": column("level") }],
        "hover": true, "view": { "x": [0.4, 0.6], "y": [0.4, 0.6] },
    });
    let said = hover(json!(cells), args)?;
    let mut said = words(&said);
    said.sort_unstable();
    assert_eq!(
        said,
        [
            "band: 2, fan: a",
            "band: 2, fan: b"
        ]
    );
    Ok(())
}

#[test]
fn a_number_under_the_cursor_is_said_to_six_digits() -> Result {
    let table =
        json!([{ "x": [0.173828125, 12345678.5], "y": [0.386943374689544, 0.0000012345678] }]);
    let said = hover(table, ramp().1)?;
    assert_eq!(
        words(&said),
        [
            "x: 0.173828, y: 0.386943",
            "x: 12345679, y: 0.00000123457"
        ]
    );
    Ok(())
}

#[test]
fn a_view_that_does_not_rise_is_refused_at_its_place() {
    let flat = with(ramp().1, json!({ "view": { "y": [0.5, 0.5] } }));
    let why = "a view rises from its first place to its second, not 0.5 to 0.5";
    let refused = (Of::Spec, Some("/view/y".to_owned()), why.to_owned());
    assert_eq!(spec_refusal(&flat), Some(refused));
}

#[test]
fn a_frame_with_a_column_hover_is_refused_only_where_the_plot_adds_one() -> Result {
    let table = json!([{ "x": [0.0, 1.0], "y": [0.0, 1.0], "hover": "taken" }]);
    let args = ramp().1;
    let why = "the frame has a column `hover` already: drop or rename it above the plot";
    let refused = (Of::Plan, None, why.to_owned());
    assert_eq!(refusal(table.clone(), args.clone())?, Some(refused));
    assert_eq!(refusal(table, with(args, json!({ "hover": false })))?, None);
    Ok(())
}
