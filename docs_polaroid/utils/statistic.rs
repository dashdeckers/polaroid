//! The statistics: each aggregation over a selection of values.

use polaroid_utils::{Aggregation, Empty};
use polars::prelude::*;
use serde_json::{from_value, json};

use crate::results::same;
use crate::{AGGREGATIONS, Result};

const ALL: [Aggregation; 8] = [
    Aggregation::Sum,
    Aggregation::Mean,
    Aggregation::Median,
    Aggregation::Std,
    Aggregation::Min,
    Aggregation::Max,
    Aggregation::Delta,
    Aggregation::Count,
];

#[test]
fn an_aggregation_and_empty_are_read_by_lower_case_name_and_any_other_is_refused() -> Result {
    let read: Vec<Aggregation> = from_value(json!(AGGREGATIONS))?;
    assert_eq!(read, ALL);
    assert!(from_value::<Aggregation>(json!("total")).is_err());
    assert!(from_value::<Aggregation>(json!("Sum")).is_err());
    assert_eq!(from_value::<Empty>(json!("zero"))?, Empty::Zero);
    for bogus in [
        json!("nul"),
        json!("Null"),
        json!("zeroes"),
        json!(""),
        json!(0),
    ] {
        assert!(from_value::<Empty>(bogus).is_err());
    }
    Ok(())
}

#[test]
fn on_the_values_zero_to_ten_each_statistic_gives_its_textbook_value() {
    let ramp = (0..=10)
        .map(f64::from)
        .collect::<Vec<_>>();
    let got = ALL.map(|aggregation| aggregation.apply(&ramp, Empty::Null));
    let std = 11.0_f64.sqrt();
    let expected = [
        55.0, 5.0, 5.0, std, 0.0, 10.0, 10.0, 11.0,
    ]
    .map(Some);
    assert_eq!(got, expected);
}

#[test]
fn nan_poisons_sum_mean_and_std_is_skipped_by_min_and_max_and_sorts_last_as_in_polars() -> Result {
    // Polars skips the null; the kernels never see one, since a null value drops its pair
    let column = Series::new(
        "v".into(),
        [
            Some(1.0),
            None,
            Some(f64::NAN),
            Some(3.0),
        ],
    );
    let (min, max) = (column.min::<f64>()?, column.max::<f64>()?);
    let polars = [
        Some(column.sum::<f64>()?),
        column.mean(),
        column.median(),
        column.std(1),
        min,
        max,
        max.zip(min)
            .map(|(max, min)| max - min),
        Some((column.len() - column.null_count()) as f64),
    ];
    let nan = Some(f64::NAN);
    let expected = [
        nan,
        nan,
        Some(3.0),
        nan,
        Some(1.0),
        Some(3.0),
        Some(2.0),
        Some(3.0),
    ];
    for ((aggregation, polars), expected) in ALL
        .iter()
        .zip(polars)
        .zip(expected)
    {
        let got = aggregation.apply(&[1.0, f64::NAN, 3.0], Empty::Null);
        assert!(
            same(got, expected) && same(got, polars),
            "{aggregation:?}: {got:?}"
        );
    }
    Ok(())
}

#[test]
fn values_that_are_all_nan_give_nan_for_every_statistic_but_count() {
    let values = [f64::NAN, f64::NAN];
    for aggregation in &ALL[..7] {
        let got = aggregation.apply(&values, Empty::Null);
        assert!(got.is_some_and(f64::is_nan), "{aggregation:?}");
    }
    assert_eq!(Aggregation::Count.apply(&values, Empty::Null), Some(2.0));
}

#[test]
fn std_has_ddof_one_and_is_null_below_two_values() {
    assert_eq!(
        Aggregation::Std.apply(&[1.0, 3.0], Empty::Null),
        Some(2.0_f64.sqrt())
    );
    assert_eq!(Aggregation::Std.apply(&[1.0], Empty::Zero), None);
    assert_eq!(Aggregation::Std.apply(&[], Empty::Zero), None);
}

#[test]
fn of_a_selection_of_none_every_statistic_is_null_but_count_is_zero_and_sum_follows_empty() {
    for empty in [Empty::Null, Empty::Zero] {
        for aggregation in &ALL[1..7] {
            assert_eq!(aggregation.apply(&[], empty), None, "{aggregation:?}");
        }
        assert_eq!(Aggregation::Count.apply(&[], empty), Some(0.0));
    }
    assert_eq!(Aggregation::Sum.apply(&[], Empty::Null), None);
    let zero = Aggregation::Sum.apply(&[], Empty::Zero);
    assert!(
        same(zero, Some(0.0)),
        "the sum of a selection of none is +0.0, not -0.0"
    );
}

#[test]
fn empty_changes_only_the_sum_and_only_of_a_selection_of_none() {
    for values in [&[][..], &[1.0, 2.0, 3.0]] {
        for aggregation in &ALL[1..] {
            let null = aggregation.apply(values, Empty::Null);
            assert!(
                same(null, aggregation.apply(values, Empty::Zero)),
                "{aggregation:?}"
            );
        }
    }
    for empty in [Empty::Null, Empty::Zero] {
        assert_eq!(Aggregation::Sum.apply(&[1.0, 2.0, 3.0], empty), Some(6.0));
    }
}

#[test]
fn a_sum_of_negative_zeros_is_positive_zero_and_so_is_their_mean() {
    let zeros = [-0.0, -0.0];
    assert!(same(Aggregation::Sum.apply(&zeros, Empty::Null), Some(0.0)));
    assert!(same(
        Aggregation::Mean.apply(&zeros, Empty::Null),
        Some(0.0)
    ));
}

#[test]
fn of_equal_values_min_max_and_median_keep_the_first() {
    for values in [
        [-0.0, 0.0],
        [0.0, -0.0],
        [-0.0, -0.0],
    ] {
        for aggregation in [
            Aggregation::Min,
            Aggregation::Max,
            Aggregation::Median,
        ] {
            let got = aggregation.apply(&values, Empty::Null);
            assert!(same(got, Some(values[0])), "{aggregation:?} of {values:?}");
        }
    }
}

#[test]
fn an_even_median_is_the_midpoint_of_the_two_middle_values_as_polars_has_it() -> Result {
    let cases: [(&[f64], f64); 6] = [
        (&[1.0, 2.0, 3.0, 4.0], 2.5),
        (&[0.1, 0.2, 0.3, 0.4], 0.25),
        (&[1e308, 1e308], 1e308),
        (&[-1e308, 1e308], f64::INFINITY),
        (&[1.0, f64::NEG_INFINITY], f64::NAN),
        (&[f64::INFINITY, f64::INFINITY], f64::INFINITY),
    ];
    for (values, expected) in cases {
        let got = Aggregation::Median.apply(values, Empty::Null);
        let polars = Series::new("v".into(), values).median();
        assert!(same(got, Some(expected)), "{values:?}: {got:?}");
        assert!(
            same(got, polars),
            "{values:?}: {got:?} against Polars' {polars:?}"
        );
    }
    Ok(())
}
