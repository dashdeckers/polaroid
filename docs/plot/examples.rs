//! The example plots of the handbook, each its rows and its args, small enough to read.

use serde_json::{Value, json};

use super::{column, first};

/// Returns a number named `name`, as Polars writes a literal float with an alias in JSON.
fn literal(
    number: f64,
    name: &str,
) -> Value {
    json!({ "Alias": [{ "Literal": { "Dyn": { "Float": number } } }, name] })
}

/// Returns the points from `from` to `to` in `count` even steps.
fn steps(
    from: f64,
    to: f64,
    count: usize,
) -> Vec<f64> {
    (0..count)
        .map(|i| from + (to - from) * i as f64 / (count - 1) as f64)
        .collect()
}

/// Returns a spectrum: a peak of `height` at 7.5 over a floor that ripples.
fn spectrum(
    orders: &[f64],
    height: f64,
) -> Vec<f64> {
    orders
        .iter()
        .map(|order| {
            let peak = height * (-((order - 7.5) / 0.04).powi(2)).exp();
            0.2 + 0.05 * (order * 40.0).sin() + peak
        })
        .collect()
}

/// Returns a close-up of two spectra a case, a figure for each case, its window shaded.
pub(crate) fn peak() -> (Value, Value) {
    let orders = steps(7.1, 7.9, 81);
    let mut rows = Vec::new();
    for (case, height) in [
        ("case a", 1.0),
        ("case b", 0.4),
    ] {
        for (curve, share) in [
            ("damaged wheel", 1.0),
            ("axle mate", 0.3),
        ] {
            rows.push(json!({
                "case": case, "curve": curve, "title": format!("{case}: the peak at order 7.5"),
                "axis": orders, "amplitude": spectrum(&orders, height * share),
                "window_lo": 7.42, "window_hi": 7.58, "kuef": 7.5,
            }));
        }
    }
    let args = json!({
        "figures": { "by": [column("case")] },
        "title": first("title"),
        "layers": [
            { "mark": "rect", "x": first("window_lo"), "x2": first("window_hi"),
              "y": literal(0.0, "floor"), "y2": literal(1.3, "top"), "hue": "#2ca02c", "opacity": 0.18 },
            { "mark": "line", "x": column("axis"), "y": column("amplitude"),
              "colour": column("curve"), "tip": [column("curve")] },
            { "mark": "rule_x", "x": first("kuef"), "hue": "#4c525c", "dash": [4, 3] },
        ],
        "x_axis": { "limits": [7.1, 7.9], "label": "order (per wheel revolution)" },
        "y_axis": { "label": "amplitude" },
        "colours": { "damaged wheel": "#d62728", "axle mate": "#1f77b4" },
        "legend": "top_right",
        "width": 640, "height": 400,
    });
    (json!(rows), args)
}

/// Returns a trip of four snippets, a line each, green where it passes and shaded behind.
pub(crate) fn trips() -> (Value, Value) {
    let snippets = [
        (0.0, 10.0, true),
        (12.0, 20.0, false),
        (23.0, 35.0, true),
        (38.0, 45.0, false),
    ];
    let rows: Vec<Value> = snippets
        .iter()
        .map(|(start, end, passes)| {
            let time = steps(*start, *end, 30);
            let rpm: Vec<f64> = time
                .iter()
                .map(|t| 70.0 + 12.0 * (t / 3.0).sin() + if *passes { 5.0 } else { -5.0 })
                .collect();
            json!({ "trip": "trip 1", "start": start, "end": end, "passes": passes, "time": time, "rpm": rpm })
        })
        .collect();
    let passing =
        |name: &str| json!({ "Filter": { "input": column(name), "by": column("passes") } });
    let args = json!({
        "figures": { "by": [column("trip")] },
        "title": { "Alias": [first("trip"), "title"] },
        "layers": [
            { "mark": "rect", "x": passing("start"), "x2": passing("end"),
              "y": literal(50.0, "floor"), "y2": literal(95.0, "top"), "hue": "#2ca02c", "opacity": 0.14 },
            { "mark": "line", "x": column("time"), "y": column("rpm"), "colour": column("passes") },
        ],
        "x_axis": { "label": "s" },
        "colours": { "true": "#2ca02c", "false": "#9aa0a8" },
        "legend": "none",
        "width": 640, "height": 300,
    });
    (json!(rows), args)
}

/// Returns a scatter of three kinds of part, one figure of all rows, with a level across it.
pub(crate) fn scatter() -> (Value, Value) {
    let rows: Vec<Value> = (0..30)
        .map(|i| {
            let n = i as f64;
            let kind = ["bolt", "nut", "washer"][i % 3];
            let weight = 1.0 + n * 0.3 + (n * 1.7).sin();
            json!({ "part": format!("p{i}"), "kind": kind, "weight": weight, "size": 2.0 + weight * 0.5 + (n * 0.9).cos() })
        })
        .collect();
    let args = json!({
        "figures": { "by": [] },
        "layers": [
            { "mark": "dots", "x": column("weight"), "y": column("size"), "colour": column("kind"),
              "tip": [column("part")], "opacity": 0.8 },
            { "mark": "rule_y", "y": literal(5.0, "level"), "hue": "#d62839", "dash": [4, 2] },
        ],
        "x_axis": { "label": "weight (g)" },
        "y_axis": { "label": "size (mm)", "format": ".1f" },
        "palette": "colorblind",
        "theme": "white_grid",
        "width": 560, "height": 400,
    });
    (json!(rows), args)
}
