//! The shapes `apply_fft` takes: a power of two of at least 2, an Array narrowed, and queries.

use polaroid_plugin::Kernel;
use polaroid_utils::ApplyFft;
use polars::prelude::*;
use serde_json::json;

use crate::columns::{array_dtype, list_dtype, lists};
use crate::transform::FS;
use crate::{ENGINES, Result, collected, expr, kernel, refusal};

#[test]
fn a_signal_whose_length_is_not_a_power_of_two_of_at_least_2_is_refused() -> Result {
    let fft = kernel::<ApplyFft>(json!({ "sample_rate": FS, "window": "hann" }))?;
    let why = |samples: usize| {
        Some(format!(
            "apply_fft: a row's signal has {samples} samples; the FFT needs a power-of-two \
            length of at least 2 (pre-filter with list.len() to drop such rows)"
        ))
    };
    assert_eq!(refusal(fft.call(&[lists("s", &[&[1.0; 100]])])), why(100));
    assert_eq!(refusal(fft.call(&[lists("s", &[&[5.0]])])), why(1));
    Ok(())
}

#[test]
fn an_array_gives_an_array_of_half_its_width_and_one_and_a_width_that_cannot_work_is_refused()
-> Result {
    let fft = kernel::<ApplyFft>(json!({ "sample_rate": FS }))?;
    let planned = |width: usize| {
        let field = Field::new("s".into(), array_dtype(DataType::Float64, width));
        fft.field(&[field])
    };
    assert_eq!(planned(2)?.dtype, array_dtype(DataType::Float64, 2));
    assert_eq!(planned(32)?.dtype, array_dtype(DataType::Float64, 17));
    let why = "apply_fft: signal_column has Array width 6; the FFT needs a power-of-two length \
        of at least 2";
    assert_eq!(refusal(planned(6)), Some(why.into()));
    let pair = lists("s", &[&[1.0, 2.0], &[3.0, 4.0]]).cast(&array_dtype(DataType::Float64, 2))?;
    assert_eq!(
        fft.call(&[pair])?
            .dtype(),
        &array_dtype(DataType::Float64, 2)
    );
    Ok(())
}

#[test]
fn a_sample_rate_not_above_zero_is_refused_when_the_query_runs() -> Result {
    let fft = kernel::<ApplyFft>(json!({ "sample_rate": 0.0 }))?;
    let field = Field::new("s".into(), list_dtype(DataType::Float64));
    assert!(
        fft.field(&[field])
            .is_ok()
    );
    let why = "apply_fft: sample_rate must be positive, got 0";
    assert_eq!(
        refusal(fft.call(&[lists("s", &[&[1.0, 2.0]])])),
        Some(why.into())
    );
    Ok(())
}

#[test]
fn a_query_gives_the_same_spectra_in_memory_and_streaming() -> Result {
    let rows = (0..2000)
        .map(|i| [f64::from(i), 1.0, 0.0, -1.0])
        .collect::<Vec<_>>();
    let rows = rows
        .iter()
        .map(|row| &row[..])
        .collect::<Vec<_>>();
    let frame = DataFrame::new_infer_height(vec![lists("s", &rows).into_column()])?.lazy();
    let fft = kernel::<ApplyFft>(json!({ "sample_rate": FS, "scaling": "amplitude" }))?;
    let plan = frame.select([expr(fft, &[col("s")])]);
    let in_memory = collected(plan.clone(), Engine::InMemory)?;
    for engine in ENGINES {
        assert!(collected(plan.clone(), engine)?.equals_missing(&in_memory));
    }
    assert_eq!(in_memory.height(), 2000);
    Ok(())
}
