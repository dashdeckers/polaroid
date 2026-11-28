//! The ranges: how kwargs write them, and which indices each one takes in.

use polaroid_utils::{Bound, Range};
use serde_json::{from_value, json};

use crate::Result;

#[test]
fn a_range_is_two_values_that_are_closed_or_two_bounds_each_with_its_mode() -> Result {
    let closed = Range {
        lower: (2.0, Bound::Closed),
        upper: (4.0, Bound::Closed),
    };
    assert_eq!(from_value::<Range>(json!([2.0, 4.0]))?, closed);
    assert_eq!(from_value::<Range>(json!([2, 4]))?, closed);
    let bounded = json!([[2.0, "closed"], [4.0, "open"]]);
    let half_open = Range {
        lower: (2.0, Bound::Closed),
        upper: (4.0, Bound::Open),
    };
    assert_eq!(from_value::<Range>(bounded)?, half_open);
    Ok(())
}

#[test]
fn a_mode_other_than_closed_or_open_is_refused() {
    let typo = json!([[0.0, "clsoed"], [1.0, "open"]]);
    assert!(from_value::<Range>(typo).is_err());
}

#[test]
fn a_closed_bound_takes_in_its_value_and_an_open_bound_leaves_it_out() -> Result {
    let range: Range = from_value(json!([[2.0, "closed"], [4.0, "open"]]))?;
    let taken = [1.0, 2.0, 3.0, 4.0, 5.0].map(|index| range.contains(index));
    assert_eq!(
        taken,
        [
            false, true, true, false, false
        ]
    );
    let open: Range = from_value(json!([[2.0, "open"], [4.0, "closed"]]))?;
    assert_eq!([2.0, 4.0].map(|index| open.contains(index)), [false, true]);
    Ok(())
}

#[test]
fn a_closed_range_from_a_value_to_itself_takes_in_that_value_alone() -> Result {
    let point: Range = from_value(json!([
        [1.0, "closed"],
        [1.0, "closed"]
    ]))?;
    assert_eq!(
        [0.0, 1.0, 2.0].map(|index| point.contains(index)),
        [false, true, false]
    );
    Ok(())
}

#[test]
fn infinite_bounds_take_in_every_index_but_nan_and_a_nan_bound_takes_in_none() {
    let everything = Range {
        lower: (f64::NEG_INFINITY, Bound::Closed),
        upper: (f64::INFINITY, Bound::Closed),
    };
    let indices = [
        f64::NEG_INFINITY,
        0.0,
        f64::INFINITY,
        f64::NAN,
    ];
    assert_eq!(
        indices.map(|index| everything.contains(index)),
        [true, true, true, false]
    );
    let nan = Range {
        lower: (f64::NAN, Bound::Closed),
        upper: (1.0, Bound::Closed),
    };
    assert!(!nan.contains(0.0) && !nan.contains(1.0));
}

#[test]
fn a_range_whose_lower_value_is_above_its_upper_takes_in_none() -> Result {
    let inverted: Range = from_value(json!([2.0, 0.0]))?;
    assert_eq!(
        [0.0, 1.0, 2.0].map(|index| inverted.contains(index)),
        [false; 3]
    );
    Ok(())
}
