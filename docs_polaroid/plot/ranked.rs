//! Cells of names: each name of `x` or `y` at its rank, the names written as the ticks.

use serde_json::{Value, json};
use zink_list::kurbo::Point;

use super::panels::hits;
use super::pictures::{picture, same, size, svg_of};
use super::spans::words;
use super::{Result, column, figures, refused};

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
fn names_on_y_count_up_from_the_bottom() -> Result {
    let rows = json!([
        { "x": "a", "y": "first", "n": 1.0 },
        { "x": "a", "y": "second", "n": 2.0 },
    ]);
    let cells = json!({ "mark": "cells", "x": column("x"), "y": column("y"), "hue": column("n"),
                        "tip": [column("y")] });
    let args = json!({ "figures": { "by": [] }, "layers": [cells], "width": 400, "height": 300 });
    let figure = figures(rows, args.clone())?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    let (index, areas) = hits(&figure, size(&args)?);
    let area = areas
        .first()
        .ok_or("no plot area")?;
    let said = |y: f64| {
        index
            .nearest(Point::new(area.center().x, y), area.height())
            .map(|hit| figure.tip(hit.panel, hit.mark, hit.index))
    };
    let named = |name: &str| Some(vec![("y".to_owned(), name.to_owned())]);
    assert_eq!(said(area.y1), named("first"));
    assert_eq!(said(area.y0), named("second"));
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

#[test]
fn cells_of_names_in_a_facet_without_a_middle_name_stay_one_rank_wide() -> Result {
    let mut rows = Vec::new();
    for (case, names) in [
        ("u", ["a", "b", "c", "d"].as_slice()),
        ("v", &["a", "c"]),
        ("w", &["a", "b", "d"]),
    ] {
        for (i, name) in names
            .iter()
            .enumerate()
        {
            rows.push(json!({ "case": case, "name": name, "level": 0.0, "n": i as f64 }));
        }
    }
    let cells = json!({ "mark": "cells", "x": column("name"), "y": column("level"),
                        "hue": column("n") });
    let args = json!({ "figures": { "by": [] }, "facet": column("case"), "layers": [cells],
                       "width": 600, "height": 240 });
    let figure = figures(json!(rows), args.clone())?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    assert_eq!(figure.check(size(&args)?), []);
    let svg = svg_of(&figure, size(&args)?)?;
    let widths: Vec<&str> = svg
        .split("<image ")
        .skip(1)
        .filter_map(|image| {
            image
                .split("width='")
                .nth(1)?
                .split('\'')
                .next()
        })
        .collect();
    let [one, two, three, _] = widths[..] else {
        return Err(format!("not three panels and a colour bar: {widths:?}").into());
    };
    assert!(one == two && two == three, "{widths:?}");
    Ok(())
}

#[test]
fn a_number_on_an_axis_of_ranked_names_is_refused_at_its_channel() -> Result {
    let rows = json!([
        { "x": "a", "y": 0.0, "n": 1.0, "at": 7.0 },
        { "x": "b", "y": 0.0, "n": 2.0, "at": 7.0 },
    ]);
    let layers = json!([
        { "mark": "cells", "x": column("x"), "y": column("y"), "hue": column("n") },
        { "mark": "rule_x", "x": column("at") },
    ]);
    let args = json!({ "figures": { "by": [] }, "layers": layers });
    let why = "cells put names at their ranks on this axis, so a number here would read as a rank: \
               give the cells an axis of their own";
    assert_eq!(
        refused(rows, args)?,
        Some(("/layers/1/x".to_owned(), why.to_owned()))
    );
    Ok(())
}
