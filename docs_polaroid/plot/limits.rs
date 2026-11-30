//! The limits of an axis: two numbers, or one value a figure read from its row as `title` is.

use polaroid_core::Pointer;
use polaroid_core::schema::field;
use serde_json::{Value, json};

use super::pictures::{picture, size, svg_of};
use super::spans::words;
use super::{Result, column, faults, figures, first, registry, set};

/// Returns two figures of a line from 0 to 1, each with its own `top`.
fn tops(top: [Value; 2]) -> Value {
    let [one, two] = top;
    json!([
        { "case": "one", "x": [0.0, 1.0], "y": [0.0, 1.0], "top": one, "kind": "a" },
        { "case": "two", "x": [0.0, 1.0], "y": [0.0, 1.0], "top": two, "kind": "b" },
    ])
}

/// Returns the args of a line of x over y, a figure a row, its y over `limits`.
fn line(limits: Value) -> Value {
    json!({
        "figures": "row",
        "layers": [{ "mark": "line", "x": column("x"), "y": column("y") }],
        "y_axis": { "limits": limits },
        "width": 400, "height": 300,
    })
}

/// Returns the SVG of each figure of `args` over `rows`.
fn drawn(
    rows: Value,
    args: Value,
) -> Result<Vec<String>> {
    let size = size(&args)?;
    figures(rows, args)?
        .iter()
        .map(|figure| svg_of(figure, size))
        .collect()
}

#[test]
fn a_limit_read_from_the_row_is_worked_out_for_each_figure() -> Result {
    let svgs = drawn(
        tops([json!(10), json!(500)]),
        line(json!([0, column("top")])),
    )?;
    let [one, two] = &svgs[..] else {
        return Err("not two figures".into());
    };
    let (one, two) = (words(one), words(two));
    assert!(one.contains(&"10") && !one.contains(&"500"));
    assert!(two.contains(&"500") && !two.contains(&"10"));
    Ok(())
}

#[test]
fn integer_limits_draw_as_the_same_floats_and_a_number_stays_a_number() -> Result {
    let rows = || tops([json!(10), json!(500)]);
    let integers = picture((rows(), line(json!([0, 8]))))?;
    let floats = picture((rows(), line(json!([0.0, 8.0]))))?;
    assert_eq!(integers, floats);
    assert!(words(&integers).contains(&"8"));
    Ok(())
}

#[test]
fn each_refusal_of_a_limit_read_from_the_row_is_at_its_end() -> Result {
    let mut grouped = line(json!([0, column("top")]));
    set(
        &mut grouped,
        "",
        "figures",
        json!({ "by": [column("kind")] }),
    )?;
    set(&mut grouped, "/layers/0", "x", first("x"))?;
    set(&mut grouped, "/layers/0", "y", first("y"))?;
    let planned = [
        (
            grouped,
            "a limit is one value a figure: in groups, take one, such as with `max()`",
        ),
        (line(json!([0, column("kind")])), "a limit is a number"),
    ];
    for (args, why) in planned {
        let found = faults(tops([json!(10), json!(500)]), args)?;
        let [(_, Some(at), found_why)] = found.as_slice() else {
            return Err(format!("not one fault at a field: {found:?}").into());
        };
        assert_eq!((at.as_str(), found_why.as_str()), ("/y_axis/limits/1", why));
    }
    Ok(())
}

#[test]
fn a_null_or_falling_limit_read_for_one_figure_fits_that_axis_in_that_figure() -> Result {
    let fitted = drawn(tops([json!(10), json!(500)]), line(json!(null)))?;
    for top in [Value::Null, json!(-1)] {
        let svgs = drawn(tops([json!(10), top]), line(json!([0, column("top")])))?;
        let [one, two] = &svgs[..] else {
            return Err("not two figures".into());
        };
        assert!(words(one).contains(&"10"));
        assert_eq!(Some(two), fitted.get(1));
    }
    Ok(())
}

#[test]
fn a_hole_at_a_limit_takes_a_number_or_a_polars_expression() -> Result {
    let registry = registry();
    let schema = registry
        .schema("plot")
        .ok_or("no plot")?;
    let at = Pointer::from("/y_axis/limits/1");
    let limit = field(registry.defs(), schema, &at).ok_or("no field")?;
    assert_eq!(limit["$ref"], "#/$defs/AxisLimit");
    let def = &registry.defs()["AxisLimit"];
    assert_eq!(
        (&def["anyOf"][0]["type"], &def["anyOf"][1]["$ref"]),
        (&json!("number"), &json!("#/$defs/Expr"))
    );
    Ok(())
}
