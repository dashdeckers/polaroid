//! A figure of panels, each with its own layers and axes, in rows split by ratios.

use polaroid_core::schema::field;
use polaroid_core::{Pointer, Stage};
use rustd3_figure::cache::Cache;
use rustd3_figure::kurbo::{Rect, Size};
use rustd3_figure::{Figure, Held, Target};
use serde_json::{Value, json};

use super::pictures::{size, svg_of};
use super::spans::words;
use super::{Result, column, faults, figures, registry};

/// Returns rows of two points, each with a position in the first panel and one in the second.
fn points() -> Value {
    json!([
        { "x": 0.0, "y": 0.0, "t": 0.0, "s": 100.0, "kind": "a" },
        { "x": 0.5, "y": 1.0, "t": 50.0, "s": 300.0, "kind": "b" },
    ])
}

/// Returns a panel of the layer `mark` of `x` over `y`, with `more` put in the layer.
fn panel(
    mark: &str,
    (x, y): (&str, &str),
    more: Value,
) -> Value {
    let mut layer = json!({ "mark": mark, "x": column(x), "y": column(y) });
    if let (Some(layer), Some(more)) = (layer.as_object_mut(), more.as_object()) {
        layer.extend(more.clone());
    }
    json!({ "layers": [layer] })
}

/// Returns the args of one figure of all rows, of `panels`, with `more` put in them.
fn grid(
    panels: Value,
    more: Value,
) -> Value {
    let mut args =
        json!({ "figures": { "by": [] }, "panels": panels, "width": 500, "height": 400 });
    if let (Some(args), Some(more)) = (args.as_object_mut(), more.as_object()) {
        args.extend(more.clone());
    }
    args
}

/// Returns the first figure of `args` over the points, checked clean, and its size.
fn drawn(args: &Value) -> Result<(Figure<'static>, Size)> {
    let size = size(args)?;
    let figure = figures(points(), args.clone())?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    assert_eq!(figure.check(size), []);
    Ok((figure, size))
}

/// Returns the plot area of each panel of `figure` at `size`, in the order the panels were made.
fn areas(
    figure: &Figure<'static>,
    size: Size,
) -> Vec<Rect> {
    let mut cache = Cache::default();
    figure
        .resolve(size, &mut cache, &Held::default(), Target::Vector)
        .get_plot_areas()
        .to_vec()
}

#[test]
fn each_panel_fits_its_own_axes_and_labels_them_with_its_own_columns() -> Result {
    let args = grid(
        json!([
            [panel(
                "line",
                ("x", "y"),
                json!({})
            )],
            [panel(
                "dots",
                ("t", "s"),
                json!({})
            )]
        ]),
        json!({}),
    );
    let (figure, size) = drawn(&args)?;
    let svg = svg_of(&figure, size)?;
    let words = words(&svg);
    for word in [
        "0.4", "40", "0.8", "300", "x", "y", "t", "s",
    ] {
        assert!(words.contains(&word), "{word} is not in {words:?}");
    }
    Ok(())
}

#[test]
fn height_ratios_and_width_ratios_split_the_plot_areas_as_matplotlib_does() -> Result {
    let one = panel("line", ("x", "y"), json!({}));
    let args = grid(
        json!([[one, one], [one, one]]),
        json!({ "height_ratios": [3, 1], "width_ratios": [4, 1] }),
    );
    let (figure, size) = drawn(&args)?;
    let [
        top_left,
        top_right,
        bottom_left,
        _,
    ] = areas(&figure, size)[..]
    else {
        return Err("not four panels".into());
    };
    assert!((top_left.height() / bottom_left.height() - 3.0).abs() < 1e-6);
    assert!((top_left.width() / top_right.width() - 4.0).abs() < 1e-6);
    Ok(())
}

#[test]
fn a_hue_in_two_panels_has_one_colour_a_value_and_one_legend() -> Result {
    let hue = json!({ "hue": column("kind") });
    let args = grid(
        json!([[
            panel("dots", ("x", "y"), hue.clone()),
            panel("dots", ("t", "s"), hue)
        ]]),
        json!({}),
    );
    let (figure, size) = drawn(&args)?;
    let svg = svg_of(&figure, size)?;
    let words = words(&svg);
    for word in ["kind", "a", "b"] {
        let count = words
            .iter()
            .filter(|found| **found == word)
            .count();
        assert_eq!(count, 1, "{word}");
    }
    let orange = svg
        .matches("#ff7f0e")
        .count();
    assert_eq!(orange, 3);
    Ok(())
}

#[test]
fn an_inset_legend_sits_in_the_first_panel_that_draws_its_hue() -> Result {
    let args = grid(
        json!([
            [panel(
                "line",
                ("x", "y"),
                json!({})
            )],
            [panel(
                "dots",
                ("t", "s"),
                json!({ "hue": column("kind") })
            )],
        ]),
        json!({ "legend": "top_left" }),
    );
    let (figure, size) = drawn(&args)?;
    let svg = svg_of(&figure, size)?;
    let (before, _) = svg
        .split_once("'>kind</text>")
        .ok_or("no legend")?;
    let (_, matrix) = before
        .rsplit_once("matrix(1 0 0 1 ")
        .ok_or("no place")?;
    let y: f64 = matrix
        .split([' ', ')'])
        .nth(1)
        .ok_or("no y")?
        .parse()?;
    let [first, second] = areas(&figure, size)[..] else {
        return Err("not two panels".into());
    };
    assert!(!(first.y0..first.y1).contains(&y) && (second.y0..second.y1).contains(&y));
    Ok(())
}

#[test]
fn a_hole_at_a_channel_of_a_panel_takes_the_schema_of_a_polars_expression() -> Result {
    let registry = registry();
    let schema = registry
        .schema("plot")
        .ok_or("no plot")?;
    let at = Pointer::from("/panels/0/0/layers/0/y");
    let y = field(registry.defs(), schema, &at).ok_or("no field")?;
    assert_eq!(y["$ref"], "#/$defs/Expr");
    Ok(())
}

#[test]
fn each_refusal_of_panels_is_at_its_field() -> Result {
    let line = panel("line", ("x", "y"), json!({}));
    let two = json!([[line], [line]]);
    let cases = [
        (
            json!({ "layers": line["layers"] }),
            "/layers",
            "each of the `panels` has its own `layers`, `x_axis` and `y_axis`",
        ),
        (
            json!({ "y_axis": { "label": "speed" } }),
            "/y_axis",
            "each of the `panels` has its own `layers`, `x_axis` and `y_axis`",
        ),
        (
            json!({ "facet_rows": column("kind") }),
            "/facet_rows",
            "a facet goes with no `panels` yet: `figures` by a key draws a figure a value",
        ),
        (
            json!({ "panels": [[line, line], [line]] }),
            "/panels/1",
            "a row has a cell for each of the 2 columns: `null` leaves one empty",
        ),
        (
            json!({ "height_ratios": [3, 1, 1] }),
            "/height_ratios",
            "the panels have 2 rows, and this 3 ratios",
        ),
        (
            json!({ "width_ratios": [0] }),
            "/width_ratios/0",
            "a ratio is more than 0, not 0",
        ),
        (
            json!({ "panels": [[line], [{ "layers": [] }]] }),
            "/panels/1/0/layers",
            "a panel has a layer or more",
        ),
        (
            json!({ "panels": [[line], [{ "layers": line["layers"], "x_axis": { "limits": [2, 1] } }]] }),
            "/panels/1/0/x_axis/limits",
            "limits rise from the first to the second, not 2 to 1",
        ),
        (
            json!({ "panels": [[line], [panel("line", ("x", "kind"), json!({}))]] }),
            "/panels/1/0/layers/0/y",
            "a position is a number",
        ),
        (
            json!({ "panels": [[line], [{ "layers": line["layers"], "facet": column("kind") }]] }),
            "/panels/1/0/facet",
            "there is no field `facet`",
        ),
    ];
    for (more, at, why) in cases {
        let found = faults(points(), grid(two.clone(), more))?;
        let [(_, Some(found_at), found_why)] = found.as_slice() else {
            return Err(format!("{at}: not one fault at a field: {found:?}").into());
        };
        assert_eq!((found_at.as_str(), found_why.as_str()), (at, why));
    }
    let alone = json!({ "figures": "row", "layers": line["layers"], "width_ratios": [1] });
    let found = faults(points(), alone)?;
    let at = Some(Pointer::from("/width_ratios"));
    let why = "ratios go with `panels`".to_owned();
    assert_eq!(found, [(Stage::Args, at, why)]);
    Ok(())
}
