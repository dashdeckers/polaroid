//! The arithmetic of `agg_lists`: sums added in order from +0.0, and `std` in two passes.

use super::{aggregated, kwargs};
use crate::Result;
use crate::columns::lists;
use crate::results::same;

#[test]
fn a_sum_and_a_mean_add_the_values_in_order_so_1e16_1_1_and_minus_1e16_sum_to_zero() -> Result {
    let group = lists(
        "v",
        &[
            &[1e16],
            &[1.0],
            &[1.0],
            &[-1e16],
        ],
    );
    assert_eq!(aggregated(kwargs(1, "sum"), &group)?, [Some(0.0)]);
    assert_eq!(aggregated(kwargs(1, "mean"), &group)?, [Some(0.0)]);
    Ok(())
}

#[test]
fn the_sum_and_the_mean_of_a_lone_negative_zero_are_positive_zero() -> Result {
    let group = lists("v", &[&[-0.0]]);
    for aggregation in ["sum", "mean"] {
        let got = aggregated(kwargs(1, aggregation), &group)?;
        assert!(same(got[0], Some(0.0)), "{aggregation}: {got:?}");
    }
    Ok(())
}

#[test]
fn std_takes_two_passes_so_ten_values_of_0_1_have_a_std_just_above_zero() -> Result {
    let group = lists("v", &[&[0.1][..]; 10]);
    let std = aggregated(kwargs(1, "std"), &group)?;
    assert_eq!(std, [Some(1.4628472785736255e-17)]);
    Ok(())
}
