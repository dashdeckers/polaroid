//! The rule of `cum_agg_runs` as its oracle: each position is the aggregation of its run so far.

use polaroid_utils::{Aggregation, Empty};
use serde_json::{from_value, json};

use super::{scanned, written};
use crate::{AGGREGATIONS, Result, agree, parsed};

/// The value lists of the scan: NaN, nulls, signed zeros, infinities, and sums that overflow.
const VALUES: [&str; 23] = [
    "",
    "1",
    "null",
    "nan",
    "nan 1",
    "1 nan 0.5 2",
    "1 null 2",
    "null null",
    "nan nan",
    "0 -0",
    "-0 0",
    "-0 -0",
    "1 -1 0 null nan 3 2.5 -0.5",
    "inf inf",
    "-inf -inf",
    "1 -inf",
    "-inf 3",
    "-inf inf",
    "1e308 1e308",
    "-1e308 1e308",
    "1e308 1e308 1 2",
    "1e16 10000000000000002",
    "inf 1 nan -inf null 2",
];

/// Returns gates for `n` values: all true, all false, all null, and runs that a false or null ends.
fn patterns(n: usize) -> Vec<Vec<Option<bool>>> {
    let repeat = |unit: &[Option<bool>]| {
        unit.iter()
            .copied()
            .cycle()
            .take(n)
            .collect()
    };
    let half = n / 2;
    let mut patterns = vec![
        repeat(&[Some(true)]),
        repeat(&[Some(false)]),
        repeat(&[None]),
    ];
    if n >= 2 {
        patterns.push(repeat(&[Some(true), Some(false)]));
        patterns.push(repeat(&[Some(true), None]));
        patterns.push(
            [
                vec![Some(true); half],
                vec![Some(false); n - half],
            ]
            .concat(),
        );
        patterns.push(
            [
                vec![None],
                vec![Some(true); n - 1],
            ]
            .concat(),
        );
        patterns.push(
            [
                vec![Some(true), None],
                vec![Some(true); n - 2],
            ]
            .concat(),
        );
    }
    patterns
}

/// Returns what the rule asks of `values` under `gates`, where a run is a stretch of one gate.
fn oracle(
    aggregation: Aggregation,
    values: &[Option<f64>],
    gates: &[Option<bool>],
    outside: Option<f64>,
) -> Vec<Option<f64>> {
    let mut run = Vec::new();
    let mut last = None;
    values
        .iter()
        .zip(gates)
        .map(|(value, gate)| {
            if last != Some(gate) {
                run.clear();
            }
            last = Some(gate);
            match (gate, value) {
                (Some(true), Some(value)) => {
                    run.push(*value);
                    aggregation.apply(&run, Empty::Null)
                }
                (Some(true), None) => {
                    (aggregation == Aggregation::Count).then_some(run.len() as f64)
                }
                _ => outside,
            }
        })
        .collect()
}

#[test]
fn every_position_is_the_aggregation_of_its_run_so_far_for_every_pattern_and_aggregation() -> Result
{
    for name in AGGREGATIONS {
        let aggregation: Aggregation = from_value(json!(name))?;
        for (outside, fill) in [
            ("null", None),
            ("zero", Some(0.0)),
        ] {
            for values in VALUES {
                let values = parsed(values)?;
                for gates in patterns(values.len()) {
                    let got = scanned(name, outside, &values, &gates)?;
                    let expected = oracle(aggregation, &values, &gates, fill);
                    let case = format!("{name} {outside} {values:?} {gates:?}");
                    assert!(
                        agree(&got, &expected),
                        "{case}: {got:?} against {expected:?}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn each_aggregation_and_each_outside_gives_its_own_row() -> Result {
    let values = "2 null 4 -1 nan 3";
    let mut seen: Vec<Vec<Option<f64>>> = Vec::new();
    for name in AGGREGATIONS {
        let row = written(name, "null", values, "1 1 1 1 1 1")?;
        assert!(
            !seen
                .iter()
                .any(|other| agree(other, &row)),
            "{name}"
        );
        seen.push(row);
        let null = written(name, "null", "1 2", "1 0")?;
        let zero = written(name, "zero", "1 2", "1 0")?;
        assert!(!agree(&null, &zero), "{name}");
    }
    Ok(())
}
