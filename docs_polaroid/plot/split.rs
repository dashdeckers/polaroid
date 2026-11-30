//! A facet in a panel: it splits the panel's column or row, and the others there are drawn across.

use polaroid_core::Pointer;
use polaroid_core::schema::field;
use serde_json::{Value, json};
use zink_list::kurbo::Rect;

use super::panels::areas;
use super::pictures::{picture, size};
use super::share::{dots, points};
use super::spans::words;
use super::{Result, column, faults, figures, registry, set, with};

/// Returns two points of each of three kinds, each a tone, an x and y, and a t and s.
fn kinds() -> Value {
    let mut rows = Vec::new();
    for (i, kind) in ["a", "b", "c"]
        .into_iter()
        .enumerate()
    {
        for (step, tone) in [(0.0, "low"), (1.0, "high")] {
            let at = step + i as f64;
            rows.push(json!({ "kind": kind, "tone": tone, "x": at, "y": at,
                              "t": at * 10.0, "s": 100.0 - at }));
        }
    }
    json!(rows)
}

/// Returns a panel of the layer `mark` of `x` over `y`, with `more` put in the panel.
fn panel(
    mark: &str,
    (x, y): (&str, &str),
    more: Value,
) -> Value {
    let layer = json!({ "mark": mark, "x": column(x), "y": column(y) });
    with(json!({ "layers": [layer] }), more)
}

/// Returns a panel of dots of x over y, a facet for each kind, with `more` put in it.
fn faceted(more: Value) -> Value {
    panel(
        "dots",
        ("x", "y"),
        with(json!({ "facet": column("kind") }), more),
    )
}

/// Returns a panel of a line of t over s.
fn plain() -> Value {
    panel("line", ("t", "s"), json!({}))
}

/// Returns the args of one figure of all rows, of `panels`, with `more` put in them.
fn grid(
    panels: Value,
    more: Value,
) -> Value {
    let args = json!({ "figures": { "by": [] }, "panels": panels, "width": 600, "height": 400 });
    with(args, more)
}

/// Returns the extent of the first figure of `args` over `rows`, checked clean, and its areas.
fn laid(
    rows: Value,
    args: &Value,
) -> Result<((usize, usize), Vec<Rect>)> {
    let size = size(args)?;
    let figure = figures(rows, args.clone())?
        .into_iter()
        .next()
        .ok_or("no figure")?;
    assert_eq!(figure.check(size), []);
    Ok((figure.get_extent(), areas(&figure, size)))
}

/// Returns whether `a` and `b` are the same to a millionth.
fn near(
    a: f64,
    b: f64,
) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn a_facet_in_a_panel_splits_its_column_and_the_panel_below_is_drawn_across_it() -> Result {
    let args = grid(
        json!([
            [faceted(json!({}))],
            [plain()]
        ]),
        json!({}),
    );
    let (extent, areas) = laid(kinds(), &args)?;
    let [a, b, c, below] = areas[..] else {
        return Err("not four panels".into());
    };
    assert_eq!(extent, (2, 3));
    assert!(a.x1 < b.x0 && b.x1 < c.x0 && c.y1 < below.y0);
    assert!(near(below.x0, a.x0) && near(below.x1, c.x1));
    Ok(())
}

#[test]
fn a_layer_of_another_panel_is_not_split_or_refused_by_a_facet() -> Result {
    let rows = json!([{ "kind": ["a", "b", "a"], "x": [0, 1, 2], "y": [0, 1, 2],
                        "t": [0, 1], "s": [1, 2] }]);
    let args = grid(
        json!([
            [faceted(json!({}))],
            [plain()]
        ]),
        json!({}),
    );
    let (extent, areas) = laid(rows, &args)?;
    assert_eq!((extent, areas.len()), ((2, 2), 3));
    Ok(())
}

#[test]
fn the_facets_of_a_panel_share_their_axes_unless_its_sharex_or_sharey_says_otherwise() -> Result {
    let rows = || {
        points(&[
            ("one", "a", 1.0),
            ("one", "b", 100.0),
        ])
    };
    let drawn = |own: Value| -> Result<(String, String)> {
        let top = dots(own.clone());
        let one = with(
            json!({ "facet": column("panel"), "layers": top["layers"] }),
            own,
        );
        let args =
            json!({ "figures": { "by": [] }, "panels": [[one]], "width": 600, "height": 300 });
        Ok((picture((rows(), args))?, picture((rows(), top))?))
    };
    let (shared, top_shared) = drawn(json!({}))?;
    let (own, top_own) = drawn(json!({ "sharey": false }))?;
    assert_eq!((&shared, &own), (&top_shared, &top_own));
    assert_ne!(shared, own);
    Ok(())
}

#[test]
fn two_panels_faceted_alike_in_one_column_line_up_facet_by_facet() -> Result {
    let mut rows = Vec::new();
    for (method, floor) in [
        ("untouched", 0.0),
        ("new method", -1.0),
    ] {
        for (case, level) in [
            ("braking", -0.5),
            ("cruising", -1.5),
            ("starting", 0.0),
        ] {
            for order in 0..5 {
                let level = level + floor - 0.2 * f64::from(order);
                rows.push(json!({ "method": method, "case": case, "order": order,
                                  "level": level, "mean": level }));
            }
        }
    }
    let rank = json!({ "Alias": [{ "Function": { "input": [column("case")], "function": {
        "Rank": { "options": { "method": "Dense", "descending": false }, "seed": null } } } },
        "rank"] });
    let method = json!({ "facet": column("method") });
    let profile = json!({ "mark": "line", "x": column("order"), "y": column("level"),
                          "series": column("case") });
    let heat = json!({ "mark": "cells", "x": column("order"), "y": rank, "hue": column("level") });
    let mean = json!({ "mark": "dots", "x": column("mean"), "y": rank });
    let panels = json!([
        [with(json!({ "layers": [profile] }), method.clone()), null],
        [with(json!({ "layers": [heat] }), method), { "layers": [mean] }],
    ]);
    let more = json!({ "sharex": "col", "sharey": "row", "height_ratios": [1, 3],
                       "width_ratios": [3, 1], "width": 900, "height": 480 });
    let (extent, areas) = laid(json!(rows), &grid(panels, more))?;
    let [
        first,
        second,
        below_first,
        below_second,
        beside,
    ] = areas[..]
    else {
        return Err("not five panels".into());
    };
    assert_eq!(extent, (2, 3));
    for (top, below) in [
        (first, below_first),
        (second, below_second),
    ] {
        assert!(near(top.x0, below.x0) && near(top.x1, below.x1));
    }
    assert!(near(beside.y0, below_first.y0) && below_second.x1 < beside.x0);
    Ok(())
}

#[test]
fn ratios_count_panels_and_a_facet_splits_its_share_evenly() -> Result {
    let args = grid(
        json!([[faceted(json!({})), plain()]]),
        json!({ "width_ratios": [3, 1] }),
    );
    let (extent, areas) = laid(kinds(), &args)?;
    let [a, b, c, beside] = areas[..] else {
        return Err("not four panels".into());
    };
    assert_eq!(extent, (1, 4));
    assert!(near(a.width(), b.width()) && near(b.width(), c.width()));
    assert!(near(a.width(), beside.width()));
    Ok(())
}

#[test]
fn facet_rows_in_a_panel_splits_its_row_and_the_panel_beside_is_drawn_down_it() -> Result {
    let down = panel("dots", ("x", "y"), json!({ "facet_rows": column("kind") }));
    let args = grid(json!([[down, plain()]]), json!({}));
    let (extent, areas) = laid(kinds(), &args)?;
    let [a, b, c, beside] = areas[..] else {
        return Err("not four panels".into());
    };
    assert_eq!(extent, (3, 2));
    assert!(a.y1 < b.y0 && b.y1 < c.y0 && a.x1 < beside.x0);
    assert!(near(beside.y0, a.y0) && near(beside.y1, c.y1));
    Ok(())
}

#[test]
fn the_facet_titles_stand_over_their_panel_and_faceted_panels_join_their_equal_axis_titles()
-> Result {
    let below = panel("line", ("x", "s"), json!({}));
    let counts = |panels: Value| -> Result<[usize; 6]> {
        let svg = picture((kinds(), grid(panels, json!({ "height": 600 }))))?;
        let words = words(&svg);
        let count = |word: &str| {
            words
                .iter()
                .filter(|found| **found == word)
                .count()
        };
        Ok([
            "kind = a", "kind = b", "kind = c", "x", "y", "s",
        ]
        .map(count))
    };
    let alone = counts(json!([[faceted(json!({}))], [below]]))?;
    let stacked = counts(json!([
        [faceted(json!({}))],
        [faceted(json!({}))]
    ]))?;
    assert_eq!((alone, stacked), ([1, 1, 1, 2, 1, 1], [2, 2, 2, 1, 1, 0]));
    Ok(())
}

#[test]
fn an_inset_legend_sits_in_the_first_facet_of_the_first_panel_with_its_hue() -> Result {
    let mut lower = faceted(json!({}));
    set(&mut lower, "/layers/0", "hue", column("tone"))?;
    let args = grid(json!([[plain()], [lower]]), json!({ "legend": "top_left" }));
    let svg = picture((kinds(), args.clone()))?;
    let (_, areas) = laid(kinds(), &args)?;
    let (before, _) = svg
        .split_once("'>tone</text>")
        .ok_or("no legend")?;
    let (_, matrix) = before
        .rsplit_once("matrix(1 0 0 1 ")
        .ok_or("no place")?;
    let mut place = matrix.split([' ', ')']);
    let (x, y): (f64, f64) = (
        place
            .next()
            .ok_or("no x")?
            .parse()?,
        place
            .next()
            .ok_or("no y")?
            .parse()?,
    );
    let [_, first, ..] = areas[..] else {
        return Err("no facet".into());
    };
    assert!((first.x0..first.x1).contains(&x) && (first.y0..first.y1).contains(&y));
    Ok(())
}

#[test]
fn a_hole_at_a_panels_facet_takes_the_schema_of_a_polars_expression() -> Result {
    let registry = registry();
    let schema = registry
        .schema("plot")
        .ok_or("no plot")?;
    let at = Pointer::from("/panels/0/0/facet");
    let facet = field(registry.defs(), schema, &at).ok_or("no field")?;
    assert_eq!(facet["anyOf"][0]["$ref"], "#/$defs/Expr");
    Ok(())
}

#[test]
fn each_refusal_of_a_facet_in_a_panel_is_at_its_field() -> Result {
    let split = faceted(json!({}));
    let cases = [
        (
            grid(json!([[split]]), json!({ "facet": column("kind") })),
            "/facet",
            "a facet goes into the panel it splits, beside its `layers`",
        ),
        (
            grid(json!([[split], [plain()]]), json!({ "sharex": true })),
            "/sharex",
            "this joins /panels/1/0, drawn across the facets of /panels/0/0: `\"row\"` in \
             `sharex`, `\"col\"` in `sharey` or `false` keeps them apart",
        ),
        (
            grid(
                json!([[
                    faceted(json!({ "sharey": false })),
                    plain()
                ]]),
                json!({ "sharey": true }),
            ),
            "/panels/0/0/sharey",
            "facets of their own scale share it with no panel: /panels/0/1",
        ),
        (
            grid(
                json!([[
                    panel("dots", ("x", "y"), json!({ "sharex": false })),
                    plain()
                ]]),
                json!({ "sharex": true }),
            ),
            "/panels/0/0/sharex",
            "`sharex` in a panel speaks of its facets, and this panel has none",
        ),
        (
            grid(
                json!([[panel(
                    "dots",
                    ("x", "y"),
                    json!({ "sharey": "row" })
                )]]),
                json!({}),
            ),
            "/panels/0/0/sharey",
            "`sharey` in a panel speaks of its facets, and this panel has none",
        ),
    ];
    for (args, at, why) in cases {
        let found = faults(kinds(), args)?;
        let [(_, Some(found_at), found_why)] = found.as_slice() else {
            return Err(format!("{at}: not one fault at a field: {found:?}").into());
        };
        assert_eq!((found_at.as_str(), found_why.as_str()), (at, why));
    }
    let deeper = json!([{ "x": 1, "y": 2, "kinds": ["a", "b"], "t": [0, 1], "s": [1, 2] }]);
    let lists = panel("dots", ("x", "y"), json!({ "facet": column("kinds") }));
    let found = faults(deeper, grid(json!([[lists], [plain()]]), json!({})))?;
    let [(_, Some(found_at), found_why)] = found.as_slice() else {
        return Err(format!("deeper: not one fault at a field: {found:?}").into());
    };
    assert_eq!(
        (found_at.as_str(), found_why.as_str()),
        (
            "/panels/0/0/facet",
            "this is deeper than the positions of every layer, so no mark is in one panel"
        )
    );
    let two = panel("dots", ("x", "y"), json!({ "facet": column("tone") }));
    let refused = figures(kinds(), grid(json!([[split], [two]]), json!({}))).err();
    assert_eq!(
        refused
            .map(|refused| refused.to_string())
            .as_deref(),
        Some("this splits its column into 2 and /panels/0/0 into 3: facet both by one key")
    );
    Ok(())
}

#[test]
fn no_two_panels_overlap_in_any_grid_of_facets_and_nulls() -> Result {
    let down = panel("dots", ("x", "y"), json!({ "facet_rows": column("kind") }));
    let both = faceted(json!({ "facet_rows": column("tone") }));
    let one = panel("dots", ("x", "y"), json!({ "facet": column("only") }));
    let grids = [
        json!([
            [faceted(json!({})), null],
            [plain(), plain()]
        ]),
        json!([[null, down], [plain(), null]]),
        json!([
            [both, plain()],
            [plain(), null]
        ]),
        json!([[one], [plain()]]),
        json!([[faceted(json!({}))]]),
    ];
    let rows: Vec<Value> = kinds()
        .as_array()
        .ok_or("no rows")?
        .iter()
        .map(|row| with(row.clone(), json!({ "only": "one" })))
        .collect();
    for panels in grids {
        let (_, areas) = laid(
            json!(rows),
            &grid(panels.clone(), json!({ "width": 900, "height": 800 })),
        )?;
        for (i, a) in areas
            .iter()
            .enumerate()
        {
            for b in &areas[i + 1..] {
                let shared = a.intersect(*b);
                assert!(shared.width() <= 0.0 || shared.height() <= 0.0, "{panels}");
            }
        }
    }
    Ok(())
}
