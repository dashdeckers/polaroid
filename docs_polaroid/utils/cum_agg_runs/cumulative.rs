//! `cum_agg_runs` against Polars' cumulative functions on the same values.

use polaroid_plugin::Kernel;
use polaroid_utils::CumAggRuns;
use polars::prelude::*;
use serde_json::json;

use super::{open, scanned, written};
use crate::columns::{nullable, parsed};
use crate::results::{agree, floats, list_at, same};
use crate::{Result, kernel};

/// A cumulative function of Polars, which takes a column and whether to run it in reverse.
type Cumulative = fn(&Series, bool) -> PolarsResult<Series>;

/// The cumulative functions of Polars, each with the aggregation that mirrors it in a run.
const CUMULATIVE: [(&str, Cumulative); 4] = [
    ("sum", cum_sum),
    ("min", cum_min),
    ("max", cum_max),
    ("count", cum_count),
];

/// Returns Polars' cumulative function `cumulative` of the values written in `text`.
fn polars(
    cumulative: Cumulative,
    text: &str,
) -> Result<Vec<Option<f64>>> {
    floats(&cumulative(&Series::new("v".into(), parsed(text)?), false)?)
}

#[test]
fn with_every_gate_true_sum_min_max_and_count_give_what_polars_cumulative_functions_give() -> Result
{
    for values in [
        "1 null 2 nan 0.5 2 null -1",
        "nan 1",
        "inf 1",
        "-inf 3",
        "-0 -0 1",
    ] {
        let parsed = parsed(values)?;
        for (aggregation, cumulative) in CUMULATIVE {
            let got = scanned(aggregation, "null", &parsed, &open(parsed.len()))?;
            let polars = polars(cumulative, values)?;
            assert!(
                agree(&got, &polars),
                "{aggregation} {values}: {got:?} against {polars:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn of_equal_values_min_max_and_median_keep_the_first_where_polars_keeps_the_last() -> Result {
    for values in ["-0 0", "0 -0", "-0 -0"] {
        let first = parsed(values)?
            .first()
            .copied()
            .flatten();
        for aggregation in ["min", "max", "median"] {
            let got = written(aggregation, "null", values, "1 1")?;
            assert!(
                got.iter()
                    .all(|got| same(*got, first)),
                "{aggregation} {values}"
            );
        }
    }
    for (values, last) in [("0 -0", -0.0), ("-0 0", 0.0)] {
        for cumulative in [cum_min, cum_max] {
            let polars = polars(cumulative, values)?;
            assert!(
                same(
                    polars
                        .get(1)
                        .copied()
                        .flatten(),
                    Some(last)
                ),
                "{values}"
            );
        }
    }
    Ok(())
}

#[test]
fn a_float32_sum_is_added_in_f64_and_rounded_once_as_polars_cum_sum_does() -> Result {
    let float32 = DataType::List(Box::new(DataType::Float32));
    let values = nullable(
        "v",
        &[Some(&[
            Some(3e38),
            Some(3e38),
            Some(-3e38),
        ])],
    )
    .cast(&float32)?;
    let gates = nullable("g", &[Some(&open(3)[..])]);
    let sum = kernel::<CumAggRuns>(json!({ "aggregation": "sum", "outside": "null" }))?;
    let got = list_at(&sum.call(&[values, gates])?, 0)?;
    let flat = Series::new("v".into(), [3e38_f32, 3e38, -3e38]);
    let polars = floats(&cum_sum(&flat, false)?)?;
    assert!(agree(&got, &polars), "{got:?} against {polars:?}");
    assert!(
        got.get(1)
            .copied()
            .flatten()
            .is_some_and(f64::is_infinite)
    );
    assert!(
        got.get(2)
            .copied()
            .flatten()
            .is_some_and(f64::is_finite)
    );
    Ok(())
}
