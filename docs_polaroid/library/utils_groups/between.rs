//! `utils.between`: the rows whose value lies within two bounds, closed as Polars' `is_between`.

use polaroid_core::Stage;
use polars::prelude::*;
use serde_json::{Value, json};

use super::{failed, faults, numbers, predicate, rows, used};
use crate::Result;

/// Returns five rows: whole numbers in `a`, and text in `s`.
fn five() -> Value {
    json!({ "a": [1, 2, 3, 4, 5], "s": ["v", "w", "x", "y", "z"] })
}

#[test]
fn utils_between_keeps_the_rows_within_its_bounds_closed_at_both_ends_unless_told() -> Result {
    let kept = |with: Value| -> Result<Vec<i64>> {
        numbers(&rows("utils.between", five(), with, "frame")?, "a")
    };
    let bounds = |lower: Value, upper: Value| json!({ "column": "a", "lower_bound": lower, "upper_bound": upper });
    assert_eq!(kept(bounds(json!(2), json!(4)))?, [2, 3, 4]);
    assert_eq!(kept(bounds(json!(1.5), json!(2.5)))?, [2]);
    assert!(kept(bounds(json!(4), json!(2)))?.is_empty());
    for (closed, expected) in [
        ("Left", [2, 3]),
        ("Right", [3, 4]),
    ] {
        let mut with = bounds(json!(2), json!(4));
        with["closed"] = json!(closed);
        assert_eq!(kept(with)?, expected);
    }
    let mut open = bounds(json!(2), json!(4));
    open["closed"] = json!("None");
    assert_eq!(kept(open)?, [3]);
    let pipeline = used("utils.between", five(), bounds(json!(2), json!(4)))?;
    let plain = col("a").is_between(lit(2.0), lit(4.0), ClosedInterval::Both);
    assert_eq!(predicate(&pipeline, "kept")?, plain);
    Ok(())
}

#[test]
fn utils_between_takes_closed_as_polars_writes_it_and_needs_both_bounds() -> Result {
    let lower = json!({ "column": "a", "lower_bound": 2, "closed": "both" });
    let pipeline = used("utils.between", five(), lower)?;
    assert_eq!(
        faults(&pipeline),
        [
            "u: `utils.between` takes `upper_bound`, which is not given",
            "u/kept, at /predicates/0/Function/input/2/Literal/Dyn/Float: `$upper_bound` is not given by `u`",
            "u/frame: reads 'u/kept/frame', which is faulty",
        ]
    );
    let mut written = json!({ "column": "a", "lower_bound": 2, "upper_bound": 4 });
    written["closed"] = json!("both");
    let pipeline = used("utils.between", five(), written)?;
    let at = "u/kept, at /predicates/0/Function/function/Boolean/IsBetween/closed";
    assert_eq!(
        faults(&pipeline),
        [
            format!(
                "{at}: unknown variant `both`, expected one of `Both`, `Left`, `Right`, `None`"
            ),
            "u/frame: reads 'u/kept/frame', which is faulty".to_owned(),
        ]
    );
    Ok(())
}

#[test]
fn utils_between_over_a_column_of_text_passes_the_check_and_fails_the_run() -> Result {
    let pipeline = used(
        "utils.between",
        five(),
        json!({ "column": "s", "lower_bound": 1, "upper_bound": 2 }),
    )?;
    let fault = failed(&pipeline, "frame")?;
    assert_eq!(fault.stage, Stage::Run);
    assert_eq!(fault.why, "cannot compare string with numeric type (f64)");
    Ok(())
}
