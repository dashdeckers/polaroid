//! The kernel `apply_butterworth`: a signal filtered forward and back, each row on its own.

mod refusals;

use polaroid_utils::{ApplyButterworth, ApplyFft};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::columns::{list_dtype, lists};
use crate::results::{near, values_at};
use crate::transform::{FS, N, sine};
use crate::{ENGINES, Result, called, collected, expr, kernel};

/// Returns the first row of `apply_butterworth` with `kwargs` over the rows `signals`.
fn filtered(
    kwargs: Value,
    signals: &[&[f64]],
) -> Result<Vec<f64>> {
    let column = called(&kernel::<ApplyButterworth>(kwargs)?, &[lists("s", signals)])?;
    values_at(&column, 0)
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
    let spectrum = called(&kernel::<ApplyFft>(amplitude)?, &[lists("f", &[&lowpass])])?;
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
fn a_highpass_takes_out_a_constant_and_keeps_a_tone_well_above_its_cutoff() -> Result {
    let tone = sine(50.0, 1.0, N);
    let raised = tone
        .iter()
        .map(|sample| 3.0 + sample)
        .collect::<Vec<_>>();
    let highpass = filtered(json!({ "sample_rate": FS, "min_freq": 10.0 }), &[&raised])?;
    for (got, expected) in highpass
        .iter()
        .zip(&tone)
        .skip(N / 4)
        .take(N / 2)
    {
        assert!(near(Some(got), *expected, 1e-4), "{got} against {expected}");
    }
    Ok(())
}

#[test]
fn a_rows_result_does_not_depend_on_the_rows_before_it() -> Result {
    let lowpass = json!({ "sample_rate": FS, "max_freq": 20.0 });
    let row = sine(5.0, 1.0, N);
    let alone = filtered(lowpass.clone(), &[&row])?;
    let rows = lists(
        "s",
        &[
            &sine(60.0, 2.0, N),
            &[9.0; 64],
            &row,
        ],
    );
    let column = called(&kernel::<ApplyButterworth>(lowpass)?, &[rows])?;
    assert_eq!(values_at(&column, 2)?, alone);
    Ok(())
}

#[test]
fn with_no_cutoff_the_signal_passes_through_as_it_came() -> Result {
    let column = called(
        &kernel::<ApplyButterworth>(json!({ "sample_rate": FS }))?,
        &[lists(
            "s",
            &[&[1.0, 2.0, 3.0]],
        )],
    )?;
    assert_eq!(values_at(&column, 0)?, [1.0, 2.0, 3.0]);
    assert_eq!(column.dtype(), &list_dtype(DataType::Float64));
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
