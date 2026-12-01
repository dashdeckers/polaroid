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

/// Returns the dense rank of the column `name` from 1, as Polars' `rank` writes it in JSON.
fn rank(name: &str) -> Value {
    json!({ "Function": { "input": [column(name)], "function": {
        "Rank": { "options": { "method": "Dense", "descending": false }, "seed": null } } } })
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
              "colour": "#2ca02c", "opacity": 0.18 },
            { "mark": "line", "x": column("axis"), "y": column("amplitude"),
              "hue": column("curve"), "tip": [column("curve")] },
            { "mark": "rule_x", "x": first("kuef"), "colour": "#4c525c", "dash": [4, 3] },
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
              "colour": "#2ca02c", "opacity": 0.14 },
            { "mark": "line", "x": column("time"), "y": column("rpm"), "hue": column("passes") },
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
            { "mark": "dots", "x": column("weight"), "y": column("size"), "hue": column("kind"),
              "tip": [column("part")], "opacity": 0.8 },
            { "mark": "rule_y", "y": literal(5.0, "level"), "colour": "#d62839", "dash": [4, 2] },
        ],
        "x_axis": { "label": "weight (g)" },
        "y_axis": { "label": "size (mm)", "format": ".1f" },
        "palette": "colorblind",
        "theme": "white_grid",
        "width": 560, "height": 400,
    });
    (json!(rows), args)
}

/// Returns long rows of a speed, a row per case, method and sample, a panel per case.
pub(crate) fn speeds() -> (Value, Value) {
    let mut rows = Vec::new();
    for (case, slope) in [
        ("steady", 0.0),
        ("braking", -0.4),
        ("accelerating", 0.3),
    ] {
        for (method, smooth) in [
            ("untouched", 0.0),
            ("new method", 1.0),
        ] {
            for sample in 0..40 {
                let n = f64::from(sample);
                let ripple = (1.0 - smooth * 0.8) * (n * 1.3).sin();
                rows.push(json!({ "case": case, "method": method, "sample": n, "speed": 60.0 + slope * n + ripple }));
            }
        }
    }
    let args = json!({
        "figures": { "by": [] },
        "facet": column("case"),
        "layers": [
            { "mark": "line", "x": column("sample"), "y": column("speed"), "hue": column("method"),
              "tip": [column("case"), column("method")] },
            { "mark": "rule_y", "y": literal(60.0, "start"), "colour": "#4c525c", "dash": [4, 3] },
        ],
        "x_axis": { "label": "sample" },
        "y_axis": { "label": "speed (rad/s)" },
        "colours": { "untouched": "#7f7f7f", "new method": "#d62728" },
        "legend": "below",
        "width": 900, "height": 320,
    });
    (json!(rows), args)
}

/// Returns the low orders of four cases as cells, a figure per method, coloured by log amplitude.
pub(crate) fn heat() -> (Value, Value) {
    let mut rows = Vec::new();
    for (method, floor) in [
        ("untouched", 1.0),
        ("new method", 0.01),
    ] {
        for (case, speed) in [
            ("braking", 0.6),
            ("cruising", 0.1),
            ("starting", 0.9),
            ("stopping", 0.3),
        ] {
            for order in steps(0.0, 2.0, 17) {
                let wheel = (-((order - 1.0) / 0.15).powi(2)).exp();
                let amplitude = floor * speed * (-order * 2.0).exp() + 0.001 + 0.5 * wheel;
                rows.push(json!({ "method": method, "case": case, "order": order, "amplitude": amplitude }));
            }
        }
    }
    let rank = rank("case");
    let log = json!({ "Function": { "input": [column("amplitude"), { "Literal": { "Dyn": { "Float": 10.0 } } }],
        "function": "Log" } });
    let args = json!({
        "figures": { "by": [column("method")] },
        "title": { "Alias": [first("method"), "title"] },
        "layers": [{ "mark": "cells", "x": column("order"), "y": { "Alias": [rank, "rank"] },
                     "hue": log, "tip": [column("case")] }],
        "x_axis": { "label": "order" },
        "y_axis": { "label": "case (rank)" },
        "colour_axis": { "label": "log10 amplitude", "format": ".1f" },
        "width": 600, "height": 300,
    });
    (json!(rows), args)
}

/// Returns a spectrum over the speed it was measured at, a figure a case, its bearing ruled.
pub(crate) fn sparkline() -> (Value, Value) {
    let orders = steps(0.0, 8.5, 171);
    let times = steps(0.0, 60.0, 121);
    let mut rows = Vec::new();
    for (case, bearing, top) in [
        ("pulling away hard", 7.5, 20.0),
        ("pulling away gently", 6.8, 12.0),
    ] {
        let amplitude: Vec<f64> = orders
            .iter()
            .map(|order| {
                let peak = |at: f64, height: f64| height * (-((order - at) / 0.06).powi(2)).exp();
                0.01 + 0.004
                    * (order * 9.0)
                        .sin()
                        .abs()
                    + peak(1.0, 2.0)
                    + peak(2.0, 0.5)
                    + peak(bearing, 1.0)
            })
            .collect();
        let speed: Vec<f64> = times
            .iter()
            .map(|time| top * (1.0 - (-time / 12.0).exp()) + 0.3 * (time * 0.7).sin())
            .collect();
        rows.push(
            json!({ "case": case, "bearing": bearing, "order": orders, "amplitude": amplitude,
                          "time": times, "speed": speed }),
        );
    }
    let args = json!({
        "figures": "row",
        "title": column("case"),
        "panels": [
            [{ "layers": [
                   { "mark": "line", "x": column("order"), "y": column("amplitude") },
                   { "mark": "rule_x", "x": column("bearing"), "colour": "#4c525c", "dash": [4, 3] },
               ],
               "x_axis": { "label": "order (per wheel revolution)", "limits": [0, 8.5] },
               "y_axis": { "label": "amplitude squared", "scale": "log", "format": "~g" } }],
            [{ "layers": [{ "mark": "line", "x": column("time"), "y": column("speed") }],
               "x_axis": { "label": "time (s)" }, "y_axis": { "label": "speed (rad/s)" } }],
        ],
        "height_ratios": [2, 1],
        "width": 760, "height": 520,
    });
    (json!(rows), args)
}

/// Returns the vibration of a new and a worn bearing, a panel each, on one y if `share`.
pub(crate) fn bearings(share: bool) -> (Value, Value) {
    let mut rows = Vec::new();
    for (bearing, size) in [("new", 0.02), ("worn", 0.8)] {
        for hour in 0..48 {
            let hour = f64::from(hour);
            let vibration = size * (1.0 + 0.02 * hour + 0.3 * (hour * 0.5).sin());
            rows.push(json!({ "bearing": bearing, "hour": hour, "vibration": vibration }));
        }
    }
    let args = json!({
        "figures": { "by": [] },
        "facet": column("bearing"),
        "sharey": share,
        "layers": [{ "mark": "line", "x": column("hour"), "y": column("vibration") }],
        "x_axis": { "label": "hour" },
        "y_axis": { "label": "vibration (g)" },
        "width": 480, "height": 260,
    });
    (json!(rows), args)
}

/// Returns the low orders of four cases as cells, each case's profile above, its mean beside.
pub(crate) fn margins() -> (Value, Value) {
    let mut rows = Vec::new();
    for (case, speed) in [
        ("braking", 0.6),
        ("cruising", 0.1),
        ("starting", 0.9),
        ("stopping", 0.3),
    ] {
        let levels: Vec<(f64, f64)> = steps(0.0, 2.0, 17)
            .into_iter()
            .map(|order| {
                let wheel = (-((order - 1.0) / 0.15).powi(2)).exp();
                (
                    order,
                    (speed * (-order * 2.0).exp() + 0.001 + 0.5 * wheel).log10(),
                )
            })
            .collect();
        let mean = levels
            .iter()
            .map(|(_, level)| level)
            .sum::<f64>()
            / levels.len() as f64;
        for (order, level) in levels {
            rows.push(json!({ "case": case, "order": order, "level": level, "mean": mean }));
        }
    }
    let rank = json!({ "Alias": [rank("case"), "rank"] });
    let args = json!({
        "figures": { "by": [] },
        "panels": [
            [{ "layers": [{ "mark": "line", "x": column("order"), "y": column("level"),
                            "series": column("case"), "colour": "#4c525c" }],
               "y_axis": { "label": "level" } },
             null],
            [{ "layers": [{ "mark": "cells", "x": column("order"), "y": rank,
                            "hue": column("level"), "tip": [column("case")] }],
               "x_axis": { "label": "order" }, "y_axis": { "label": "case (rank)" } },
             { "layers": [{ "mark": "dots", "x": column("mean"), "y": rank, "colour": "#4c525c" }],
               "x_axis": { "label": "mean level" } }],
        ],
        "sharex": "col",
        "sharey": "row",
        "height_ratios": [1, 3],
        "width_ratios": [3, 1],
        "colour_axis": { "label": "log10 amplitude", "format": ".1f" },
        "legend": "below",
        "width": 640, "height": 480,
    });
    (json!(rows), args)
}

/// Returns a spectrum of each axle, side by side over the speed it was measured at, a case each.
pub(crate) fn axles() -> (Value, Value) {
    let orders = steps(0.0, 8.5, 171);
    let times = steps(0.0, 60.0, 121);
    let mut rows = Vec::new();
    for (case, top) in [
        ("pulling away hard", 20.0),
        ("pulling away gently", 12.0),
    ] {
        let speed: Vec<f64> = times
            .iter()
            .map(|time| top * (1.0 - (-time / 12.0).exp()) + 0.3 * (time * 0.7).sin())
            .collect();
        for (axle, bearing, height) in [
            ("front", 7.5, 1.0),
            ("middle", 6.8, 0.3),
            ("rear", 5.9, 0.6),
        ] {
            let amplitude: Vec<f64> = orders
                .iter()
                .map(|order| {
                    let peak = |at: f64, size: f64| size * (-((order - at) / 0.06).powi(2)).exp();
                    0.01 + 0.004
                        * (order * 9.0)
                            .sin()
                            .abs()
                        + peak(1.0, 2.0)
                        + peak(bearing, height)
                })
                .collect();
            rows.push(
                json!({ "case": case, "axle": axle, "bearing": bearing, "order": orders,
                              "amplitude": amplitude, "time": times, "speed": speed }),
            );
        }
    }
    let args = json!({
        "figures": { "by": [column("case")] },
        "title": { "Alias": [first("case"), "title"] },
        "panels": [
            [{ "facet": column("axle"),
               "layers": [
                   { "mark": "line", "x": column("order"), "y": column("amplitude") },
                   { "mark": "rule_x", "x": column("bearing"), "colour": "#4c525c",
                     "dash": [4, 3] },
               ],
               "x_axis": { "label": "order (per wheel revolution)", "limits": [0, 8.5] },
               "y_axis": { "label": "amplitude squared", "scale": "log", "format": "~g" } }],
            [{ "layers": [{ "mark": "line", "x": first("time"), "y": first("speed") }],
               "x_axis": { "label": "time (s)" }, "y_axis": { "label": "speed (rad/s)" } }],
        ],
        "height_ratios": [3, 1],
        "width": 900, "height": 640,
    });
    (json!(rows), args)
}

/// Returns a spectrum a case and its hill shaded where it has one, the first case without.
pub(crate) fn hills() -> (Value, Value) {
    let mut rows = Vec::new();
    for (case, hill) in [
        ("no hill", None),
        ("a hill", Some((3.0, 4.0))),
    ] {
        for order in steps(0.0, 8.0, 81) {
            let bump = hill.map_or(0.0, |_| (-((order - 3.5) / 0.4).powi(2)).exp());
            let amplitude = 0.2 + 0.05 * (order * 5.0).sin() + bump;
            rows.push(json!({ "case": case, "part": "spectrum", "order": order,
                              "amplitude": amplitude, "from": null, "to": null }));
        }
        let (from, to) = hill.unzip();
        rows.push(
            json!({ "case": case, "part": "hill", "order": null, "amplitude": null,
                          "from": from, "to": to }),
        );
    }
    let args = json!({
        "figures": { "by": [column("case")] },
        "title": { "Alias": [first("case"), "title"] },
        "layers": [
            { "mark": "rect", "x": column("from"), "x2": column("to"), "hue": column("part"),
              "opacity": 0.3 },
            { "mark": "line", "x": column("order"), "y": column("amplitude"), "hue": column("part") },
        ],
        "x_axis": { "label": "order" },
        "y_axis": { "label": "amplitude" },
        "legend": "right",
        "width": 560, "height": 300,
    });
    (json!(rows), args)
}

/// Returns a spectrum a case, its y up to a ceiling the row gives, the first case quiet.
pub(crate) fn ceilings() -> (Value, Value) {
    let orders = steps(0.0, 8.0, 81);
    let rows: Vec<Value> = [("quiet", 0.4), ("loud", 4.0)]
        .into_iter()
        .map(|(case, height)| {
            let amplitude: Vec<f64> = orders
                .iter()
                .map(|order| {
                    height
                        * (0.3
                            + 0.2
                                * (order * 2.0)
                                    .sin()
                                    .abs())
                })
                .collect();
            json!({ "case": case, "order": orders, "amplitude": amplitude, "ceiling": height })
        })
        .collect();
    let args = json!({
        "figures": "row",
        "title": column("case"),
        "layers": [{ "mark": "line", "x": column("order"), "y": column("amplitude") }],
        "x_axis": { "label": "order" },
        "y_axis": { "label": "amplitude", "limits": [0, column("ceiling")] },
        "width": 480, "height": 260,
    });
    (json!(rows), args)
}

/// Returns a spectrum for each of seven cases, wrapped four facets to a row.
pub(crate) fn wrapped() -> (Value, Value) {
    let orders = steps(0.0, 8.0, 41);
    let mut rows = Vec::new();
    for (i, case) in [
        "braking",
        "coasting",
        "cruising",
        "pulling away",
        "reversing",
        "starting",
        "stopping",
    ]
    .into_iter()
    .enumerate()
    {
        for order in &orders {
            let level = 0.2
                + 0.1
                    * (order * (1.0 + i as f64 * 0.3))
                        .sin()
                        .abs()
                + 0.05 * i as f64;
            rows.push(json!({ "case": case, "order": order, "level": level }));
        }
    }
    let args = json!({
        "figures": { "by": [] },
        "facet": column("case"),
        "col_wrap": 4,
        "layers": [{ "mark": "line", "x": column("order"), "y": column("level") }],
        "x_axis": { "label": "order" },
        "y_axis": { "label": "level" },
        "width": 900, "height": 420,
    });
    (json!(rows), args)
}

/// Returns the low orders of a case as cells in two panels, each titled, the right on its own ramp.
pub(crate) fn own_ramps() -> (Value, Value) {
    let mut rows = Vec::new();
    for order in steps(0.0, 2.0, 9) {
        for (rank, speed) in [(1, 0.6), (2, 0.1), (3, 0.9)] {
            let level = speed * (-order * 2.0).exp() + 0.5 * (-((order - 1.0) / 0.3).powi(2)).exp();
            rows.push(
                json!({ "order": order, "rank": rank, "level": level, "filtered": level * 40.0,
                              "before": "before", "after": "after the filter" }),
            );
        }
    }
    let cells = |hue: &str| json!([{ "mark": "cells", "x": column("order"), "y": column("rank"), "hue": column(hue) }]);
    let args = json!({
        "figures": { "by": [] },
        "panels": [[
            { "title": { "Alias": [first("before"), "left"] }, "layers": cells("level"),
              "x_axis": { "label": "order" }, "y_axis": { "label": "case (rank)" } },
            { "title": { "Alias": [first("after"), "right"] }, "layers": cells("filtered"),
              "x_axis": { "label": "order" },
              "colour_axis": { "label": "filtered level", "scale": "sqrt", "format": ".0f" } },
        ]],
        "width": 760, "height": 300,
    });
    (json!(rows), args)
}
