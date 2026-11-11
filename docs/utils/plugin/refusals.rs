//! Refusals through the library: a kernel's own text at plan time and at run time, and kwargs.

use polaroid_plugin::Kernel;
use polaroid_utils::{AggLists, AggSlices, ApplyFft};
use polars::prelude::*;
use serde_json::json;

use super::{called, frame, library, plugin};
use crate::columns::{array_dtype, lists};
use crate::{ENGINES, Result, collected, kernel, refusal};

/// `pickle.dumps(kwargs, protocol=5)` in Python, of the kwargs of `agg_slices` in the test.
const PROTOCOL_5: &[u8] = b"\x80\x05\x95c\x00\x00\x00\x00\x00\x00\x00}\x94(\x8c\x0baggregation\
    \x94\x8c\x04mean\x94\x8c\x0eslices_include\x94]\x94G@\x00\x00\x00\x00\x00\x00\x00G@\x10\x00\
    \x00\x00\x00\x00\x00\x86\x94a\x8c\x0eslices_exclude\x94N\x8c\x05empty\x94\x8c\x04null\x94u.";

/// Returns how Polars words an error of the library whose message is `message`.
fn failed(message: &str) -> String {
    format!("the plugin failed with message: {message}")
}

#[test]
fn a_kernels_refusal_arrives_through_the_library_with_its_own_text_at_plan_and_at_run_time()
-> Result {
    let kwargs = json!({ "sample_rate": 100.0 });
    let fft = kernel::<ApplyFft>(kwargs.clone())?;
    let wide = lists("signal", &[&[1.0; 6]]).cast(&array_dtype(DataType::Float64, 6))?;
    let field = Field::new("signal".into(), wide.dtype().clone());
    let planned = refusal(fft.field(&[field])).ok_or("the field is not refused")?;
    let rows = DataFrame::new_infer_height(vec![wide.into()])?.lazy();
    let schema = rows
        .select([plugin::<ApplyFft>(
            &kwargs,
            &[col("signal")],
        )?])
        .collect_schema();
    assert!(refusal(schema).is_some_and(|why| why.contains(&failed(&planned))));
    let short = lists("signal", &[&[1.0, 2.0, 3.0]]);
    let ran = refusal(fft.call(std::slice::from_ref(&short))).ok_or("the call is not refused")?;
    let rows = DataFrame::new_infer_height(vec![short.into()])?.lazy();
    for engine in ENGINES {
        let query = rows
            .clone()
            .select([plugin::<ApplyFft>(
                &kwargs,
                &[col("signal")],
            )?]);
        let why = collected(query, engine)
            .err()
            .map(|error| error.to_string());
        assert!(
            why.is_some_and(|why| why.contains(&failed(&ran))),
            "{engine:?}"
        );
    }
    Ok(())
}

#[test]
fn kwargs_that_do_not_decode_are_refused_at_plan_time_naming_the_kernel_and_the_field() -> Result {
    let rows = frame()?.lazy();
    let refused = |kwargs| -> Result<Option<String>> {
        let call = plugin::<AggLists>(&kwargs, &[col("signal")])?;
        Ok(refusal(
            rows.clone()
                .select([call])
                .collect_schema(),
        ))
    };
    let typed =
        json!({ "list_length": "16", "aggregation": "sum", "empty": "zero", "strict": false });
    let why = "agg_lists: kwargs refused: list_length: decoding error: invalid type: string \"16\", \
        expected usize";
    let text = refused(typed)?.unwrap_or_default();
    assert!(text.contains(&failed(why)), "{text}");
    let missing = json!({ "aggregation": "sum", "empty": "zero", "strict": false });
    let why = "agg_lists: kwargs refused: decoding error: missing field `list_length`";
    let text = refused(missing)?.unwrap_or_default();
    assert!(text.contains(&failed(why)), "{text}");
    Ok(())
}

#[test]
fn no_kwargs_at_all_are_an_empty_dict_so_a_kernel_that_needs_some_is_refused() -> Result {
    let call = called(
        library()?,
        AggLists::NAME,
        AggLists::KIND,
        Vec::new(),
        &[col("signal")],
    )?;
    let schema = frame()?
        .lazy()
        .select([call])
        .collect_schema();
    let why = failed("agg_lists: kwargs refused: decoding error: missing field `list_length`");
    let text = refusal(schema).unwrap_or_default();
    assert!(text.contains(&why), "{text}");
    Ok(())
}

#[test]
fn kwargs_that_python_pickles_with_protocol_5_are_read_as_the_same_kernel() -> Result {
    let kwargs = json!({
        "aggregation": "mean",
        "slices_include": [[2.0, 4.0]],
        "slices_exclude": null,
        "empty": "null"
    });
    let inputs = [col("signal"), col("index")];
    let python = called(
        library()?,
        AggSlices::NAME,
        AggSlices::KIND,
        PROTOCOL_5.into(),
        &inputs,
    )?;
    let rust = plugin::<AggSlices>(&kwargs, &inputs)?;
    let rows = frame()?.lazy();
    for engine in ENGINES {
        let got = collected(
            rows.clone()
                .select([python.clone()]),
            engine,
        )?;
        let expected = collected(
            rows.clone()
                .select([rust.clone()]),
            engine,
        )?;
        assert!(got.equals_missing(&expected), "{engine:?}");
    }
    Ok(())
}
