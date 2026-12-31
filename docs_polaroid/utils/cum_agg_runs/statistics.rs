//! The median and `std` of `cum_agg_runs` so far, against Polars' and the crate's own statistics.

use polaroid_utils::AggSlices;
use polars::prelude::*;
use serde_json::json;

use super::{open, scanned, written};
use crate::columns::{lists, nullable, parsed};
use crate::results::{floats, near, same};
use crate::{Result, called, kernel};

#[test]
fn the_median_so_far_is_what_polars_gives_for_the_values_so_far_even_at_the_extremes() -> Result {
    let cases = [
        "1e308 1e308",
        "-1e308 -1e308",
        "1 -inf",
        "-inf 3",
        "inf inf",
        "-inf -inf",
        "-1e308 1e308",
        "1 inf",
    ];
    for values in cases {
        let values = parsed(values)?;
        let got = scanned("median", "null", &values, &open(values.len()))?;
        for (k, got) in got
            .iter()
            .enumerate()
        {
            let polars = Series::new("v".into(), &values[..=k]).median();
            assert!(
                same(*got, polars),
                "{values:?} up to {k}: {got:?} against {polars:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn the_std_so_far_tracks_polars_std_on_ordinary_data() -> Result {
    let values = (0..60)
        .map(|i| Some(1e6 + 1000.0 * (1.7 * f64::from(i)).sin()))
        .collect::<Vec<_>>();
    let got = scanned("std", "null", &values, &open(values.len()))?;
    for k in 1..values.len() {
        let polars = Series::new("v".into(), &values[..=k])
            .std(1)
            .ok_or("Polars gave no std")?;
        assert!(
            near(
                got.get(k)
                    .copied()
                    .flatten()
                    .as_ref(),
                polars,
                1e-12
            ),
            "{k}"
        );
    }
    Ok(())
}

#[test]
fn the_last_std_of_a_run_is_what_agg_slices_gives_and_distinct_values_never_give_zero() -> Result {
    let std = kernel::<AggSlices>(json!({ "aggregation": "std", "empty": "null" }))?;
    for values in [
        "1e308 1e308",
        "1e16 10000000000000002",
        "1 2 3",
        "1e-8 2e-8",
    ] {
        let parsed = parsed(values)?;
        let indices = (0..parsed.len())
            .map(|i| i as f64)
            .collect::<Vec<_>>();
        let along = called(
            &std,
            &[
                nullable("v", &[Some(&parsed)]),
                lists("i", &[&indices]),
            ],
        )?;
        let scan = scanned("std", "null", &parsed, &open(parsed.len()))?;
        let along = floats(&along)?;
        assert!(
            same(
                scan.last()
                    .copied()
                    .flatten(),
                along
                    .first()
                    .copied()
                    .flatten()
            ),
            "{values}"
        );
    }
    let distinct = written("std", "null", "1e16 10000000000000002", "1 1")?;
    let polars = Series::new("v".into(), [1e16, 1e16 + 2.0])
        .std(1)
        .ok_or("Polars gave no std")?;
    assert!(near(
        distinct
            .get(1)
            .copied()
            .flatten()
            .as_ref(),
        polars,
        1e-12
    ));
    assert!(
        distinct
            .get(1)
            .copied()
            .flatten()
            .is_some_and(|std| std > 0.0)
    );
    Ok(())
}
