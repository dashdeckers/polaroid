//! Sharing between panels: one scale for every panel, each row or each column of the grid.

use serde_json::{Value, json};

use super::share::{self, points as facets, read};
use super::{Result, column, faults, set, with};

/// Returns rows of three points, each at a small and at a large number.
fn points() -> Value {
    json!([
        { "small": 0.0, "large": 0.0 },
        { "small": 0.5, "large": 50.0 },
        { "small": 1.0, "large": 100.0 },
    ])
}

/// Returns a panel of dots of `x` over `y`.
fn dots(
    x: &str,
    y: &str,
) -> Value {
    json!({ "layers": [{ "mark": "dots", "x": column(x), "y": column(y) }] })
}

/// Returns the args of a grid of the small and the large, the large down and across, with `more`.
fn crossed(more: Value) -> Value {
    let panels = json!([
        [
            dots("small", "small"),
            dots("small", "large")
        ],
        [
            dots("large", "small"),
            dots("large", "large")
        ],
    ]);
    grid(panels, more)
}

/// Returns the args of one figure of the panels `grid`, with `more`.
fn grid(
    grid: Value,
    more: Value,
) -> Value {
    let args = json!({ "figures": { "by": [] }, "panels": grid, "width": 600, "height": 500 });
    with(args, more)
}

#[test]
fn col_and_row_share_a_scale_for_each_column_or_row_and_an_inner_axis_leaves_out_its_ticks()
-> Result {
    let (small, large) = ("0.0 0.5 1.0 small", "0 50 100 large");
    let (small_y, large_y) = ("0.0 0.2 0.4 0.6 0.8 1.0 small", "0 20 40 60 80 100");
    let left_out = format!(
        "{small} {small_y} {small} {large_y} large {large} {small_y} {large} {large_y} large"
    );
    let col = format!("{small_y} {large_y} large {large} {small_y} {large} {large_y} large");
    let row = format!("{small} {large_y} small {small} {large} {large_y} small {large}");
    for (more, expected) in [
        (json!({}), left_out),
        (json!({ "sharex": "col" }), col),
        (json!({ "sharey": "row" }), row),
    ] {
        assert_eq!(read(points(), crossed(more))?, expected);
    }
    Ok(())
}

#[test]
fn true_shares_one_scale_fitted_over_every_panel_whichever_comes_first() -> Result {
    let y = "0.0 0.2 0.4 0.6 0.8 1.0 small";
    for (first, then) in [
        ("small", "large"),
        ("large", "small"),
    ] {
        let panels = json!([[
            dots(first, "small"),
            dots(then, "small")
        ]]);
        let expected = format!("0 50 100 {first} {y} 0 50 100 {then} {y}");
        let args = grid(panels, json!({ "sharex": true, "height": 300 }));
        assert_eq!(read(points(), args)?, expected);
    }
    Ok(())
}

#[test]
fn a_written_label_on_an_inner_shared_axis_is_drawn_and_a_taken_one_left_out() -> Result {
    let mut top = dots("small", "small");
    let mut bottom = dots("large", "small");
    let y = "0.0 0.2 0.4 0.6 0.8 1.0 small";
    let taken = read(
        points(),
        grid(json!([[top], [bottom]]), json!({ "sharex": true })),
    )?;
    assert_eq!(taken, format!("{y} 0 20 40 60 80 100 large {y}"));
    set(&mut top, "", "x_axis", json!({ "label": "upper" }))?;
    set(&mut bottom, "", "x_axis", json!({ "label": "lower" }))?;
    let written = read(
        points(),
        grid(json!([[top], [bottom]]), json!({ "sharex": true })),
    )?;
    assert_eq!(written, format!("upper {y} 0 20 40 60 80 100 lower {y}"));
    Ok(())
}

#[test]
fn a_shared_robust_or_log_scale_is_fitted_over_the_rows_of_both_panels_by_its_rule() -> Result {
    let rows: Vec<Value> = (0..50)
        .map(|i| {
            let i = f64::from(i);
            let huge = if i == 49.0 { 1e6 } else { i + 1.0 };
            json!({ "small": i / 49.0, "huge": huge, "large": i * 2.0 + 0.5 })
        })
        .collect();
    let x = "0.0 0.5 1.0 small";
    for (axis, other, y) in [
        (json!({ "fit": "robust" }), "huge", "0 10 20 30 40 50"),
        (json!({ "scale": "log" }), "large", "100m 1 10 100"),
    ] {
        let more = json!({ "y_axis": axis });
        let panels = json!([[
            with(dots("small", "small"), more.clone()),
            with(dots("small", other), more)
        ]]);
        let args = grid(panels, json!({ "sharey": true, "height": 300 }));
        assert_eq!(read(json!(rows), args)?, format!("{x} {y} small {x}"));
    }
    Ok(())
}

#[test]
fn row_and_col_share_a_scale_for_each_row_or_column_of_facets() -> Result {
    let rows = facets(&[
        ("one", "a", 1.0),
        ("one", "b", 100.0),
        ("two", "a", 10.0),
        ("two", "b", 1000.0),
    ]);
    let (titles, one, two) = ("panel = a panel = b row = one", "row = two", "0 500 1000");
    let tall = "0 200 400 600 800 1000";
    let cases = [
        (
            json!({ "sharey": "row" }),
            format!("0 20 40 60 80 100 {titles} {two} x {tall} y {two} {one}"),
        ),
        (
            json!({ "sharex": "col" }),
            format!("{tall} y {titles} 0 5 10 x {tall} {two} {one}"),
        ),
    ];
    for (more, expected) in cases {
        let args = with(
            share::dots(json!({ "facet_rows": column("row"), "height": 500 })),
            more,
        );
        assert_eq!(read(rows.clone(), args)?, expected);
    }
    Ok(())
}

#[test]
fn panels_that_share_a_scale_and_differ_on_it_are_refused_at_the_later_axis() -> Result {
    let why =
        "panels sharing a scale agree on `scale`, `limits` and `fit`, as at /panels/0/0/x_axis";
    for axis in [
        json!({ "scale": "log" }),
        json!({ "limits": [0, 2] }),
        json!({ "fit": "robust" }),
    ] {
        let mut other = dots("small", "large");
        set(&mut other, "", "x_axis", axis)?;
        let panels = json!([
            [dots("small", "small")],
            [other]
        ]);
        let found = faults(points(), grid(panels.clone(), json!({ "sharex": "col" })))?;
        let [(_, Some(at), found_why)] = found.as_slice() else {
            return Err(format!("not one fault at a field: {found:?}").into());
        };
        assert_eq!(
            (at.as_str(), found_why.as_str()),
            ("/panels/1/0/x_axis", why)
        );
        read(points(), grid(panels, json!({ "sharex": "row" })))?;
    }
    Ok(())
}

#[test]
fn a_null_cell_a_lone_panel_and_a_grid_of_one_draw_clean_under_every_sharing() -> Result {
    let grids = [
        json!([
            [dots("small", "small"), null],
            [
                dots("large", "large"),
                dots("small", "large")
            ]
        ]),
        json!([
            [dots("small", "small")],
            [null]
        ]),
        json!([[dots("small", "small")]]),
    ];
    for panels in grids {
        for share in [
            json!(true),
            json!(false),
            json!("row"),
            json!("col"),
        ] {
            let more = json!({ "sharex": share, "sharey": share });
            read(points(), grid(panels.clone(), more))?;
        }
    }
    Ok(())
}
