//! A refusal of the spec as a fault: of the stage `Args` or `Plan`, at its field.

use polaroid_core::{Pointer, Stage};
use serde_json::{Value, json};

use super::{Result, column, faults, with};

/// Returns a line of `y` over `x`, a figure for each row, with `more` put in its args.
fn line_with(more: Value) -> Value {
    let args = json!({
        "figures": "row",
        "layers": [{ "mark": "line", "x": column("x"), "y": column("y") }],
    });
    with(args, more)
}

/// Returns the stage, the place and the reason of the one fault of `args` over a row of two lists.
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

/// Returns rows of two points, each with a position in the first panel and one in the second.
fn points() -> Value {
    json!([
        { "x": 0.0, "y": 0.0, "t": 0.0, "s": 100.0, "kind": "a" },
        { "x": 0.5, "y": 1.0, "t": 50.0, "s": 300.0, "kind": "b" },
    ])
}

/// Returns a panel of the layer `mark` of `y` over `x`, with `more` put in the layer.
fn panel(
    mark: &str,
    (x, y): (&str, &str),
    more: Value,
) -> Value {
    let layer = json!({ "mark": mark, "x": column(x), "y": column(y) });
    json!({ "layers": [with(layer, more)] })
}

/// Returns the args of one figure of all rows, of `panels`, with `more` put in them.
fn grid(
    panels: Value,
    more: Value,
) -> Value {
    let args = json!({ "figures": { "by": [] }, "panels": panels, "width": 500, "height": 400 });
    with(args, more)
}

#[test]
fn a_refusal_of_the_spec_alone_is_a_fault_of_the_stage_args_at_its_pointer() -> Result {
    let found = faults(points(), line_with(json!({ "width": 0 })))?;
    let why = "a figure is more than 0 pixels, not 0".to_owned();
    assert_eq!(found, [(Stage::Args, Some(Pointer::from("/width")), why)]);
    Ok(())
}

#[test]
fn a_refusal_over_the_columns_is_a_fault_of_the_stage_plan_at_its_pointer() -> Result {
    let layer = json!({ "mark": "dots", "x": column("x"), "y": column("kind") });
    let found = faults(points(), json!({ "figures": "row", "layers": [layer] }))?;
    let why = "a position is a number".to_owned();
    assert_eq!(
        found,
        [(Stage::Plan, Some(Pointer::from("/layers/0/y")), why)]
    );
    Ok(())
}

#[test]
fn a_frame_with_a_column_plot_is_a_fault_of_the_stage_plan_at_no_field() -> Result {
    let rows = json!([{ "plot": 1, "x": 0.0, "y": 0.0 }]);
    let dots = json!({ "mark": "dots", "x": column("x"), "y": column("y") });
    let found = faults(rows, json!({ "figures": "row", "layers": [dots] }))?;
    let why = "the frame has a column `plot` already: drop or rename it above the plot".to_owned();
    assert_eq!(found, [(Stage::Plan, None, why)]);
    Ok(())
}

#[test]
fn a_value_the_args_cannot_read_is_refused_at_its_field() -> Result {
    let line = |more: Value| {
        let layer = json!({ "mark": "line", "x": column("x"), "y": column("y") });
        json!({ "layers": [with(layer, more)] })
    };
    let cases = [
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
    ];
    for (more, at, why) in cases {
        let found = refused(line_with(more)).map_err(|wrong| format!("{at}: {wrong}"))?;
        assert_eq!(found, (Stage::Args, at.to_owned(), why.to_owned()));
    }
    Ok(())
}

#[test]
fn a_field_the_spec_does_not_have_is_refused_at_its_place() -> Result {
    let found = refused(line_with(json!({ "colour_axis": { "fit": "robust" } })))?;
    let why = "there is no field `fit`";
    assert_eq!(
        found,
        (Stage::Args, "/colour_axis/fit".to_owned(), why.to_owned())
    );
    let line = panel("line", ("x", "y"), json!({}));
    let legend = json!({ "panels": [[line], [{ "layers": line["layers"], "legend": "below" }]] });
    let found = faults(points(), grid(json!([[line], [line]]), legend))?;
    let why = "there is no field `legend`".to_owned();
    assert_eq!(
        found,
        [(Stage::Args, Some(Pointer::from("/panels/1/0/legend")), why)]
    );
    Ok(())
}
