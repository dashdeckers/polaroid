//! The plot's columns in its plan: a figure per row or per group, the rule of depth, the names.

use polars::prelude::{DataType, col, lit};
use serde_json::{Value, json};

use super::{Of, Result, column, columns, first, refusal, schema};

/// Returns two curves of two cases: a row each, with lists `x` and `y`.
fn curves() -> Value {
    json!([
        { "case": "a", "curve": "left", "title": "case a", "x": [0.0, 1.0], "y": [1.0, 2.0] },
        { "case": "a", "curve": "right", "title": "case a", "x": [0.0, 1.0], "y": [2.0, 1.0] },
        { "case": "b", "curve": "left", "title": "case b", "x": [0.0, 1.0], "y": [0.5, 0.5] },
    ])
}

/// Returns a line of `x` over `y` coloured by `curve`, with `figures` and `title`.
fn line(
    figures: Value,
    title: Value,
) -> Value {
    json!({
        "figures": figures,
        "title": title,
        "layers": [{ "mark": "line", "x": column("x"), "y": column("y"), "hue": column("curve") }],
    })
}

#[test]
fn a_figure_for_each_row_keeps_every_column_and_adds_only_the_pictures() -> Result {
    let found = columns(curves(), line(json!("row"), column("title")))?;
    let all = [
        "case", "curve", "title", "x", "y", "plot",
    ];
    assert_eq!(found, all);
    Ok(())
}

#[test]
fn in_row_a_channel_that_computes_replaces_its_column_and_an_alias_gives_it_its_own() -> Result {
    let rows = json!([{ "x": 0.0, "y": 1.0 }, { "x": 1.0, "y": 2.0 }]);
    let dots = |y: Value| {
        let layer = json!({ "mark": "dots", "x": column("x"), "y": y });
        json!({ "figures": "row", "layers": [layer] })
    };
    let doubled = serde_json::to_value(col("y") * lit(2.0))?;
    let named = serde_json::to_value((col("y") * lit(2.0)).alias("twice"))?;
    assert_eq!(
        columns(rows.clone(), dots(doubled.clone()))?,
        ["x", "y", "plot"]
    );
    let below = super::rows(rows.clone(), dots(doubled), false)?;
    let ys: Vec<Option<f64>> = below
        .column("y")?
        .f64()?
        .iter()
        .collect();
    assert_eq!(ys, [Some(2.0), Some(4.0)]);
    assert_eq!(columns(rows, dots(named))?, ["x", "y", "twice", "plot"]);
    Ok(())
}

#[test]
fn a_figure_for_each_group_has_its_keys_and_a_list_of_each_channel() -> Result {
    let found = schema(
        curves(),
        line(json!({ "by": [column("case")] }), first("title")),
    )?;
    let names: Vec<&str> = found
        .iter_names()
        .map(|name| name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "case", "title", "x", "y", "curve", "plot"
        ]
    );
    let lists = DataType::List(Box::new(DataType::List(Box::new(DataType::Float64))));
    assert_eq!(found.get("x"), Some(&lists));
    assert_eq!(found.get("title"), Some(&DataType::String));
    assert_eq!(found.get("plot"), Some(&DataType::Binary));
    Ok(())
}

#[test]
fn a_plan_and_its_columns_draw_nothing_so_a_row_that_cannot_be_drawn_plans() -> Result {
    let rows = json!([{ "x": [0.0, 1.0, 2.0], "y": [1.0] }]);
    let args = json!({ "figures": "row", "layers": [{ "mark": "line", "x": column("x"), "y": column("y") }] });
    assert_eq!(refusal(rows.clone(), args.clone())?, None);
    assert!(schema(rows, args).is_ok());
    Ok(())
}

#[test]
fn each_refusal_of_the_columns_is_at_its_channel() -> Result {
    let line_of = |x: Value, y: Value, hue: Value| json!({ "figures": "row", "layers": [{ "mark": "line", "x": x, "y": y, "hue": hue }] });
    let alias = json!({ "Alias": [column("y"), "x"] });
    let cases = [
        (
            line_of(column("x"), column("y"), column("nope")),
            "/layers/0/hue",
            "nope",
        ),
        (
            line_of(column("x"), alias, column("curve")),
            "/layers/0/y",
            "as `/layers/0/x` does",
        ),
        (
            line_of(column("x"), column("curve"), column("case")),
            "/layers/0/y",
            "a position is a number",
        ),
        (
            json!({ "figures": "row", "layers": [{ "mark": "rect", "x": column("x"), "x2": column("x"), "hue": column("y") }] }),
            "/layers/0/hue",
            "a hue of numbers is for dots, lines, segments and cells",
        ),
        (
            json!({ "figures": "row", "layers": [{ "mark": "cells", "x": column("x"), "y": column("y"), "hue": column("curve") }] }),
            "/layers/0/hue",
            "the hue of cells is a number",
        ),
        (
            line_of(
                column("x"),
                column("y"),
                json!({ "Alias": [column("curve"), "plot"] }),
            ),
            "/layers/0/hue",
            "the column `plot` is the pictures",
        ),
    ];
    for (args, at, why) in cases {
        let found = refusal(curves(), args)?;
        let Some((Of::Plan, Some(place), text)) = &found else {
            return Err(format!("no refusal of the plan at a field: {found:?}").into());
        };
        assert_eq!(place.as_str(), at);
        assert!(text.contains(why), "{text}");
    }
    Ok(())
}

#[test]
fn a_line_runs_through_a_list_and_a_key_is_no_deeper_than_the_positions() -> Result {
    let rows = json!([{ "x": 1.0, "y": 2.0, "keys": ["a"] }]);
    let one = json!({ "figures": "row", "layers": [{ "mark": "line", "x": column("x"), "y": column("y") }] });
    let found = refusal(rows.clone(), one)?;
    let why = "a line runs through a list of points, and this is one value per figure";
    assert_eq!(
        found,
        Some((Of::Plan, Some("/layers/0/x".into()), why.to_owned()))
    );
    let dots = json!({ "figures": "row", "layers": [{ "mark": "dots", "x": column("x"), "y": column("y"), "hue": column("keys") }] });
    let found = refusal(rows, dots)?;
    let why = "this gives a list, deeper than the positions, which give one value";
    assert_eq!(
        found,
        Some((Of::Plan, Some("/layers/0/hue".into()), why.to_owned()))
    );
    Ok(())
}

#[test]
fn a_title_in_groups_takes_one_value_of_each() -> Result {
    let found = refusal(
        curves(),
        line(json!({ "by": [column("case")] }), column("title")),
    )?;
    let why = "a title is one value per figure: in groups, take one, such as with `first()`";
    assert_eq!(
        found,
        Some((Of::Plan, Some("/title".into()), why.to_owned()))
    );
    Ok(())
}

#[test]
fn a_frame_with_a_column_plot_is_refused() -> Result {
    let rows = json!([{ "plot": 1, "curve": "a", "x": [0.0], "y": [0.0] }]);
    let found = refusal(rows, line(json!("row"), Value::Null))?;
    let why = "the frame has a column `plot` already: drop or rename it above the plot";
    assert_eq!(found, Some((Of::Plan, None, why.to_owned())));
    Ok(())
}
