//! A new call computes what Python's call computes with its defaults.

use polaroid_builtins::Methods;
use polars::prelude::*;
use serde_json::json;

use super::method;
use crate::Result;

/// Returns `values` through a new call of `name` in no namespace, as floats to four places.
fn new_call(
    name: &str,
    values: &[Option<f64>],
) -> Result<Vec<Option<f64>>> {
    let node = method(&Methods::default(), "", name)?.call(json!({ "Column": "x" }));
    let expr: Expr = serde_json::from_value(node)?;
    let rows = df!("x" => values)?
        .lazy()
        .select([expr.cast(DataType::Float64)])
        .collect()?;
    Ok(rows
        .column("x")?
        .f64()?
        .iter()
        .map(|value| value.map(|value| (value * 1e4).round() / 1e4))
        .collect())
}

#[test]
fn a_new_call_starts_from_pythons_defaults() -> Result {
    let ties = [
        Some(3.0),
        Some(3.0),
        Some(3.0),
        Some(6.0),
    ];
    let spread = [
        1.0, 2.0, 4.0, 8.0, 3.0, 9.0, 1.0,
    ]
    .map(Some);
    let gaps = [
        None,
        Some(2.0),
        None,
        Some(8.0),
        Some(3.0),
        None,
        Some(1.0),
    ];
    let kurtosis = [
        None,
        None,
        Some(-1.5),
        Some(-1.5),
        Some(-1.5),
        Some(-1.5),
        Some(-1.5),
    ];
    let ewm = [
        None,
        Some(2.0),
        None,
        Some(6.8),
        Some(4.4615),
        None,
        Some(2.0),
    ];
    for (name, values, python) in [
        (
            "rank",
            &ties[..],
            &[
                Some(2.0),
                Some(2.0),
                Some(2.0),
                Some(4.0),
            ][..],
        ),
        (
            "rolling_mean",
            &ties,
            &[
                None,
                None,
                Some(3.0),
                Some(4.0),
            ],
        ),
        (
            "rolling_rank",
            &ties,
            &[
                None,
                None,
                Some(2.0),
                Some(3.0),
            ],
        ),
        ("rolling_kurtosis", &spread, &kurtosis),
        ("ewm_mean", &gaps, &ewm),
    ] {
        assert_eq!(new_call(name, values)?, python, "{name}");
    }
    let methods = Methods::default();
    let column = json!({ "Column": "x" });
    let called = |name: &str| -> Result<Expr> {
        let node = method(&methods, "list", name)?.call(column.clone());
        Ok(serde_json::from_value(node)?)
    };
    let rows = df!("x" => [Series::new("".into(), [1.0, 2.0, 3.0])])?
        .lazy()
        .select([
            called("std")?.alias("std"),
            called("shift")?.alias("shift"),
        ])
        .collect()?;
    assert_eq!(
        rows.column("std")?
            .f64()?
            .get(0),
        Some(1.0)
    );
    let shifted = rows
        .column("shift")?
        .list()?
        .get_as_series(0)
        .ok_or("no row")?;
    let shifted: Vec<Option<f64>> = shifted
        .f64()?
        .iter()
        .collect();
    assert_eq!(shifted, [None, Some(1.0), Some(2.0)]);
    Ok(())
}
