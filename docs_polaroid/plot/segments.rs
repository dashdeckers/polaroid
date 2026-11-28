//! Segments: a straight line from (`x`, `y`) to (`x2`, `y2`) at each item.

use polaroid_core::{Pointer, Stage};
use serde_json::{Value, json};

use super::pictures::{picture, same, size, svg_of};
use super::spans::words;
use super::{Result, column, faults, figures};

/// Returns the moves of three wheels over four runs, a segment for each, coloured by run.
pub(crate) fn trails() -> (Value, Value) {
    let mut rows = Vec::new();
    for (wheel, (x, y), (dx, dy)) in [
        ("FL", (1.0, 1.0), (0.6, 0.3)),
        ("FR", (2.0, 3.0), (0.2, 0.7)),
        ("RL", (4.0, 1.5), (0.5, -0.2)),
    ] {
        for run in 1..=4 {
            let (from, to) = (f64::from(run - 1), f64::from(run));
            rows.push(json!({
                "wheel": wheel, "run": run,
                "x": x + dx * from, "y": y + dy * from * from / 2.0,
                "x2": x + dx * to, "y2": y + dy * to * to / 2.0,
            }));
        }
    }
    let args = json!({
        "figures": { "by": [] },
        "layers": [
            { "mark": "segment", "x": column("x"), "y": column("y"), "x2": column("x2"),
              "y2": column("y2"), "hue": column("run"), "linewidth": 3, "tip": [column("wheel")] },
            { "mark": "dots", "x": column("x2"), "y": column("y2"), "hue": column("run"),
              "size": 7 },
        ],
        "x_axis": { "label": "wear" },
        "y_axis": { "label": "noise" },
        "colour_axis": { "label": "run" },
        "width": 560, "height": 380,
    });
    (json!(rows), args)
}

#[test]
fn the_trails_are_drawn_as_their_picture() -> Result {
    same("trails", &picture(trails())?)
}

#[test]
fn a_segment_runs_from_x_y_to_x2_y2_and_both_ends_enter_the_fitting() -> Result {
    let rows = json!([{ "x": 1.0, "y": 1.0, "x2": 10.0, "y2": 5.0, "kind": "a" }]);
    let segment = json!({ "mark": "segment", "x": column("x"), "y": column("y"),
                          "x2": column("x2"), "y2": column("y2"), "tip": [column("kind")] });
    let args = json!({ "figures": "row", "layers": [segment], "width": 400, "height": 300 });
    let figure = figures(rows, args.clone())?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    assert_eq!(figure.check(size(&args)?), []);
    let svg = svg_of(&figure, size(&args)?)?;
    let said = words(&svg);
    assert!(
        said.contains(&"10")
            && said
                .iter()
                .any(|word| ["5", "5.0"].contains(word))
    );
    for end in 0..2 {
        assert_eq!(figure.tip(0, 0, end), [("kind".to_owned(), "a".to_owned())]);
    }
    Ok(())
}

#[test]
fn a_segment_takes_both_ends() -> Result {
    let rows = json!([{ "x": 1.0, "y": 1.0 }]);
    let segment =
        json!({ "mark": "segment", "x": column("x"), "y": column("y"), "x2": column("x") });
    let found = faults(rows, json!({ "figures": "row", "layers": [segment] }))?;
    let why = "the mark `segment` takes `y2`, which is not given".to_owned();
    assert_eq!(
        found,
        [(Stage::Args, Some(Pointer::from("/layers/0")), why)]
    );
    Ok(())
}
