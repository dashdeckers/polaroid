//! The plot's args: what the spec requires of them alone, each refusal of `valid` at its field.

use serde_json::{Value, json};

use super::{Of, Result, column, refusal, spec_refusal, with};

/// Returns a line of `x` over `y`, a figure for each row, with `more` put in its args.
fn line_with(more: Value) -> Value {
    let args = json!({
        "figures": "row",
        "layers": [{ "mark": "line", "x": column("x"), "y": column("y") }],
    });
    with(args, more)
}

/// Returns what the refusal of `args` over a row of two lists is of, its place and its reason.
fn refused(args: Value) -> Result<(Of, String, String)> {
    let rows = json!([{ "x": [0.0, 1.0], "y": [1.0, 2.0] }]);
    let found = refusal(rows, args)?;
    let Some((of, Some(at), why)) = &found else {
        return Err(format!("no refusal at a field: {found:?}").into());
    };
    Ok((*of, at.clone(), why.clone()))
}

#[test]
fn a_value_of_the_wrong_kind_is_refused_where_the_spec_is_read_at_no_place() {
    let found = spec_refusal(&line_with(json!({ "width": "wide" })));
    let read = found.map(|(of, at, why)| (of, at, why.starts_with("invalid type: string")));
    assert_eq!(read, Some((Of::Spec, None, true)));
}

#[test]
fn a_plot_names_its_figures() -> Result {
    let rows = json!([{ "x": 1.0 }]);
    let args = json!({ "layers": [{ "mark": "rule_x", "x": column("x") }] });
    let why = "missing field `figures`".to_owned();
    assert_eq!(refusal(rows, args)?, Some((Of::Spec, None, why)));
    Ok(())
}

#[test]
fn each_refusal_of_the_args_is_at_its_field() -> Result {
    let line = |more: Value| {
        let layer = json!({ "mark": "line", "x": column("x"), "y": column("y") });
        json!({ "layers": [with(layer, more)] })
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
        assert_eq!(found, (Of::Spec, at.to_owned(), why.to_owned()));
    }
    let (_, at, _) = refused(line_with(json!({ "x_axis": { "format": "two places" } })))?;
    assert_eq!(at, "/x_axis/format");
    Ok(())
}
