//! The transforms over Arrays and in queries: the container out, zero widths, dtypes refused.

use polaroid_utils::{ApplyButterworth, ApplyFft, ApplyInterp, Kernel};
use polars::prelude::*;
use serde_json::{Value, json};

use super::FS;
use crate::{
    ENGINES,
    Result,
    array_dtype,
    collected,
    expr,
    kernel,
    list_dtype,
    lists,
    refusal,
    values_at,
};

/// Returns why the kernel of `kwargs` refuses inputs of `dtypes` at plan time, or None.
fn refused<K: Kernel>(
    kwargs: Value,
    dtypes: &[DataType],
) -> Result<Option<String>> {
    let fields = dtypes
        .iter()
        .map(|dtype| Field::new("s".into(), dtype.clone()))
        .collect::<Vec<_>>();
    Ok(refusal(kernel::<K>(kwargs)?.field(&fields)))
}

#[test]
fn an_array_gives_what_the_same_list_gives_in_an_array_as_wide_as_the_output() -> Result {
    let signal = (0..32)
        .map(|i| f64::from(i % 5))
        .collect::<Vec<_>>();
    let list = lists("s", &[&signal]);
    let array = list.cast(&array_dtype(DataType::Float64, 32))?;
    let amplitude = json!({ "sample_rate": FS, "window": "hanning", "scaling": "amplitude" });
    let fft = kernel::<ApplyFft>(amplitude)?;
    let spectrum = fft.call(std::slice::from_ref(&array))?;
    assert_eq!(spectrum.dtype(), &array_dtype(DataType::Float64, 17));
    assert_eq!(
        values_at(&spectrum, 0)?,
        values_at(&fft.call(std::slice::from_ref(&list))?, 0)?
    );
    let lowpass = kernel::<ApplyButterworth>(json!({ "sample_rate": FS, "max_freq": 50.0 }))?;
    let filtered = lowpass.call(std::slice::from_ref(&array))?;
    assert_eq!(filtered.dtype(), array.dtype());
    assert_eq!(
        values_at(&filtered, 0)?,
        values_at(&lowpass.call(&[list])?, 0)?
    );
    Ok(())
}

#[test]
fn a_zero_width_array_is_refused_at_plan_time_in_every_input_at_any_depth() -> Result {
    let zero = array_dtype(DataType::Float64, 0);
    let two = array_dtype(DataType::Float64, 2);
    let fft = json!({ "sample_rate": FS });
    let lowpass = json!({ "sample_rate": FS, "max_freq": 50.0 });
    let strict = json!({ "strict": true });
    let refusals = [
        refused::<ApplyFft>(fft.clone(), std::slice::from_ref(&zero))?,
        refused::<ApplyFft>(fft.clone(), &[array_dtype(zero.clone(), 2)])?,
        refused::<ApplyFft>(fft, &[list_dtype(zero.clone())])?,
        refused::<ApplyButterworth>(lowpass, std::slice::from_ref(&zero))?,
        refused::<ApplyInterp>(
            strict.clone(),
            &[
                zero.clone(),
                two.clone(),
                two.clone(),
            ],
        )?,
        refused::<ApplyInterp>(
            strict.clone(),
            &[
                two.clone(),
                zero.clone(),
                two.clone(),
            ],
        )?,
        refused::<ApplyInterp>(strict, &[two.clone(), two, zero])?,
    ];
    for why in refusals {
        let why = why.unwrap_or_default();
        assert!(why.contains("zero-width Arrays are not supported"), "{why}");
    }
    Ok(())
}

#[test]
fn an_inner_dtype_that_is_not_a_float_is_refused_at_plan_time_naming_the_input() -> Result {
    let ints = list_dtype(DataType::Int64);
    let floats = list_dtype(DataType::Float64);
    let why = |label: &str| {
        Some(format!(
            "{label} must have a Float32 or Float64 inner dtype, got list[i64]"
        ))
    };
    let fft = json!({ "sample_rate": FS });
    assert_eq!(
        refused::<ApplyFft>(fft, std::slice::from_ref(&ints))?,
        why("apply_fft: signal_column")
    );
    let lowpass = json!({ "sample_rate": FS, "max_freq": 50.0 });
    assert_eq!(
        refused::<ApplyButterworth>(lowpass, std::slice::from_ref(&ints))?,
        why("apply_butterworth: signal_column")
    );
    let inputs = [
        [
            ints.clone(),
            floats.clone(),
            floats.clone(),
        ],
        [
            floats.clone(),
            ints.clone(),
            floats.clone(),
        ],
        [floats.clone(), floats, ints],
    ];
    for (inputs, name) in inputs.iter().zip([
        "x_column",
        "y_column",
        "xp_column",
    ]) {
        let why = why(&format!("apply_interp: {name}"));
        assert_eq!(
            refused::<ApplyInterp>(json!({ "strict": true }), inputs)?,
            why
        );
    }
    Ok(())
}

#[test]
fn transforms_chained_in_a_query_give_the_planned_dtypes_and_the_same_rows_in_both_engines()
-> Result {
    let signal = (0..64)
        .map(|i| f64::from(i % 7))
        .collect::<Vec<_>>();
    let signals = lists("signal", &[&signal, &signal]).cast(&list_dtype(DataType::Float32))?;
    let bins = (0..33)
        .map(|i| f64::from(i) * FS / 64.0)
        .collect::<Vec<_>>();
    let lowpass = json!({ "sample_rate": FS, "max_freq": 50.0 });
    let amplitude = json!({ "sample_rate": FS, "window": "hann", "scaling": "amplitude" });
    let inputs = [
        lit(lists("x", &[&bins])).first(),
        col("spectrum"),
        lit(lists("xp", &[&[10.0, 20.0, 30.0]])).first(),
    ];
    let plan = DataFrame::new_infer_height(vec![signals.into_column()])?
        .lazy()
        .with_column(expr(kernel::<ApplyButterworth>(lowpass)?, &[col("signal")]).alias("filtered"))
        .with_column(expr(kernel::<ApplyFft>(amplitude)?, &[col("filtered")]).alias("spectrum"))
        .with_column(
            expr(kernel::<ApplyInterp>(json!({ "strict": true }))?, &inputs).alias("read"),
        );
    let planned = plan
        .clone()
        .collect_schema()?;
    assert_eq!(planned.get("read"), Some(&list_dtype(DataType::Float32)));
    let in_memory = collected(plan.clone(), Engine::InMemory)?;
    for engine in ENGINES {
        let rows = collected(plan.clone(), engine)?;
        assert_eq!(rows.schema(), &planned);
        assert!(rows.equals_missing(&in_memory));
    }
    let read = in_memory
        .column("read")?
        .as_materialized_series();
    assert_eq!(values_at(read, 0)?.len(), 3);
    Ok(())
}
