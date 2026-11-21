//! A figure of panels, each with its own layers and axes, in rows split by ratios.

use polaroid_core::Pointer;
use polaroid_core::schema::field;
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

/// Returns the object `value` with the fields of `more` put in it.
fn with(
    mut value: Value,
    more: Value,
) -> Value {
    if let (Some(value), Some(more)) = (value.as_object_mut(), more.as_object()) {
        value.extend(more.clone());
    }
    value
}

/// Returns a panel of the layer `mark` of `x` over `y`, with `more` put in the layer.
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
    let (line, dots) = (
        panel("line", ("x", "y"), json!({})),
        panel("dots", ("t", "s"), json!({})),
    );
    let (figure, size) = drawn(&grid(json!([[line], [dots]]), json!({})))?;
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
fn two_panels_with_equal_axis_titles_each_draw_their_own() -> Result {
    let (line, dots) = (
        panel("line", ("x", "y"), json!({})),
        panel("dots", ("x", "y"), json!({})),
    );
    let (figure, size) = drawn(&grid(json!([[line], [dots]]), json!({})))?;
    let svg = svg_of(&figure, size)?;
    let words = words(&svg);
    for title in ["x", "y"] {
        let count = words
            .iter()
            .filter(|word| **word == title)
            .count();
        assert_eq!(count, 2, "{title}");
    }
    Ok(())
}

#[test]
fn height_ratios_and_width_ratios_split_the_plot_areas_as_matplotlib_does() -> Result {
    let one = panel("line", ("x", "y"), json!({}));
    let ratios = json!({ "height_ratios": [3, 1], "width_ratios": [4, 1] });
    let (figure, size) = drawn(&grid(json!([[one, one], [one, one]]), ratios))?;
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
fn a_null_leaves_its_cell_empty_and_keeps_its_share_of_the_grid() -> Result {
    let one = panel("line", ("x", "y"), json!({}));
    let (figure, size) = drawn(&grid(json!([[one, null], [null, null]]), json!({})))?;
    let [only] = areas(&figure, size)[..] else {
        return Err("not one panel".into());
    };
    assert!(only.width() < size.width / 2.0 && only.height() < size.height / 2.0);
    Ok(())
}

#[test]
fn one_panel_in_panels_draws_as_the_top_level_layers_do() -> Result {
    let one = panel("line", ("x", "y"), json!({ "hue": column("kind") }));
    let (grid_of_one, size) = drawn(&grid(json!([[one]]), json!({})))?;
    let top = grid(json!([]), json!({ "layers": one["layers"] }));
    let (top_level, _) = drawn(&top)?;
    assert_eq!(svg_of(&grid_of_one, size)?, svg_of(&top_level, size)?);
    Ok(())
}

#[test]
fn a_hue_in_two_panels_has_one_colour_a_value_and_one_legend() -> Result {
    let hue = json!({ "hue": column("kind") });
    let (left, right) = (
        panel("dots", ("x", "y"), hue.clone()),
        panel("dots", ("t", "s"), hue),
    );
    let (figure, size) = drawn(&grid(json!([[left, right]]), json!({})))?;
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
fn an_inset_legend_sits_in_the_first_panel_whose_layers_have_its_hue() -> Result {
    let hue = json!({ "hue": column("kind") });
    let (line, middle, last) = (
        panel("line", ("x", "y"), json!({})),
        panel("dots", ("t", "s"), hue.clone()),
        panel("dots", ("x", "y"), hue),
    );
    let rows = json!([[line], [middle], [last]]);
    let (figure, size) = drawn(&grid(rows, json!({ "legend": "top_left", "height": 600 })))?;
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
    let [_, second, _] = areas(&figure, size)[..] else {
        return Err("not three panels".into());
    };
    assert!((second.y0..second.y1).contains(&y));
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
    assert_eq!(y["anyOf"][0]["$ref"], "#/$defs/Expr");
    Ok(())
}

#[test]
fn each_refusal_of_panels_is_at_its_field() -> Result {
    let line = panel("line", ("x", "y"), json!({}));
    let layers = &line["layers"];
    let own = "each of the `panels` has its own `layers`, `x_axis` and `y_axis`";
    let facet = "a facet goes with no `panels` yet: `figures` by a key draws a figure a value";
    let share = "sharing between panels comes later: each of the `panels` has its own axes";
    let cases = [
        (json!({ "layers": layers }), "/layers", own),
        (json!({ "x_axis": { "scale": "log" } }), "/x_axis", own),
        (json!({ "y_axis": { "label": "speed" } }), "/y_axis", own),
        (json!({ "facet": column("kind") }), "/facet", facet),
        (
            json!({ "facet_rows": column("kind") }),
            "/facet_rows",
            facet,
        ),
        (json!({ "sharex": false }), "/sharex", share),
        (json!({ "sharey": true }), "/sharey", share),
        (
            json!({ "panels": [[line, line], [line]] }),
            "/panels/1",
            "a row has a cell for each of the 2 columns: `null` leaves one empty",
        ),
        (
            json!({ "panels": [[null], [null]] }),
            "/panels",
            "a plot has a panel or more: `null` leaves a cell empty",
        ),
        (
            json!({ "panels": [], "layers": layers, "width_ratios": [1] }),
            "/width_ratios",
            "ratios go with `panels`",
        ),
        (
            json!({ "height_ratios": [3, 1, 1] }),
            "/height_ratios",
            "one ratio a row of `panels`, which has 2; this has 3",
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
            json!({ "panels": [[line], [{ "layers": layers, "x_axis": { "limits": [2, 1] } }]] }),
            "/panels/1/0/x_axis/limits",
            "limits rise from the first to the second, not 2 to 1",
        ),
        (
            json!({ "panels": [[line], [panel("line", ("x", "kind"), json!({}))]] }),
            "/panels/1/0/layers/0/y",
            "a position is a number",
        ),
        (
            json!({ "panels": [[line], [{ "layers": layers, "facet": column("kind") }]] }),
            "/panels/1/0/facet",
            "there is no field `facet`",
        ),
    ];
    for (more, at, why) in cases {
        let found = faults(points(), grid(json!([[line], [line]]), more))?;
        let [(_, Some(found_at), found_why)] = found.as_slice() else {
            return Err(format!("{at}: not one fault at a field: {found:?}").into());
        };
        assert_eq!((found_at.as_str(), found_why.as_str()), (at, why));
    }
    Ok(())
}
