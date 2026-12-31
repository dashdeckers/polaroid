//! The refusals of `apply_butterworth`: cutoffs and short rows when it runs, the rest at plan time.

use polaroid_utils::ApplyButterworth;
use polars::prelude::*;
use serde_json::{Value, json};

use crate::columns::{array_dtype, list_dtype, lists};
use crate::transform::{FS, N, sine};
use crate::{Result, called, kernel, refusal, refused};

/// Returns why `apply_butterworth` with `kwargs` refuses the rows `signals` when it runs, or None.
fn refused_when_run(
    kwargs: Value,
    signals: &[&[f64]],
) -> Result<Option<String>> {
    Ok(refusal(called(
        &kernel::<ApplyButterworth>(kwargs)?,
        &[lists("s", signals)],
    )))
}

#[test]
fn a_cutoff_outside_zero_to_nyquist_or_a_band_upside_down_is_refused_when_the_query_runs() -> Result
{
    let signal = sine(5.0, 1.0, N);
    let at_nyquist = json!({ "sample_rate": FS, "max_freq": FS / 2.0 });
    let why = "apply_butterworth: max_freq must be in (0, sample_rate/2 = 100), got 100";
    assert_eq!(
        refused_when_run(at_nyquist.clone(), &[&signal])?,
        Some(why.into())
    );
    let upside_down = json!({ "sample_rate": FS, "min_freq": 50.0, "max_freq": 10.0 });
    let why = "apply_butterworth: bandpass requires min_freq < max_freq, got 50 >= 10";
    assert_eq!(
        refused_when_run(upside_down.clone(), &[&signal])?,
        Some(why.into())
    );
    let list = list_dtype(DataType::Float64);
    assert_eq!(
        refused::<ApplyButterworth>(at_nyquist, std::slice::from_ref(&list))?,
        None
    );
    assert_eq!(refused::<ApplyButterworth>(upside_down, &[list])?, None);
    Ok(())
}

#[test]
fn a_row_no_longer_than_the_padding_is_refused_and_a_band_doubles_the_padding() -> Result {
    let lowpass = json!({ "sample_rate": FS, "max_freq": 20.0 });
    let long = sine(5.0, 1.0, N);
    let why = "apply_butterworth: a row's signal has 12 samples but the order-4 filter needs \
        at least 13 (reflection padding; pre-filter with list.len() to drop such rows)";
    assert_eq!(
        refused_when_run(lowpass, &[&[1.0; 12], &long])?,
        Some(why.into())
    );
    let band = json!({ "sample_rate": FS, "min_freq": 10.0, "max_freq": 40.0 });
    let why = "apply_butterworth: a row's signal has 24 samples but the order-4 filter needs \
        at least 25 (reflection padding; pre-filter with list.len() to drop such rows)";
    assert_eq!(
        refused_when_run(band, &[&[1.0; 24], &long])?,
        Some(why.into())
    );
    Ok(())
}

#[test]
fn an_order_too_large_for_every_row_is_refused_by_the_rows_and_a_frame_of_no_rows_passes() -> Result
{
    let huge = json!({ "sample_rate": FS, "max_freq": 20.0, "filter_order": 1_u64 << 40 });
    let why = "apply_butterworth: a row's signal has 512 samples but the order-1099511627776 \
        filter needs at least 3298534883329 (reflection padding; pre-filter with list.len() \
        to drop such rows)";
    assert_eq!(
        refused_when_run(huge.clone(), &[&sine(5.0, 1.0, N)])?,
        Some(why.into())
    );
    let nothing = called(
        &kernel::<ApplyButterworth>(huge)?,
        &[lists("s", &[&[1.0]]).head(Some(0))],
    )?;
    assert_eq!(nothing.len(), 0);
    Ok(())
}

#[test]
fn a_sample_rate_an_order_or_an_array_width_that_cannot_work_is_refused_at_plan_time() -> Result {
    let list = list_dtype(DataType::Float64);
    let negative = json!({ "sample_rate": -1.0, "max_freq": 50.0 });
    let why = "apply_butterworth: sample_rate must be positive, got -1";
    assert_eq!(
        refused::<ApplyButterworth>(negative, std::slice::from_ref(&list))?,
        Some(why.into())
    );
    let zero = json!({ "sample_rate": FS, "max_freq": 20.0, "filter_order": 0 });
    let why = "apply_butterworth: filter_order must be at least 1, got 0";
    assert_eq!(
        refused::<ApplyButterworth>(zero, &[list])?,
        Some(why.into())
    );
    let narrow = json!({ "sample_rate": FS, "max_freq": 50.0 });
    let why = "apply_butterworth: signal_column has Array width 8 but the order-4 filter needs \
        at least 13 samples (reflection padding)";
    let array = array_dtype(DataType::Float64, 8);
    assert_eq!(
        refused::<ApplyButterworth>(narrow, &[array])?,
        Some(why.into())
    );
    Ok(())
}
