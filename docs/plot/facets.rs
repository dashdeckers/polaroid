//! The panels of a figure: one for each value of `facet`, a row of them for each of `facet_rows`.

use polaroid_core::Stage;
use serde_json::{Value, json};

use super::examples::speeds;
use super::{Result, column, faults, figures, set};

/// Returns a row per wheel, case and point, with wheel `RR` missing from the case `cold`.
fn wheels() -> Value {
    let mut rows = Vec::new();
    for case in ["warm", "cold"] {
        for wheel in ["FL", "FR", "RR"] {
            if (case, wheel) == ("cold", "RR") {
                continue;
            }
            for point in 0..3 {
                rows.push(json!({ "case": case, "wheel": wheel, "x": point, "y": point * 2 }));
            }
        }
    }
    json!(rows)
}

/// Returns the args of dots of x and y, a figure of all rows, with the facets of `facets`.
fn dots(facets: Value) -> Value {
    let mut args = json!({
        "figures": { "by": [] },
        "layers": [{ "mark": "dots", "x": column("x"), "y": column("y") }],
    });
    if let (Some(args), Some(facets)) = (args.as_object_mut(), facets.as_object()) {
        args.extend(facets.clone());
    }
    args
}

#[test]
fn a_facet_draws_a_panel_for_each_value_side_by_side() -> Result {
    let drawn = figures(wheels(), dots(json!({ "facet": column("wheel") })))?;
    let extents: Vec<(usize, usize)> = drawn
        .iter()
        .map(|figure| figure.get_extent())
        .collect();
    assert_eq!(extents, [(1, 3)]);
    Ok(())
}

#[test]
fn facet_rows_draws_a_row_of_panels_for_each_value() -> Result {
    let facets = json!({ "facet": column("wheel"), "facet_rows": column("case") });
    let drawn = figures(wheels(), dots(facets))?;
    let extents: Vec<(usize, usize)> = drawn
        .iter()
        .map(|figure| figure.get_extent())
        .collect();
    assert_eq!(extents, [(2, 3)]);
    Ok(())
}

#[test]
fn a_value_missing_from_a_figure_leaves_its_panel_in_place_and_empty() -> Result {
    let mut args = dots(json!({ "facet": column("wheel") }));
    args["figures"] = json!({ "by": [column("case")] });
    set(&mut args, "/layers/0", "tip", json!([column("wheel")]))?;
    let drawn = figures(wheels(), args)?;
    let cold = drawn
        .get(1)
        .ok_or("no second figure")?;
    assert_eq!(cold.get_extent(), (1, 3));
    assert_eq!(cold.tip(1, 0, 0), [("wheel".to_owned(), "FR".to_owned())]);
    assert_eq!(cold.tip(2, 0, 0), []);
    Ok(())
}

#[test]
fn on_long_rows_a_line_runs_for_each_colour_in_each_panel_with_no_group_by_above() -> Result {
    let (rows, args) = speeds();
    let drawn = figures(rows, args)?;
    let figure = drawn
        .first()
        .ok_or("no figure")?;
    let said = |panel, mark| figure.tip(panel, mark, 0);
    let pair = |case: &str, method: &str| {
        vec![
            ("case".to_owned(), case.to_owned()),
            ("method".to_owned(), method.to_owned()),
        ]
    };
    assert_eq!(said(1, 0), pair("braking", "untouched"));
    assert_eq!(said(1, 1), pair("braking", "new method"));
    assert_eq!(said(2, 1), pair("accelerating", "new method"));
    assert_eq!(said(2, 2), []);
    Ok(())
}

#[test]
fn a_facet_deeper_than_every_layer_is_refused_at_the_facet() -> Result {
    let rows = json!([{ "x": 1, "y": 2, "wheels": ["FL", "FR"] }]);
    let args = json!({
        "figures": "row",
        "facet": column("wheels"),
        "layers": [{ "mark": "dots", "x": column("x"), "y": column("y") }],
    });
    let refused = (
        Stage::Plan,
        Some("/facet".into()),
        "this is deeper than the positions of every layer, so no mark is in one panel".to_owned(),
    );
    assert_eq!(faults(rows, args)?, [refused]);
    Ok(())
}

#[test]
fn a_facet_of_other_lengths_than_a_layer_is_refused_at_the_facet_as_it_draws() -> Result {
    let kept = json!({ "Filter": { "input": column("wheel"), "by": { "BinaryExpr": {
        "left": column("x"), "op": "Gt", "right": { "Literal": { "Dyn": { "Int": 0 } } } } } } });
    let mut args = dots(json!({ "facet": { "Alias": [kept, "kept"] } }));
    args["figures"] = json!({ "by": [column("case")] });
    let refused = figures(wheels(), args).err();
    let why = refused.map(|refused| refused.to_string());
    assert_eq!(
        why.as_deref(),
        Some("this has lists of other lengths than `/layers/0/x`")
    );
    Ok(())
}
