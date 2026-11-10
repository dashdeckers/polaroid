//! The kernel `apply_butterworth`: a signal filtered forward and back, and what it refuses.

use polaroid_utils::{ApplyButterworth, ApplyFft, Kernel};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::transform::{FS, N, sine};
use crate::{
    ENGINES,
    Result,
    array_dtype,
    collected,
    expr,
    kernel,
    lists,
    near,
    refusal,
    values_at,
};

/// Returns the first row of `apply_butterworth` with `kwargs` over the rows `signals`.
fn filtered(
    kwargs: Value,
    signals: &[&[f64]],
) -> Result<Vec<f64>> {
    let column = kernel::<ApplyButterworth>(kwargs)?.call(&[lists("s", signals)])?;
    values_at(&column, 0)
}

/// Returns why `apply_butterworth` with `kwargs` refuses the rows `signals` when it runs, or None.
fn refused(
    kwargs: Value,
    signals: &[&[f64]],
) -> Result<Option<String>> {
    Ok(refusal(
        kernel::<ApplyButterworth>(kwargs)?.call(&[lists("s", signals)]),
    ))
}

/// Returns why `apply_butterworth` with `kwargs` refuses a column of `dtype` at plan time, or None.
fn refused_at_plan_time(
    kwargs: Value,
    dtype: DataType,
) -> Result<Option<String>> {
    let field = Field::new("s".into(), dtype);
    Ok(refusal(kernel::<ApplyButterworth>(kwargs)?.field(&[field])))
}

#[test]
fn a_lowpass_keeps_a_low_tone_and_removes_a_high_one() -> Result {
    let low = sine(5.0, 1.0, N);
    let mixed = low
        .iter()
        .zip(sine(60.0, 1.0, N))
        .map(|(low, high)| low + high)
        .collect::<Vec<_>>();
    let lowpass = filtered(json!({ "sample_rate": FS, "max_freq": 20.0 }), &[&mixed])?;
    let amplitude = json!({ "sample_rate": FS, "window": "hann", "scaling": "amplitude" });
    let spectrum = kernel::<ApplyFft>(amplitude)?.call(&[lists("f", &[&lowpass])])?;
    let spectrum = values_at(&spectrum, 0)?;
    assert!(near(spectrum.get(13), 1.0, 0.05), "5 Hz is bin 13");
    assert!(
        spectrum
            .get(154)
            .is_some_and(|bin| *bin < 1e-3),
        "60 Hz is bin 154"
    );
    Ok(())
}

#[test]
fn a_constant_passes_a_lowpass_and_a_bandpass_takes_it_out() -> Result {
    let constant = [3.0; 64];
    let lowpass = filtered(json!({ "sample_rate": FS, "max_freq": 20.0 }), &[&constant])?;
    assert!(
        lowpass
            .iter()
            .all(|sample| near(Some(sample), 3.0, 1e-9)),
        "{lowpass:?}"
    );
    let band = json!({ "sample_rate": FS, "min_freq": 10.0, "max_freq": 40.0 });
    let bandpass = filtered(band, &[&constant])?;
    assert!(
        bandpass
            .iter()
            .all(|sample| near(Some(sample), 0.0, 1e-9)),
        "{bandpass:?}"
    );
    Ok(())
}

#[test]
fn with_no_cutoff_the_signal_passes_through_as_it_came() -> Result {
    let column = kernel::<ApplyButterworth>(json!({ "sample_rate": FS }))?.call(&[lists(
        "s",
        &[&[1.0, 2.0, 3.0]],
    )])?;
    assert_eq!(values_at(&column, 0)?, [1.0, 2.0, 3.0]);
    assert_eq!(column.dtype(), &crate::list_dtype(DataType::Float64));
    Ok(())
}

#[test]
fn a_cutoff_outside_zero_to_nyquist_or_a_band_upside_down_is_refused_when_the_query_runs() -> Result
{
    let signal = sine(5.0, 1.0, N);
    let at_nyquist = json!({ "sample_rate": FS, "max_freq": FS / 2.0 });
    let why = "apply_butterworth: max_freq must be in (0, sample_rate/2 = 100), got 100";
    assert_eq!(refused(at_nyquist.clone(), &[&signal])?, Some(why.into()));
    let upside_down = json!({ "sample_rate": FS, "min_freq": 50.0, "max_freq": 10.0 });
    let why = "apply_butterworth: bandpass requires min_freq < max_freq, got 50 >= 10";
    assert_eq!(refused(upside_down.clone(), &[&signal])?, Some(why.into()));
    let list = crate::list_dtype(DataType::Float64);
    assert_eq!(refused_at_plan_time(at_nyquist, list.clone())?, None);
    assert_eq!(refused_at_plan_time(upside_down, list)?, None);
    Ok(())
}

#[test]
fn a_row_no_longer_than_the_padding_is_refused_and_a_band_doubles_the_padding() -> Result {
    let lowpass = json!({ "sample_rate": FS, "max_freq": 20.0 });
    let long = sine(5.0, 1.0, N);
    let why = "apply_butterworth: a row's signal has 12 samples but the order-4 filter needs \
        at least 13 (reflection padding; pre-filter with list.len() to drop such rows)";
    assert_eq!(refused(lowpass, &[&[1.0; 12], &long])?, Some(why.into()));
    let band = json!({ "sample_rate": FS, "min_freq": 10.0, "max_freq": 40.0 });
    let why = "apply_butterworth: a row's signal has 24 samples but the order-4 filter needs \
        at least 25 (reflection padding; pre-filter with list.len() to drop such rows)";
    assert_eq!(refused(band, &[&[1.0; 24], &long])?, Some(why.into()));
    Ok(())
}

#[test]
fn an_order_too_large_for_every_row_is_refused_by_the_rows_and_never_designed() -> Result {
    let huge = json!({ "sample_rate": FS, "max_freq": 20.0, "filter_order": 1_u64 << 40 });
    let why = "apply_butterworth: a row's signal has 512 samples but the order-1099511627776 \
        filter needs at least 3298534883329 (reflection padding; pre-filter with list.len() \
        to drop such rows)";
    assert_eq!(
        refused(huge.clone(), &[&sine(5.0, 1.0, N)])?,
        Some(why.into())
    );
    let nothing = kernel::<ApplyButterworth>(huge)?.call(&[lists("s", &[&[1.0]]).head(Some(0))])?;
    assert_eq!(nothing.len(), 0);
    Ok(())
}

#[test]
fn a_sample_rate_an_order_or_an_array_width_that_cannot_work_is_refused_at_plan_time() -> Result {
    let list = crate::list_dtype(DataType::Float64);
    let negative = json!({ "sample_rate": -1.0, "max_freq": 50.0 });
    let why = "apply_butterworth: sample_rate must be positive, got -1";
    assert_eq!(
        refused_at_plan_time(negative, list.clone())?,
        Some(why.into())
    );
    let zero = json!({ "sample_rate": FS, "max_freq": 20.0, "filter_order": 0 });
    let why = "apply_butterworth: filter_order must be at least 1, got 0";
    assert_eq!(refused_at_plan_time(zero, list)?, Some(why.into()));
    let narrow = json!({ "sample_rate": FS, "max_freq": 50.0 });
    let why = "apply_butterworth: signal_column has Array width 8 but the order-4 filter needs \
        at least 13 samples (reflection padding)";
    let array = array_dtype(DataType::Float64, 8);
    assert_eq!(refused_at_plan_time(narrow, array)?, Some(why.into()));
    Ok(())
}

#[test]
fn rows_filtered_out_before_the_filter_never_reach_it_in_both_engines() -> Result {
    let rows = lists("s", &[&[1.0; 12], &sine(5.0, 1.0, N)]);
    let lowpass = kernel::<ApplyButterworth>(json!({ "sample_rate": FS, "max_freq": 20.0 }))?;
    let plan = DataFrame::new_infer_height(vec![rows.into_column()])?
        .lazy()
        .filter(
            col("s")
                .list()
                .len()
                .gt_eq(lit(13)),
        )
        .with_column(expr(lowpass, &[col("s")]).alias("f"));
    for engine in ENGINES {
        let rows = collected(plan.clone(), engine)?;
        assert_eq!(rows.height(), 1);
        assert_eq!(
            rows.column("f")?
                .null_count(),
            0
        );
    }
    Ok(())
}
