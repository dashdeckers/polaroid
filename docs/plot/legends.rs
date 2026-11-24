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
