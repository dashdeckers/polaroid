//! The figures drawn of the example rows, read through rustd3's own readers.

use rustd3_figure::kurbo::Size;
use serde_json::json;

use super::examples::{peak, scatter, trips};
use super::{Result, column, figures};

#[test]
fn every_example_figure_fits_its_size_with_nothing_that_reads_badly() -> Result {
    for (rows, args) in [peak(), trips(), scatter()] {
        let size = Size::new(
            args["width"]
                .as_f64()
                .ok_or("no width")?,
            args["height"]
                .as_f64()
                .ok_or("no height")?,
        );
        for figure in figures(rows.clone(), args.clone())? {
            assert_eq!(figure.check(size), []);
        }
    }
    Ok(())
}

#[test]
fn a_figure_for_each_group_in_the_order_they_come_has_its_title() -> Result {
    let (rows, args) = peak();
    let titles: Vec<String> = figures(rows, args)?
        .iter()
        .filter_map(|figure| {
            figure
                .get_title()
                .map(|title| title.plain())
        })
        .collect();
    assert_eq!(
        titles,
        [
            "case a: the peak at order 7.5",
            "case b: the peak at order 7.5"
        ]
    );
    Ok(())
}

#[test]
fn a_point_says_its_tip_channels_under_the_cursor() -> Result {
    let (rows, args) = peak();
    let first = figures(rows, args)?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    let said = first.tip(0, 1, 40);
    assert_eq!(said, [("curve".to_owned(), "damaged wheel".to_owned())]);
    Ok(())
}

#[test]
fn a_value_keeps_its_colour_in_a_figure_that_lacks_the_values_before_it() -> Result {
    let rows = json!([
        { "case": "a", "curve": "left", "x": [0.0, 1.0], "y": [1.0, 2.0] },
        { "case": "a", "curve": "right", "x": [0.0, 1.0], "y": [2.0, 1.0] },
        { "case": "b", "curve": "right", "x": [0.0, 1.0], "y": [0.5, 0.5] },
    ]);
    let args = json!({
        "figures": { "by": [column("case")] },
        "layers": [{ "mark": "line", "x": column("x"), "y": column("y"), "colour": column("curve") }],
        "format": "svg",
    });
    let pictures = super::rows(rows, args, true)?;
    let svg = pictures
        .column("plot")?
        .binary()?
        .get(1)
        .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
        .ok_or("no picture")?;
    assert!(svg.contains("#ff7f0e"), "the second colour of tab10");
    assert!(!svg.contains("#1f77b4"), "the first colour of tab10");
    Ok(())
}
