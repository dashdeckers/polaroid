//! The legend of a `hue`: the values its figure draws, in the colours of the whole frame.

use serde_json::json;

use super::pictures::{size, svg_of};
use super::spans::words;
use super::{Result, column, figures};

#[test]
fn a_legend_lists_the_values_its_figure_draws_in_the_colours_of_the_whole_frame() -> Result {
    let rows = json!([
        { "figure": "one", "kind": "a", "x": 0.0, "y": 1.0 },
        { "figure": "one", "kind": "b", "x": 1.0, "y": 2.0 },
        { "figure": "one", "kind": "c", "x": 2.0, "y": null },
        { "figure": "two", "kind": "b", "x": 0.0, "y": 3.0 },
    ]);
    let args = json!({
        "figures": { "by": [column("figure")] },
        "layers": [{ "mark": "dots", "x": column("x"), "y": column("y"), "hue": column("kind") }],
        "legend": "right", "width": 400, "height": 300,
    });
    let size = size(&args)?;
    let drawn = figures(rows, args)?;
    let [one, two] = &drawn[..] else {
        return Err("not two figures".into());
    };
    let (one, two) = (svg_of(one, size)?, svg_of(two, size)?);
    let listed = |svg: &str| -> Vec<String> {
        words(svg)
            .into_iter()
            .filter(|word| ["a", "b", "c"].contains(word))
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(
        (listed(&one), listed(&two)),
        (vec!["a".into(), "b".into()], vec!["b".into()])
    );
    assert!(two.contains("#ff7f0e") && !two.contains("#1f77b4"));
    Ok(())
}

/// Returns the words of the first figure of dots of x over y by `kind` over `rows`, as `legend`.
fn legend_words(
    rows: serde_json::Value,
    legend: &str,
) -> Result<Vec<String>> {
    let args = json!({
        "figures": { "by": [] },
        "layers": [{ "mark": "dots", "x": column("x"), "y": column("y"), "hue": column("kind") }],
        "legend": legend, "width": 400, "height": 300,
    });
    let size = size(&args)?;
    let drawn = figures(rows, args)?;
    let figure = drawn
        .first()
        .ok_or("no figure")?;
    Ok(words(&svg_of(figure, size)?)
        .into_iter()
        .map(str::to_owned)
        .collect())
}

#[test]
fn under_auto_a_figure_that_draws_one_of_several_values_keeps_its_legend() -> Result {
    let rows = json!([
        { "kind": "a", "x": 0.0, "y": null },
        { "kind": "b", "x": 1.0, "y": 2.0 },
    ]);
    let words = legend_words(rows, "auto")?;
    assert!(words.contains(&"kind".to_owned()) && words.contains(&"b".to_owned()));
    assert!(!words.contains(&"a".to_owned()));
    Ok(())
}

#[test]
fn a_legend_with_nothing_drawn_is_left_out() -> Result {
    let rows = json!([
        { "kind": "a", "x": 0.0, "y": null },
        { "kind": "b", "x": null, "y": 1.0 },
    ]);
    assert!(!legend_words(rows, "right")?.contains(&"kind".to_owned()));
    Ok(())
}
