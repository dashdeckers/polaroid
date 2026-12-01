//! A rect over the whole height or width, a rule from one end to another, and opacity beside a hue.

use serde_json::{Value, json};

use super::pictures::{size, svg_of};
use super::{Result, column, figures};

/// Returns the SVG of a line of `x` over `y` and the layer `more`, a figure of all rows.
fn drawn(more: Option<Value>) -> Result<String> {
    let rows = json!([
        { "x": 0.0, "y": 1.0, "kind": "a" },
        { "x": 1.0, "y": 3.0, "kind": "a" },
        { "x": 2.0, "y": 2.0, "kind": "b" },
    ]);
    let mut layers = vec![json!({ "mark": "line", "x": column("x"), "y": column("y") })];
    layers.extend(more);
    let args = json!({ "figures": { "by": [] }, "layers": layers, "format": "svg", "width": 400, "height": 300 });
    let figures = figures(rows, args.clone())?;
    let figure = figures
        .first()
        .ok_or("no figure")?;
    assert_eq!(figure.check(size(&args)?), []);
    svg_of(figure, size(&args)?)
}

/// Returns the words of the SVG, its tick labels among them, in order.
pub(crate) fn words(svg: &str) -> Vec<&str> {
    svg.split("</text>")
        .filter_map(|text| {
            text.rsplit_once('>')
                .map(|(_, word)| word)
        })
        .filter(|word| !word.contains('<'))
        .collect()
}

/// Returns a Polars literal of `number`, named `name`.
pub(crate) fn at(
    number: f64,
    name: &str,
) -> Value {
    json!({ "Alias": [{ "Literal": { "Dyn": { "Float": number } } }, name] })
}

#[test]
fn a_rect_without_y_spans_the_whole_height_and_enters_only_the_fitting_of_x() -> Result {
    let alone = drawn(None)?;
    let band =
        json!({ "mark": "rect", "x": at(5.0, "from"), "x2": at(6.0, "to"), "colour": "teal" });
    let banded = drawn(Some(band))?;
    let ticks = |svg: &str, axis: &[&str]| {
        words(svg)
            .iter()
            .any(|word| axis.contains(word))
    };
    assert!(!ticks(&alone, &["5", "6"]) && ticks(&banded, &["5", "6"]));
    let across = json!({ "mark": "rect", "y": at(1.5, "from"), "y2": at(2.5, "to") });
    assert_eq!(words(&drawn(Some(across))?), words(&alone));
    Ok(())
}

#[test]
fn a_rule_from_x_to_x2_runs_along_part_of_the_plot_and_its_ends_enter_the_fitting_of_x() -> Result {
    let alone = drawn(None)?;
    let across = json!({ "mark": "rule_y", "y": at(2.0, "level") });
    assert_eq!(words(&drawn(Some(across))?), words(&alone));
    let part = json!({ "mark": "rule_y", "y": at(2.0, "level"), "x": at(1.0, "from"), "x2": at(10.0, "to") });
    let words_of_part = drawn(Some(part))?;
    assert!(words(&words_of_part).contains(&"10") && !words(&alone).contains(&"10"));
    Ok(())
}

#[test]
fn an_opacity_beside_a_hue_fades_the_marks_and_the_legend_repeats_it() -> Result {
    let faded = json!({ "mark": "line", "x": column("x"), "y": column("y"), "hue": column("kind"), "opacity": 0.4 });
    let svg = drawn(Some(faded))?;
    let opaque = drawn(Some(
        json!({ "mark": "line", "x": column("x"), "y": column("y"), "hue": column("kind") }),
    ))?;
    let count = |svg: &str| {
        svg.matches("opacity='0.4'")
            .count()
    };
    assert_eq!((count(&opaque), count(&svg)), (0, 4));
    Ok(())
}
