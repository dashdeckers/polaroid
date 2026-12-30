//! The fields of each mark: every field the schema lists is drawn by a mark or refused for it.

use std::collections::BTreeMap;

use polars::prelude::{DataFrame, Schema};
use serde_json::{Map, Value, json};
use zink_list::kurbo::Size;
use zink_spec::{Plot, draw};

use super::pictures::svg_of;
use super::{Of, Result, column, figures, refusal};

/// The fields each mark requires, then those it takes besides, as the handbook's table says.
const TABLE: [(&str, &str, &str); 8] = [
    (
        "line",
        "x y",
        "hue series tip colour opacity linewidth dash",
    ),
    (
        "dots",
        "x y",
        "hue tip colour opacity size shape marker fillstyle dodge x_group",
    ),
    ("rect", "", "x x2 y y2 hue tip colour opacity"),
    ("rule_x", "x", "y y2 colour opacity linewidth dash"),
    ("rule_y", "y", "x x2 colour opacity linewidth dash"),
    ("cells", "x y hue", "tip"),
    ("bar", "x y", "hue tip dodge x_group"),
    (
        "segment",
        "x x2 y y2",
        "hue tip colour opacity linewidth dash",
    ),
];

/// Returns the rows every layer is drawn of: a grid of four points, each with two ends and a kind.
fn rows() -> Value {
    json!([
        { "x": 0.0, "x2": 0.5, "y": 0.0, "y2": 0.5, "kind": "a", "n": 1.0 },
        { "x": 0.0, "x2": 0.5, "y": 1.0, "y2": 1.5, "kind": "a", "n": 2.0 },
        { "x": 1.0, "x2": 1.5, "y": 0.0, "y2": 0.5, "kind": "b", "n": 3.0 },
        { "x": 1.0, "x2": 1.5, "y": 1.0, "y2": 1.5, "kind": "b", "n": 4.0 },
    ])
}

/// Returns the value a layer gives `field` in this walk, if the walk knows the field.
fn sample(field: &str) -> Option<Value> {
    Some(match field {
        "x" | "x2" | "y" | "y2" => column(field),
        "hue" | "series" => column("kind"),
        "tip" => json!([column("n")]),
        "colour" => json!("#ff0000"),
        "opacity" => json!(0.5),
        "linewidth" => json!(5.0),
        "dash" => json!([4.0, 2.0]),
        "size" => json!(12.0),
        "shape" => column("kind"),
        "marker" => json!("square"),
        "fillstyle" => json!("none"),
        "dodge" => json!(true),
        "x_group" => column("kind"),
        _ => return None,
    })
}

/// Returns the fields of the smallest layer of `mark` the walk starts from.
fn base(mark: &str) -> Option<Vec<(&'static str, Value)>> {
    let place = |name: &'static str| (name, column(name));
    Some(match mark {
        "line" | "dots" => vec![place("x"), place("y")],
        "rect" => vec![
            place("x"),
            place("x2"),
            place("y"),
            place("y2"),
        ],
        "bar" => vec![place("x"), place("y")],
        "segment" => vec![
            place("x"),
            place("x2"),
            place("y"),
            place("y2"),
        ],
        "rule_x" => vec![place("x")],
        "rule_y" => vec![place("y")],
        "cells" => vec![
            place("x"),
            place("y"),
            ("hue", column("n")),
        ],
        _ => return None,
    })
}

/// Returns the other end of a span's `field`, given or left out with it.
fn partner(field: &str) -> Option<&'static str> {
    match field {
        "x" => Some("x2"),
        "x2" => Some("x"),
        "y" => Some("y2"),
        "y2" => Some("y"),
        _ => None,
    }
}

/// Returns the fields a layer gives beside `field` before it can draw it: names on x, a hue.
fn needs(field: &str) -> Vec<(&'static str, Value)> {
    match field {
        "dodge" => vec![
            ("x", column("kind")),
            ("hue", column("kind")),
        ],
        "x_group" => vec![("x", column("kind"))],
        _ => Vec::new(),
    }
}

/// Returns what one figure of a layer shows, its SVG and its first tips, or its one refusal.
fn shown(layer: &Map<String, Value>) -> Result<std::result::Result<String, String>> {
    let args = json!({ "figures": { "by": [] }, "layers": [layer], "width": 300, "height": 200 });
    let found = refusal(rows(), args.clone())?;
    if let Some((_, at, why)) = &found {
        let at = at
            .as_ref()
            .map_or("", |at| at.as_str());
        return Ok(Err(format!("{at}: {why}")));
    }
    let figure = figures(rows(), args)?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    let mut said = svg_of(&figure, Size::new(300.0, 200.0))?;
    for mark in 0..4 {
        for item in 0..4 {
            said.push_str(&format!("{:?}", figure.tip(0, mark, item)));
        }
    }
    Ok(Ok(said))
}

/// Returns the words of `text` in order of the alphabet.
fn sorted(text: &str) -> Vec<&str> {
    let mut words: Vec<&str> = text
        .split_whitespace()
        .collect();
    words.sort_unstable();
    words
}

#[test]
fn every_field_of_every_mark_is_drawn_or_refused_at_its_place_as_the_table_says() -> Result {
    let schema = schemars::schema_for!(Plot).to_value();
    let defs = &schema["$defs"];
    let marks: Vec<&str> = defs["Mark"]["oneOf"]
        .as_array()
        .ok_or("no marks")?
        .iter()
        .filter_map(|mark| mark["const"].as_str())
        .collect();
    let fields: Vec<&String> = defs["Layer"]["properties"]
        .as_object()
        .ok_or("no fields")?
        .keys()
        .filter(|field| *field != "mark")
        .collect();
    let mut found: BTreeMap<&str, (Vec<&str>, Vec<&str>)> = BTreeMap::new();
    for mark in marks {
        let start = base(mark).ok_or(format!("the walk has no layer of `{mark}`"))?;
        let mut layer = Map::new();
        layer.insert("mark".to_owned(), json!(mark));
        for (name, value) in start {
            layer.insert(name.to_owned(), value);
        }
        let before = shown(&layer)?.map_err(|why| format!("`{mark}` alone: {why}"))?;
        let (requires, takes) = found
            .entry(mark)
            .or_default();
        for field in &fields {
            let field = field.as_str();
            let given = layer.contains_key(field);
            let mut ground = layer.clone();
            for (name, value) in needs(field) {
                ground.insert(name.to_owned(), value);
            }
            let (ground, before) = match shown(&ground)? {
                Ok(shown) if ground != layer => (ground, shown),
                _ => (layer.clone(), before.clone()),
            };
            let mut changed = ground.clone();
            for end in [Some(field), partner(field)]
                .into_iter()
                .flatten()
            {
                let value = sample(end).ok_or(format!("the walk has no value of `{end}`"))?;
                match given {
                    true => changed.remove(end),
                    false => changed.insert(end.to_owned(), value),
                };
            }
            let wanted = match given {
                true => format!(
                    "/layers/0/{field}: the mark `{mark}` takes `{field}`, which is not given"
                ),
                false => format!("/layers/0/{field}: the mark `{mark}` takes no `{field}`"),
            };
            match shown(&changed)? {
                Ok(after) if after != before => takes.push(field),
                Ok(_) if (mark, field) == ("bar", "dodge") => takes.push(field),
                Ok(_) => return Err(format!("`{field}` of `{mark}` changes nothing").into()),
                Err(why) => {
                    let other = partner(field).map(|other| {
                        format!("/layers/0/{other}: the mark `{mark}` takes `{other}`, which is not given")
                    });
                    let either = given && other.as_ref() == Some(&why);
                    assert!(why == wanted || either, "`{field}` of `{mark}`: {why}");
                    if given {
                        requires.push(field);
                    }
                }
            }
        }
        requires.sort_unstable();
        takes.sort_unstable();
    }
    let table: BTreeMap<&str, (Vec<&str>, Vec<&str>)> = TABLE
        .iter()
        .map(|(mark, requires, takes)| (*mark, (sorted(requires), sorted(takes))))
        .collect();
    assert_eq!(found, table);
    Ok(())
}

#[test]
fn draw_refuses_what_valid_refuses_before_it_reads_a_row() -> Result {
    let layer = json!({ "mark": "dots", "x": column("x"), "y": column("y"), "dash": [4.0, 2.0] });
    let plot: Plot = serde_json::from_value(json!({ "figures": "row", "layers": [layer] }))?;
    let refused = draw(&plot, &Schema::default(), &DataFrame::empty()).err();
    let why = refused.map(|refusal| refusal.why);
    assert_eq!(why.as_deref(), Some("the mark `dots` takes no `dash`"));
    Ok(())
}

#[test]
fn a_misspelt_field_is_refused_where_the_args_are_read() -> Result {
    let misspelt = json!({ "figures": "row", "layers": [{ "mark": "dots", "color": "red" }] });
    let why = serde_json::from_value::<Plot>(misspelt).err();
    let why = why.map(|wrong| wrong.to_string());
    assert!(why.is_some_and(|why| why.starts_with("unknown field `color`")));
    Ok(())
}

#[test]
fn a_colour_beside_a_hue_is_refused_at_the_colour() -> Result {
    let layer = json!({ "mark": "dots", "x": column("x"), "y": column("y"), "hue": column("kind"),
                        "colour": "#ff0000" });
    let found = refusal(rows(), json!({ "figures": "row", "layers": [layer] }))?;
    let why = "a layer with a `hue` takes its colours from it: `colours` names one for a value";
    assert_eq!(
        found,
        Some((
            Of::Spec,
            Some("/layers/0/colour".to_owned()),
            why.to_owned()
        ))
    );
    Ok(())
}

#[test]
fn a_rule_y_follows_the_lists_of_its_own_y_and_refuses_ends_of_other_lengths() -> Result {
    let rows = json!([{ "y": [1.0, 2.0], "x": [0.0], "x2": [1.0] }]);
    let layer = json!({ "mark": "rule_y", "y": column("y"), "x": column("x"), "x2": column("x2") });
    let args = json!({ "figures": "row", "layers": [layer], "width": 300, "height": 200 });
    let why = figures(rows, args)
        .err()
        .map(|wrong| wrong.to_string());
    let wanted = "this has lists of other lengths than `/layers/0/y`";
    assert_eq!(why.as_deref(), Some(wanted));
    Ok(())
}
