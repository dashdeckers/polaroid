//! The kernel `apply_interp`: `y` over `x` read off at the points `xp`, row by row.

mod dtypes;

use polaroid_utils::ApplyInterp;
use serde_json::json;

use crate::columns::lists;
use crate::results::values_at;
use crate::{Result, called, kernel, refusal};

/// Returns what `apply_interp` reads off at `xp` from one row of `x` and `y`, or why it refuses.
fn read(
    strict: bool,
    x: &[f64],
    y: &[f64],
    xp: &[f64],
) -> Result<std::result::Result<Vec<f64>, String>> {
    let inputs = [
        lists("x", &[x]),
        lists("y", &[y]),
        lists("xp", &[xp]),
    ];
    let kernel = kernel::<ApplyInterp>(json!({ "strict": strict }))?;
    Ok(match called(&kernel, &inputs) {
        Ok(column) => Ok(values_at(&column, 0)?),
        Err(error) => Err(error.to_string()),
    })
}

#[test]
fn apply_interp_reads_y_linearly_at_each_point_and_holds_the_end_values_outside_x() -> Result {
    let got = read(
        true,
        &[0.0, 1.0, 2.0],
        &[0.0, 10.0, 20.0],
        &[0.5, 1.5, 3.0, -1.0],
    )?;
    assert_eq!(got, Ok(vec![5.0, 15.0, 20.0, 0.0]));
    Ok(())
}

#[test]
fn an_empty_xp_gives_an_empty_list_but_an_empty_x_or_y_is_refused() -> Result {
    assert_eq!(read(true, &[0.0, 1.0], &[0.0, 10.0], &[])?, Ok(vec![]));
    let why = "apply_interp: a row's list is empty; a transform needs at least one sample \
        (pre-filter with list.len() to drop such rows)";
    assert_eq!(read(true, &[], &[], &[0.5])?, Err(why.into()));
    assert_eq!(read(true, &[0.0, 1.0], &[], &[0.5])?, Err(why.into()));
    Ok(())
}

#[test]
fn x_and_y_lists_of_two_lengths_are_refused_with_both_lengths() -> Result {
    let why = "apply_interp: x and y lists differ in length (3 vs 2)";
    assert_eq!(
        read(false, &[0.0, 1.0, 2.0], &[0.0, 10.0], &[0.5])?,
        Err(why.into())
    );
    Ok(())
}

#[test]
fn under_strict_an_x_that_goes_down_is_refused_with_the_pair_and_no_row() -> Result {
    let why =
        "apply_interp: x_column must be non-decreasing with strict=true, found 2 followed by 0";
    let (x, y) = ([2.0, 0.0, 1.0], [20.0, 0.0, 10.0]);
    assert_eq!(read(true, &x, &y, &[0.5, 1.5])?, Err(why.into()));
    let rows = [
        lists("x", &[&[0.0, 1.0], &[2.0, 1.0]]),
        lists("y", &[&[0.0, 1.0], &[0.0, 1.0]]),
        lists("xp", &[&[0.5]]),
    ];
    let why = refusal(called(
        &kernel::<ApplyInterp>(json!({ "strict": true }))?,
        &rows,
    ));
    let why = why.unwrap_or_default();
    assert!(
        why.contains("found 2 followed by 1") && !why.contains("row"),
        "{why}"
    );
    Ok(())
}

#[test]
fn without_strict_an_unsorted_x_gives_a_wrong_value_without_a_word() -> Result {
    let got = read(false, &[2.0, 0.0, 1.0], &[20.0, 0.0, 10.0], &[0.5, 1.5])?;
    assert_eq!(got, Ok(vec![20.0, 20.0]), "numpy gives [20, 10]");
    Ok(())
}

#[test]
fn nan_in_x_flows_into_the_output_and_strict_passes_over_it_but_not_a_descent_behind_it() -> Result
{
    let nan = f64::NAN;
    for strict in [false, true] {
        let got = read(strict, &[0.0, nan, 2.0], &[0.0, 1.0, 2.0], &[0.5, 1.5])?;
        assert!(got.is_ok_and(|got| {
            got.iter()
                .all(|value| value.is_nan())
        }));
    }
    assert_eq!(read(true, &[nan], &[1.0], &[0.5])?, Ok(vec![1.0]));
    let masked = read(
        true,
        &[0.0, 10.0, nan, 1.0, 2.0],
        &[0.0, 1.0, 2.0, 3.0, 4.0],
        &[0.5],
    )?;
    let why =
        "apply_interp: x_column must be non-decreasing with strict=true, found 10 followed by 1";
    assert_eq!(masked, Err(why.into()));
    Ok(())
}

#[test]
fn duplicate_x_values_pass_strict_and_a_point_on_them_reads_the_first_y() -> Result {
    let got = read(
        true,
        &[0.0, 1.0, 1.0, 2.0],
        &[0.0, 10.0, 20.0, 30.0],
        &[0.5, 1.0],
    )?;
    assert_eq!(got, Ok(vec![5.0, 10.0]), "numpy gives 20 at 1.0");
    Ok(())
}
