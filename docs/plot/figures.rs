//! The figures drawn of the example rows, read through rustd3's own readers.

use serde_json::json;

use super::examples::{heat, peak, scatter, speeds, trips};
use super::pictures::{size, svg_of};
use super::{Result, column, figures, first};

#[test]
fn every_example_figure_fits_its_size_with_nothing_that_reads_badly() -> Result {
    for (rows, args) in [
        peak(),
        trips(),
        scatter(),
        speeds(),
        heat(),
    ] {
        let size = size(&args)?;
        for figure in figures(rows.clone(), args.clone())? {
            assert_eq!(figure.check(size), []);
        }
    }
    Ok(())
}

#[test]
fn a_figure_for_each_group_in_the_order_they_first_come_not_sorted_has_its_title() -> Result {
    let rows = json!([
        { "case": "b", "name": "case b", "x": 1.0 },
        { "case": "a", "name": "case a", "x": 2.0 },
        { "case": "b", "name": "case b", "x": 3.0 },
    ]);
    let args = json!({
        "figures": { "by": [column("case")] },
        "title": first("name"),
        "layers": [{ "mark": "rule_x", "x": column("x") }],
    });
    let titles: Vec<String> = figures(rows, args)?
        .iter()
        .filter_map(|figure| {
            figure
                .get_title()
                .map(|title| title.plain())
        })
        .collect();
    assert_eq!(titles, ["case b", "case a"]);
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
        "format": "svg", "width": 400, "height": 300,
    });
    let pictures = super::rows(rows.clone(), args.clone(), true)?;
    let svg = pictures
        .column("plot")?
        .binary()?
        .get(1)
        .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
        .ok_or("no picture")?;
    let drawn = figures(rows, args.clone())?;
    let second = drawn
        .get(1)
        .ok_or("no second figure")?;
    let again = svg_of(second, size(&args)?)?;
    for svg in [svg, again] {
        assert!(svg.contains("#ff7f0e"), "the second colour of tab10");
        assert!(!svg.contains("#1f77b4"), "the first colour of tab10");
    }
    Ok(())
}
