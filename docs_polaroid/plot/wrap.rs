//! `col_wrap`: the facets of a `facet` in rows of a count, as seaborn's `col_wrap`.

use rustd3_figure::kurbo::Rect;
use serde_json::{Value, json};

use super::panels::{areas, with};
use super::pictures::{picture, size};
use super::spans::words;
use super::{Result, column, faults, figures};

/// Returns a point of each of `count` kinds, named from `a`.
fn kinds(count: u8) -> Value {
    let rows: Vec<Value> = (0..count)
        .map(|i| {
            let kind = char::from(b'a' + i).to_string();
            json!({ "kind": kind, "x": f64::from(i), "y": f64::from(i), "t": 0.0, "s": 1.0 })
        })
        .collect();
    json!(rows)
}

/// Returns dots of x over y, a facet for each kind wrapped after `wrap`, with `more` put in.
fn dots(
    wrap: Value,
    more: Value,
) -> Value {
    let args = json!({
        "figures": { "by": [] },
        "facet": column("kind"),
        "col_wrap": wrap,
        "layers": [{ "mark": "dots", "x": column("x"), "y": column("y") }],
        "width": 600, "height": 400,
    });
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

#[test]
fn col_wrap_lays_seven_facets_in_rows_of_three_each_titled_and_leaves_the_rest_empty() -> Result {
    let args = dots(json!(3), json!({ "height": 600 }));
    let (extent, areas) = laid(kinds(7), &args)?;
    assert_eq!((extent, areas.len()), ((3, 3), 7));
    let svg = picture((kinds(7), args))?;
    let words = words(&svg);
    for kind in [
        "a", "b", "c", "d", "e", "f", "g",
    ] {
        let title = format!("kind = {kind}");
        let count = words
            .iter()
            .filter(|word| **word == title)
            .count();
        assert_eq!(count, 1, "{title}");
    }
    Ok(())
}

#[test]
fn a_wrap_wider_than_the_values_is_one_row_as_without_it() -> Result {
    let wrapped = picture((kinds(3), dots(json!(5), json!({}))))?;
    let mut plain = dots(json!(null), json!({}));
    if let Some(args) = plain.as_object_mut() {
        args.remove("col_wrap");
    }
    assert_eq!(wrapped, picture((kinds(3), plain))?);
    Ok(())
}

#[test]
fn a_wrapped_facet_in_a_panel_splits_its_row_too_and_the_panel_beside_is_drawn_down_it() -> Result {
    let wrapped = json!({ "facet": column("kind"), "col_wrap": 2,
        "layers": [{ "mark": "dots", "x": column("x"), "y": column("y") }] });
    let beside = json!({ "layers": [{ "mark": "line", "x": column("t"), "y": column("s") }] });
    let args = json!({ "figures": { "by": [] }, "panels": [[wrapped, beside]],
                       "width": 700, "height": 500 });
    let (extent, areas) = laid(kinds(3), &args)?;
    let [a, b, c, beside] = areas[..] else {
        return Err("not four panels".into());
    };
    assert_eq!(extent, (2, 3));
    assert!(a.x1 < b.x0 && a.y1 < c.y0 && b.x1 < beside.x0);
    assert!((beside.y0 - a.y0).abs() < 1e-6 && (beside.y1 - c.y1).abs() < 1e-6);
    Ok(())
}

#[test]
fn each_refusal_of_col_wrap_is_at_its_field() -> Result {
    let mut alone = dots(json!(2), json!({}));
    if let Some(args) = alone.as_object_mut() {
        args.remove("facet");
    }
    let line = json!({ "layers": [{ "mark": "line", "x": column("x"), "y": column("y") }] });
    let cases = [
        (
            alone,
            "/col_wrap",
            "`col_wrap` wraps the facets of a `facet`, and there is none",
        ),
        (
            dots(json!(2), json!({ "facet_rows": column("kind") })),
            "/col_wrap",
            "a wrapped `facet` makes its own rows: leave out `facet_rows`",
        ),
        (
            dots(json!(0), json!({})),
            "/col_wrap",
            "`col_wrap` is a count of facets in a row, 1 or more",
        ),
        (
            json!({ "figures": { "by": [] }, "panels": [[line]], "col_wrap": 2 }),
            "/col_wrap",
            "a facet goes into the panel it splits, beside its `layers`",
        ),
    ];
    let wrapped = |wrap: usize| {
        json!({ "facet": column("kind"), "col_wrap": wrap,
                "layers": [{ "mark": "dots", "x": column("x"), "y": column("y") }] })
    };
    let two = json!({ "figures": { "by": [] }, "panels": [[wrapped(2), wrapped(3)]],
                      "width": 900, "height": 600 });
    let refused = figures(kinds(5), two)
        .err()
        .map(|refused| refused.to_string());
    assert_eq!(
        refused.as_deref(),
        Some(
            "this wraps into 2 rows and /panels/0/0 into 3: give the panels of a row the same \
             `col_wrap`"
        )
    );
    for (args, at, why) in cases {
        let found = faults(kinds(3), args)?;
        let [(_, Some(found_at), found_why)] = found.as_slice() else {
            return Err(format!("{at}: not one fault at a field: {found:?}").into());
        };
        assert_eq!((found_at.as_str(), found_why.as_str()), (at, why));
    }
    Ok(())
}
