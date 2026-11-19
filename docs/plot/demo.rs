//! The methods demo's first three plots, on made-up long rows of the shape its frames have.

use rustd3_figure::Figure;
use rustd3_figure::check::{Element, Issue};
use serde_json::{Value, json};

use super::pictures::size;
use super::{Result, column, faults, figures, first, set};

/// The seven made-up wheels: case, samples, speed at the start and at the end, unbalance.
const CASES: [(&str, usize, f64, f64, f64); 7] = [
    ("constant speed", 1024, 60.0, 60.0, 0.0),
    ("accelerating", 1024, 50.0, 75.0, 0.0),
    ("braking", 256, 70.0, 57.2, 0.0),
    ("emergency stop", 256, 80.0, 40.0, 0.0),
    ("unbalance, slow wheel", 1024, 20.0, 20.0, 0.3),
    ("unbalance, fast wheel", 1024, 80.0, 80.0, 0.3),
    ("creeping wheel", 256, 8.0, 8.0, 0.0),
];

/// The three methods, as the demo names them.
const METHODS: [&str; 3] = [
    "untouched",
    "old chain",
    "new method",
];

/// Returns a small even ripple for place `n` of row `seed`, in place of the demo's noise.
fn ripple(
    n: f64,
    seed: f64,
) -> f64 {
    0.05 * ((n * 12.9898 + seed * 78.233).sin() * 43_758.545).fract()
}

/// Returns a row per case, method and sample: the speed, what the method makes of it, and the rest.
pub(crate) fn samples() -> Value {
    let mut rows = Vec::new();
    for (seed, (case, count, from, to, unbalance)) in CASES
        .iter()
        .enumerate()
    {
        for (way, method) in METHODS
            .iter()
            .enumerate()
        {
            for sample in 0..*count {
                let n = sample as f64 / *count as f64;
                let trend = from + (to - from) * n;
                let signal = trend + unbalance * (n * 40.0).sin() + ripple(n, seed as f64);
                let removed = match way {
                    0 => 0.0,
                    1 => trend - from,
                    _ => trend - (from + to) / 2.0 + unbalance * (n * 40.0).sin(),
                };
                rows.push(json!({ "case": case, "method": method, "sample": sample,
                    "signal": signal, "filtered": signal - removed, "removed": removed }));
            }
        }
    }
    json!(rows)
}

/// Returns a row per case, method and order: the amplitude squared, with the bearing at 7.34.
pub(crate) fn spectra() -> Value {
    let mut rows = Vec::new();
    for (seed, (case, _, from, to, unbalance)) in CASES
        .iter()
        .enumerate()
    {
        for (way, method) in METHODS
            .iter()
            .enumerate()
        {
            for point in 0..513 {
                let order = 8.5 * point as f64 / 512.0;
                let peak = |at: f64, width: f64| (-((order - at) / width).powi(2)).exp();
                let low = match way {
                    0 => (to - from).abs() * 0.05 * peak(0.0, 0.4),
                    1 => (to - from).abs() * 0.01 * peak(0.6, 0.3),
                    _ => 0.0,
                };
                let floor = 1e-4 * (1.0 + 20.0 * ripple(order, seed as f64 + way as f64));
                let amplitude = match (way, point) {
                    (2, 0) => 0.0,
                    _ => floor + low + 0.09 * peak(7.34, 0.03) + unbalance * peak(1.0, 0.03),
                };
                rows.push(json!({ "case": case, "method": method, "order": order, "amplitude": amplitude }));
            }
        }
    }
    json!(rows)
}

/// Returns a number named `name`, as a literal float with an alias in Polars' JSON.
fn at(
    number: f64,
    name: &str,
) -> Value {
    json!({ "Alias": [{ "Literal": { "Dyn": { "Float": number } } }, name] })
}

/// Returns the colours of the three methods, as the demo gives them.
fn colours() -> Value {
    json!({ "untouched": "#7f7f7f", "old chain": "#1f77b4", "new method": "#d62728" })
}

/// Returns sketch 1, the speed and each method's correction in a panel a case, as it draws now.
pub(crate) fn in_time() -> Value {
    json!({
        "figures": { "by": [] },
        "facet": column("case"),
        "layers": [
            { "mark": "line", "x": column("sample"), "y": column("signal"), "colour": "#9a9a9a",
              "series": column("method") },
            { "mark": "line", "x": column("sample"), "y": column("filtered"), "hue": column("method") },
            { "mark": "line", "x": column("sample"), "y": column("removed"), "hue": column("method"),
              "dash": [4, 3] },
        ],
        "x_axis": { "label": "sample (200 Hz)" },
        "y_axis": { "label": "wheel speed (rad/s)" },
        "colours": colours(),
        "width": 1400, "height": 900,
    })
}

/// Returns sketch 2, the spectra overlaid in a panel a case, the bearing's order marked.
pub(crate) fn overlaid() -> Value {
    json!({
        "figures": { "by": [] },
        "facet": column("case"),
        "layers": [
            { "mark": "line", "x": column("order"), "y": column("amplitude"), "hue": column("method") },
            { "mark": "rule_x", "x": at(7.34, "bearing"), "colour": "#4c525c", "dash": [2, 2] },
            { "mark": "rule_x", "x": at(1.0, "wheel"), "colour": "#4c525c", "dash": [2, 2] },
        ],
        "x_axis": { "label": "order (per wheel revolution)", "limits": [0, 8.5] },
        "y_axis": { "label": "amplitude squared", "scale": "log" },
        "colours": colours(),
        "width": 1400, "height": 900,
    })
}

/// Returns sketch 3, the zoom on the bearing's peak with its window and valley shaded.
pub(crate) fn zoom() -> Value {
    let mut args = overlaid();
    let band = |from: f64, to: f64, name: &str, colour: &str, opacity: f64| {
        json!({ "mark": "rect", "x": at(from, &format!("{name}_from")), "x2": at(to, &format!("{name}_to")),
                "y": at(5e-5, "floor"), "y2": at(0.15, "top"), "colour": colour, "opacity": opacity })
    };
    args["layers"] = json!([
        band(7.15, 7.85, "valley", "#ff7f0e", 0.12),
        band(7.29, 7.39, "window", "#2ca02c", 0.18),
        args["layers"][0],
        args["layers"][1],
    ]);
    args["x_axis"]["limits"] = json!([7.1, 7.9]);
    args["y_axis"]["fit"] = json!("visible");
    args
}

/// Returns the one figure of `args` over `rows`.
fn figure(
    rows: Value,
    args: Value,
) -> Result<Figure<'static>> {
    Ok(figures(rows, args)?
        .into_iter()
        .next()
        .ok_or("no figure")?)
}

#[test]
fn the_demos_first_three_plots_draw_seven_panels_whose_long_titles_overflow_at_1400() -> Result {
    for (rows, args) in [
        (samples(), in_time()),
        (spectra(), overlaid()),
        (spectra(), zoom()),
    ] {
        let size = size(&args)?;
        let drawn = figure(rows, args)?;
        assert_eq!(drawn.get_extent(), (1, 7));
        let titles: Vec<Option<usize>> = drawn
            .check(size)
            .into_iter()
            .map(|issue| match issue {
                Issue::Overflow {
                    what: Element::PanelTitle,
                    panel,
                    ..
                } => panel,
                _ => Some(usize::MAX),
            })
            .collect();
        assert_eq!(titles, [0, 1, 3, 4, 5, 6].map(Some));
    }
    Ok(())
}

#[test]
fn a_row_of_panels_for_each_case_gives_the_spectra_the_whole_width() -> Result {
    let mut args = overlaid();
    args["facet_rows"] = args["facet"].take();
    let drawn = figure(spectra(), args)?;
    assert_eq!(drawn.get_extent(), (7, 1));
    Ok(())
}

#[test]
fn the_sketches_as_written_are_refused_where_they_differ_from_the_spec() -> Result {
    let literal = |number: f64| json!({ "Literal": { "Dyn": { "Float": number } } });
    let mut faded = in_time();
    set(&mut faded, "/layers/1", "opacity", json!(0.8))?;
    let mut unnamed = overlaid();
    set(&mut unnamed, "/layers/1", "x", literal(7.34))?;
    set(&mut unnamed, "/layers/2", "x", literal(1.0))?;
    let mut tall = zoom();
    if let Some(band) = tall
        .pointer_mut("/layers/0")
        .and_then(Value::as_object_mut)
    {
        band.remove("y");
        band.remove("y2");
    }
    let mut titled = json!({
        "figures": { "by": [column("method")] },
        "title": first("method"),
        "layers": [{ "mark": "cells", "x": column("order"), "y": column("order"), "hue": column("amplitude") }],
    });
    let cases = [
        (samples(), faded, "/layers/1/opacity", "waits for rustd3"),
        (spectra(), unnamed, "/layers/2/x", "as `/layers/1/x` does"),
        (spectra(), tall, "/layers/0", "missing field `y`"),
        (
            spectra(),
            titled.take(),
            "/title",
            "as `/figures/by/0` does",
        ),
    ];
    for (rows, args, at, why) in cases {
        let found = faults(rows, args)?;
        let [(_, Some(place), text)] = found.as_slice() else {
            return Err(format!("not one fault: {found:?}").into());
        };
        assert_eq!(place.as_str(), at);
        assert!(text.contains(why), "{text}");
    }
    Ok(())
}
