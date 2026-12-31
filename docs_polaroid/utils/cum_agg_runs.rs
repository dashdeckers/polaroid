//! The kernel `cum_agg_runs`: per row, a cumulative aggregation within each run of true gates.

mod cumulative;
mod dtypes;
mod oracle;
mod queries;
mod statistics;

use polaroid_utils::CumAggRuns;
use polars::prelude::*;
use serde_json::json;

use crate::columns::{list_dtype, nullable, parsed};
use crate::results::list_at;
use crate::{Result, called, kernel, refusal};

/// Returns a gate of `n` true values.
fn open(n: usize) -> Vec<Option<bool>> {
    vec![Some(true); n]
}

/// Returns the gates written in `text`, such as `1 0 null`, as true, false or null.
fn gates(text: &str) -> Result<Vec<Option<bool>>> {
    Ok(parsed(text)?
        .into_iter()
        .map(|gate| gate.map(|gate| gate == 1.0))
        .collect())
}

/// Returns the one row `cum_agg_runs` with `aggregation` and `outside` makes of a row of `values`
/// and a row of `gates`.
fn scanned(
    aggregation: &str,
    outside: &str,
    values: &[Option<f64>],
    gates: &[Option<bool>],
) -> Result<Vec<Option<f64>>> {
    let kwargs = json!({ "aggregation": aggregation, "outside": outside });
    let columns = [
        nullable("v", &[Some(values)]),
        nullable("g", &[Some(gates)]),
    ];
    list_at(&called(&kernel::<CumAggRuns>(kwargs)?, &columns)?, 0)
}

/// Returns the one row `cum_agg_runs` makes of the values and the gates written as text.
fn written(
    aggregation: &str,
    outside: &str,
    values: &str,
    gates: &str,
) -> Result<Vec<Option<f64>>> {
    scanned(aggregation, outside, &parsed(values)?, &self::gates(gates)?)
}

#[test]
fn a_run_starts_over_after_a_false_gate_whose_position_is_outside() -> Result {
    let sums = written("sum", "null", "1 2 3 4", "1 1 0 1")?;
    assert_eq!(sums, parsed("1 3 null 4")?);
    Ok(())
}

#[test]
fn a_null_gate_ends_a_run_as_a_false_one_does() -> Result {
    let sums = written("sum", "null", "1 2 3", "1 null 1")?;
    assert_eq!(sums, parsed("1 null 3")?);
    Ok(())
}

#[test]
fn a_null_value_adds_nothing_and_is_null_but_count_gives_the_count_so_far() -> Result {
    assert_eq!(
        written("sum", "null", "1 null 2", "1 1 1")?,
        parsed("1 null 3")?
    );
    assert_eq!(
        written("count", "null", "1 null 2", "1 1 1")?,
        parsed("1 1 2")?
    );
    Ok(())
}

#[test]
fn outside_zero_gives_0_where_the_gate_is_false_or_null_and_outside_null_gives_null() -> Result {
    assert_eq!(
        written("sum", "zero", "1 2 3", "1 0 null")?,
        parsed("1 0 0")?
    );
    assert_eq!(
        written("count", "zero", "1 2 3", "1 0 null")?,
        parsed("1 0 0")?
    );
    assert_eq!(
        written("sum", "null", "1 2 3", "1 0 null")?,
        parsed("1 null null")?
    );
    Ok(())
}

#[test]
fn std_is_null_until_its_run_has_two_values() -> Result {
    let std = written("std", "null", "1 2 3 4", "1 1 0 1")?;
    assert_eq!(
        std,
        [
            None,
            Some(0.5_f64.sqrt()),
            None,
            None
        ]
    );
    Ok(())
}

#[test]
fn a_nan_poisons_the_sum_and_mean_of_its_run_and_the_next_run_starts_clean() -> Result {
    for aggregation in ["sum", "mean"] {
        let got = written(aggregation, "null", "1 nan 2 5 7", "1 1 1 0 1")?;
        assert_eq!(got.first(), Some(&Some(1.0)), "{aggregation}");
        let poisoned = got
            .get(1..3)
            .is_some_and(|run| {
                run.iter()
                    .all(|x| x.is_some_and(f64::is_nan))
            });
        assert!(poisoned, "{aggregation}: {got:?}");
        assert_eq!(got.get(3..), Some(&[None, Some(7.0)][..]), "{aggregation}");
    }
    Ok(())
}

#[test]
fn a_null_row_on_either_side_gives_a_null_row_and_empty_lists_an_empty_list() -> Result {
    let values = nullable(
        "v",
        &[
            Some(&[Some(1.0)]),
            None,
            Some(&[]),
        ],
    );
    let gates = nullable(
        "g",
        &[
            None,
            Some(&[Some(true)]),
            Some(&[]),
        ],
    );
    let sum = kernel::<CumAggRuns>(json!({ "aggregation": "sum", "outside": "null" }))?;
    let got = called(&sum, &[values, gates])?;
    let nulls = got
        .is_null()
        .iter()
        .collect::<Vec<_>>();
    assert_eq!(
        nulls,
        [
            Some(true),
            Some(true),
            Some(false)
        ]
    );
    assert_eq!(list_at(&got, 2)?, []);
    assert_eq!(got.dtype(), &list_dtype(DataType::Float64));
    Ok(())
}

#[test]
fn value_and_gate_lists_of_two_lengths_are_refused_with_both_lengths_and_no_row() -> Result {
    let values = nullable("v", &[Some(&[Some(1.0), Some(2.0)])]);
    let gates = nullable("g", &[Some(&[Some(true)])]);
    let sum = kernel::<CumAggRuns>(json!({ "aggregation": "sum", "outside": "null" }))?;
    let why = "cum_agg_runs: a row's value and gate lists differ in length (2 vs 1)";
    assert_eq!(
        refusal(called(&sum, &[values, gates])),
        Some(why.to_string())
    );
    Ok(())
}
