//! Names on x: texts at even places with their names as ticks, `dodge`, and groups under them.

use polaroid_core::Stage;
use serde_json::{Value, json};

use super::pictures::{picture, same, size, svg_of};
use super::spans::{at, words};
use super::{Result, column, faults, figures};

/// Returns the damage of each wheel of three axles over three runs, dodged by run, by axle.
pub(crate) fn board() -> (Value, Value) {
    let mut rows = Vec::new();
    for (axle, wear) in [
        ("axle 1", 0.2),
        ("axle 2", 0.5),
        ("axle 3", 0.3),
    ] {
        for (side, lean) in [("left", 0.0), ("right", 0.15)] {
            for (run, grown) in [
                ("run 1", 0.0),
                ("run 2", 0.1),
                ("run 3", 0.25),
            ] {
                let damage = wear + lean + grown;
                rows.push(json!({ "axle": axle, "side": side, "run": run, "damage": damage }));
            }
        }
    }
    let args = json!({
        "figures": { "by": [] },
        "layers": [
            { "mark": "dots", "x": column("side"), "y": column("damage"), "hue": column("run"),
              "dodge": true, "x_group": column("axle"), "size": 9, "tip": [column("run")] },
            { "mark": "rule_y", "y": at(0.7, "limit"), "colour": "#d62839", "dash": [4, 2] },
        ],
        "x_axis": { "label": "wheel" },
        "y_axis": { "label": "damage" },
        "width": 600, "height": 360,
    });
    (json!(rows), args)
}

/// Returns the SVG of one figure of a layer of dots of `more` over all `rows`.
fn drawn(
    rows: Value,
    more: Value,
) -> Result<String> {
    let mut layer = json!({ "mark": "dots", "x": column("side"), "y": column("damage") });
    if let (Some(layer), Some(more)) = (layer.as_object_mut(), more.as_object()) {
        layer.extend(more.clone());
    }
    let args = json!({ "figures": { "by": [] }, "layers": [layer], "width": 400, "height": 300 });
    let figure = figures(rows, args.clone())?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    assert_eq!(figure.check(size(&args)?), []);
    svg_of(&figure, size(&args)?)
}

#[test]
fn the_board_is_drawn_as_its_picture() -> Result {
    same("board", &picture(board())?)
}

#[test]
fn names_on_x_stand_at_even_places_in_the_order_they_first_come_with_their_names_as_ticks() -> Result
{
    let rows = json!([
        { "side": "right", "damage": 1.0 },
        { "side": "left", "damage": 2.0 },
        { "side": "right", "damage": 3.0 },
    ]);
    let svg = drawn(rows, json!({}))?;
    let ticks: Vec<&str> = words(&svg)
        .into_iter()
        .filter(|word| ["left", "right"].contains(word))
        .collect();
    assert_eq!(ticks, ["right", "left"]);
    Ok(())
}

#[test]
fn dodge_sets_the_values_of_a_hue_beside_each_other_at_each_name() -> Result {
    let (rows, _) = board();
    let hue = json!({ "hue": column("run") });
    let dodged = json!({ "hue": column("run"), "dodge": true });
    let [over, beside] = [hue, dodged].map(|more| drawn(rows.clone(), more));
    let (over, beside) = (over?, beside?);
    assert_ne!(over, beside);
    assert_eq!(words(&over), words(&beside));
    Ok(())
}

#[test]
fn a_legend_lists_the_values_drawn_at_names_and_leaves_out_one_without_a_y() -> Result {
    let rows = json!([
        { "side": "left", "damage": 1.0, "state": "worn" },
        { "side": "right", "damage": 2.0, "state": "cracked" },
        { "side": "left", "damage": null, "state": "fresh" },
    ]);
    let svg = drawn(rows, json!({ "hue": column("state") }))?;
    let said = words(&svg);
    assert!(said.contains(&"worn") && said.contains(&"cracked"));
    assert!(!said.contains(&"fresh"));
    Ok(())
}

#[test]
fn group_labels_stand_once_under_each_run_of_names_and_a_name_may_repeat_in_another() -> Result {
    let (rows, _) = board();
    let svg = drawn(rows, json!({ "x_group": column("axle") }))?;
    let count = |word: &str| {
        words(&svg)
            .iter()
            .filter(|said| **said == word)
            .count()
    };
    assert_eq!((count("left"), count("right"), count("axle 2")), (3, 3, 1));
    Ok(())
}

#[test]
fn a_rule_x_stands_at_the_middle_of_its_name() -> Result {
    let rows = json!([{ "side": "left", "damage": 1.0 }, { "side": "right", "damage": 2.0 }]);
    let layers = json!([
        { "mark": "dots", "x": column("side"), "y": column("damage") },
        { "mark": "rule_x", "x": column("side") },
    ]);
    let args = json!({ "figures": { "by": [] }, "layers": layers, "width": 400, "height": 300 });
    let figure = figures(rows, args.clone())?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    assert_eq!(figure.check(size(&args)?), []);
    let svg = svg_of(&figure, size(&args)?)?;
    let dot = svg
        .split("<use xlink:href='#m1' x='")
        .nth(1)
        .and_then(|rest| {
            rest.split('\'')
                .next()
        })
        .ok_or("no dot")?;
    assert!(
        svg.contains(&format!("M{dot},")),
        "a rule through the dot at x {dot}"
    );
    Ok(())
}

#[test]
fn each_refusal_of_names_on_x_is_at_its_field() -> Result {
    let rows = json!([{ "side": "left", "run": "a", "damage": 1.0, "n": 2.0 }]);
    let layer = |mark: &str, more: Value| {
        let mut layer = json!({ "mark": mark, "x": column("side"), "y": column("damage") });
        if let (Some(layer), Some(more)) = (layer.as_object_mut(), more.as_object()) {
            layer.extend(more.clone());
        }
        json!({ "figures": "row", "layers": [layer] })
    };
    let cases = [
        (
            json!({ "figures": { "by": [] }, "layers": [
                { "mark": "line", "x": column("side"), "y": column("damage") },
            ] }),
            Stage::Plan,
            "/layers/0/x",
            "a position is a number: names on `x` are for dots, bars, cells and `rule_x`",
        ),
        (
            layer("dots", json!({ "dodge": true })),
            Stage::Args,
            "/layers/0/dodge",
            "`dodge` sets the values of a `hue` beside each other, and this layer has none",
        ),
        (
            layer(
                "dots",
                json!({ "x": column("n"), "hue": column("run"), "dodge": true }),
            ),
            Stage::Plan,
            "/layers/0/dodge",
            "`dodge` sets the values of a `hue` of text beside each other at each name on `x`",
        ),
        (
            layer(
                "dots",
                json!({ "x": column("n"), "x_group": column("run") }),
            ),
            Stage::Plan,
            "/layers/0/x_group",
            "group labels name runs of names on `x`, and this `x` is numbers",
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
    let drawn = |args: Value| {
        figures(rows.clone(), args)
            .err()
            .map(|why| why.to_string())
    };
    let mut limited = layer("dots", json!({}));
    limited["x_axis"] = json!({ "limits": [0, 1] });
    let why = "names stand at even places: `limits`, `scale`, `fit` and `format` are for numbers";
    assert_eq!(drawn(limited).as_deref(), Some(why));
    let mixed = json!({ "figures": "row", "layers": [
        { "mark": "dots", "x": column("side"), "y": column("damage") },
        { "mark": "dots", "x": column("n"), "y": column("damage") },
    ] });
    let why = "another layer puts names on this axis, so this `x` is names too";
    assert_eq!(drawn(mixed).as_deref(), Some(why));
    Ok(())
}
