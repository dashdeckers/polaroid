//! What a rule or a panel has of its own: a rule's opacity, a panel's title and colour axis.

use serde_json::{Value, json};

use super::pictures::picture;
use super::spans::words;
use super::{Result, column, faults};

/// Returns a grid of cells, `level` over `x` and `y`, at each of 0 to 2, with a name each side.
fn grid() -> Value {
    let mut rows = Vec::new();
    for x in 0..3 {
        for y in 0..3 {
            let level = f64::from(x * 3 + y);
            rows.push(
                json!({ "x": x, "y": y, "level": level, "left": "first", "right": "second" }),
            );
        }
    }
    json!(rows)
}

/// Returns a panel of cells of `level`, with `more` put in the panel.
fn cells(more: Value) -> Value {
    let mut panel = json!({ "layers": [{ "mark": "cells", "x": column("x"), "y": column("y"),
                                          "hue": column("level") }] });
    if let (Some(panel), Some(more)) = (panel.as_object_mut(), more.as_object()) {
        panel.extend(more.clone());
    }
    panel
}

/// Returns the args of one figure of all rows of `panels`.
fn args(panels: Value) -> Value {
    json!({ "figures": { "by": [] }, "panels": panels, "width": 640, "height": 300 })
}

#[test]
fn a_rule_fades_by_its_opacity() -> Result {
    let rows = json!([{ "x": 0.0, "y": 1.0 }, { "x": 1.0, "y": 2.0 }]);
    let drawn = |more: Value| {
        let mut rule = json!({ "mark": "rule_y", "y": column("y") });
        if let (Some(rule), Some(more)) = (rule.as_object_mut(), more.as_object()) {
            rule.extend(more.clone());
        }
        let args =
            json!({ "figures": { "by": [] }, "layers": [rule], "width": 300, "height": 200 });
        picture((rows.clone(), args))
    };
    let (plain, faded) = (drawn(json!({}))?, drawn(json!({ "opacity": 0.25 }))?);
    assert!(!plain.contains("0.25") && faded.contains("0.25"));
    Ok(())
}

#[test]
fn a_panel_is_titled_by_its_own_title_read_from_the_row() -> Result {
    let first = |name: &str| json!({ "Alias": [{ "Agg": { "First": column(name) } }, name] });
    let panels = json!([[
        cells(json!({ "title": first("left") })),
        cells(json!({ "title": first("right") }))
    ]]);
    let svg = picture((grid(), args(panels)))?;
    let words = words(&svg);
    assert!(words.contains(&"first") && words.contains(&"second"));
    Ok(())
}

#[test]
fn a_panel_with_its_own_colour_axis_draws_its_own_ramp_and_bar() -> Result {
    let own = json!({ "colour_axis": { "label": "own", "limits": [0, 20], "format": ".0f" } });
    let svg = picture((grid(), args(json!([[cells(json!({})), cells(own)]]))))?;
    let words = words(&svg);
    assert!(words.contains(&"level") && words.contains(&"own") && words.contains(&"20"));
    let first = |name: &str| json!({ "Alias": [{ "Agg": { "First": column(name) } }, name] });
    let titled = |name: &str| cells(json!({ "title": first(name), "colour_axis": {} }));
    let svg = picture((
        grid(),
        args(json!([[
            titled("left"),
            titled("right")
        ]])),
    ))?;
    let words = super::spans::words(&svg);
    for title in ["first", "second"] {
        let count = words
            .iter()
            .filter(|word| **word == title)
            .count();
        assert_eq!(count, 2, "{title}: the panel's title and its bar's");
    }
    let log = json!({ "colour_axis": { "scale": "log" } });
    picture((grid(), args(json!([[cells(json!({})), cells(log)]]))))?;
    Ok(())
}

#[test]
fn each_refusal_of_a_panels_title_or_colour_axis_is_at_its_field() -> Result {
    let titled = json!({ "facet": column("left"), "title": column("right") });
    let cases = [
        (
            args(json!([[cells(titled)]])),
            "/panels/0/0/title",
            "a faceted panel is titled by its facets: leave out `title`",
        ),
        (
            args(json!([[cells(
                json!({ "title": column("right") })
            )]])),
            "/panels/0/0/title",
            "a title is one value per figure: in groups, take one, such as with `first()`",
        ),
        (
            args(json!([[cells(
                json!({ "colour_axis": { "limits": [2, 1] } })
            )]])),
            "/panels/0/0/colour_axis/limits",
            "limits rise from the first to the second, not 2 to 1",
        ),
    ];
    for (args, at, why) in cases {
        let found = faults(grid(), args)?;
        let [(_, Some(found_at), found_why)] = found.as_slice() else {
            return Err(format!("{at}: not one fault at a field: {found:?}").into());
        };
        assert_eq!((found_at.as_str(), found_why.as_str()), (at, why));
    }
    Ok(())
}
