//! The plot's args: the spec's schema, and each refusal of `valid` at its field.

use polaroid_core::schema::field;
use polaroid_core::{Pointer, Stage};
use serde_json::{Value, json};

use super::{Result, column, faults, registry};

/// Returns a line of `x` over `y`, a figure for each row, with `more` put in its args.
fn line_with(more: Value) -> Value {
    let mut args = json!({
        "figures": "row",
        "layers": [{ "mark": "line", "x": column("x"), "y": column("y") }],
    });
    if let (Some(args), Some(more)) = (args.as_object_mut(), more.as_object()) {
        args.extend(more.clone());
    }
    args
}

/// Returns the place and reason of the one fault of `args` over a row of two lists.
fn refused(args: Value) -> Result<(Stage, String, String)> {
    let rows = json!([{ "x": [0.0, 1.0], "y": [1.0, 2.0] }]);
    let found = faults(rows, args)?;
    let [(stage, Some(at), why)] = found.as_slice() else {
        return Err(format!("not one fault at a field: {found:?}").into());
    };
    Ok((
        *stage,
        at.as_str()
            .to_owned(),
        why.clone(),
    ))
}

#[test]
fn a_hole_at_a_channel_takes_the_schema_of_a_polars_expression() -> Result {
    let registry = registry();
    let schema = registry
        .schema("plot")
        .ok_or("no plot")?;
    let at = Pointer::from("/layers/0/y");
    let y = field(registry.defs(), schema, &at).ok_or("no field")?;
    assert_eq!(y["anyOf"][0]["$ref"], "#/$defs/Expr");
    Ok(())
}

#[test]
fn a_plot_names_its_figures() -> Result {
    let rows = json!([{ "x": 1.0 }]);
    let args = json!({ "layers": [{ "mark": "rule_x", "x": column("x") }] });
    let why = "missing field `figures`".to_owned();
    assert_eq!(faults(rows, args)?, [(Stage::Args, None, why)]);
    Ok(())
}

#[test]
fn a_field_of_another_mark_is_refused() -> Result {
    let args = line_with(json!({
        "layers": [{ "mark": "line", "x": column("x"), "y": column("y"), "x2": column("x") }],
    }));
    let found = refused(args)?;
    let why = "the mark `line` takes no `x2`".to_owned();
    assert_eq!(found, (Stage::Args, "/layers/0/x2".to_owned(), why));
    Ok(())
}

#[test]
fn each_refusal_of_the_args_is_at_its_field() -> Result {
    let line = |more: Value| {
        let mut layer = json!({ "mark": "line", "x": column("x"), "y": column("y") });
        if let (Some(layer), Some(more)) = (layer.as_object_mut(), more.as_object()) {
            layer.extend(more.clone());
        }
        json!({ "layers": [layer] })
    };
    let cases = [
        (
            json!({ "width": 0 }),
            "/width",
            "a figure is more than 0 pixels, not 0",
        ),
        (
            json!({ "layers": [] }),
            "/layers",
            "a panel has a layer or more",
        ),
        (
            line(json!({ "colour": "teal-ish" })),
            "/layers/0/colour",
            "`teal-ish` is no colour",
        ),
        (
            json!({ "colours": { "a/b": "nope" } }),
            "/colours/a~1b",
            "`nope` is no colour",
        ),
        (
            line(json!({ "opacity": 1.5 })),
            "/layers/0/opacity",
            "an opacity is from 0 to 1, and 1.5 is not",
        ),
        (
            json!({ "x_axis": { "limits": [2, 1] } }),
            "/x_axis/limits",
            "limits rise from the first to the second, not 2 to 1",
        ),
        (
            json!({ "y_axis": { "limits": [0, 1], "scale": "log" } }),
            "/y_axis/limits",
            "a log axis starts above 0",
        ),
        (
            json!({ "height": -1 }),
            "/height",
            "a figure is more than 0 pixels, not -1",
        ),
        (
            json!({ "colour_axis": { "fit": "robust" } }),
            "/colour_axis/fit",
            "there is no field `fit`",
        ),
        (
            line(json!({ "opacity": "high" })),
            "/layers/0/opacity",
            "invalid type: string \"high\", expected f64",
        ),
        (
            line(json!({ "dash": [4, "two"] })),
            "/layers/0/dash/1",
            "invalid type: string \"two\", expected f64",
        ),
        (
            json!({ "layers": [{ "mark": "rect", "x": column("x"), "x2": column("x"), "y": column("y") }] }),
            "/layers/0/y",
            "`y` comes with `y2`, or neither is given",
        ),
        (
            json!({ "layers": [{ "mark": "rule_y", "y": column("y"), "x2": column("x") }] }),
            "/layers/0/x2",
            "`x2` comes with `x`, or neither is given",
        ),
        (
            json!({ "layers": [{ "mark": "rect" }] }),
            "/layers/0",
            "a rect has `x` and `x2`, `y` and `y2`, or both",
        ),
        (
            json!({ "layers": [{ "mark": "rect", "x": column("x"), "x2": column("x"), "tip": [column("y")] }] }),
            "/layers/0/tip",
            "a rect over the whole width or height shows no tip",
        ),
    ];
    for (more, at, why) in cases {
        let found = refused(line_with(more)).map_err(|wrong| format!("{at}: {wrong}"))?;
        assert_eq!(found, (Stage::Args, at.to_owned(), why.to_owned()));
    }
    let (_, at, _) = refused(line_with(json!({ "x_axis": { "format": "two places" } })))?;
    assert_eq!(at, "/x_axis/format");
    Ok(())
}
