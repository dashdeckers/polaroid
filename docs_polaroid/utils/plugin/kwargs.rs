//! Kwargs as Python pickles them: read as the same kernel, unless an object is pickled twice.

use polaroid_plugin::Kernel;
use polaroid_utils::{AggSlices, ApplyButterworth};
use polars::prelude::*;
use serde_json::{Value, json};

use super::{called, failed, frame, library, plugin};
use crate::{ENGINES, Result, collected, refusal};

/// `pickle.dumps(kwargs, protocol=5)` in Python, of the kwargs of `agg_slices` in the test.
const PROTOCOL_5: &[u8] = b"\x80\x05\x95c\x00\x00\x00\x00\x00\x00\x00}\x94(\x8c\x0baggregation\
    \x94\x8c\x04mean\x94\x8c\x0eslices_include\x94]\x94G@\x00\x00\x00\x00\x00\x00\x00G@\x10\x00\
    \x00\x00\x00\x00\x00\x86\x94a\x8c\x0eslices_exclude\x94N\x8c\x05empty\x94\x8c\x04null\x94u.";

/// The same in Python, of `apply_butterworth`'s kwargs with ints where floats are meant.
const INTEGERS: &[u8] = b"\x80\x05\x95?\x00\x00\x00\x00\x00\x00\x00}\x94(\x8c\x0bsample_rate\x94K\
    d\x8c\x08min_freq\x94N\x8c\x08max_freq\x94K\x14\x8c\x0cfilter_order\x94K\x02u.";

/// The same in Python, of `agg_slices`'s kwargs with one range `(b, b)`, `b = (2.0, "closed")`.
const TWICE: &[u8] = b"\x80\x05\x95U\x00\x00\x00\x00\x00\x00\x00}\x94(\x8c\x0baggregation\x94\x8c\
    \x04mean\x94\x8c\x0eslices_include\x94]\x94G@\x00\x00\x00\x00\x00\x00\x00\x8c\x06closed\x94\
    \x86\x94h\x06\x86\x94a\x8c\x05empty\x94\x8c\x04null\x94u.";

/// Checks that `K` reads the bytes `python` as the kernel `kwargs` describes, in both engines.
fn read_as<K: Kernel>(
    python: &[u8],
    kwargs: Value,
    inputs: &[Expr],
) -> Result {
    let python = called(library()?, K::NAME, K::KIND, python.into(), inputs)?;
    let rust = plugin::<K>(&kwargs, inputs)?;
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
        assert!(got.equals_missing(&expected), "{} in {engine:?}", K::NAME);
    }
    Ok(())
}

#[test]
fn kwargs_that_python_pickles_are_read_as_the_same_kernel_and_an_int_as_a_float() -> Result {
    let slices = json!({
        "aggregation": "mean",
        "slices_include": [[2.0, 4.0]],
        "slices_exclude": null,
        "empty": "null"
    });
    read_as::<AggSlices>(PROTOCOL_5, slices, &[col("signal"), col("index")])?;
    let lowpass =
        json!({ "sample_rate": 100.0, "min_freq": null, "max_freq": 20.0, "filter_order": 2 });
    read_as::<ApplyButterworth>(INTEGERS, lowpass, &[col("signal")])
}

#[test]
fn an_object_that_python_pickles_twice_is_refused_since_serde_pickle_cannot_read_it() -> Result {
    let inputs = [col("signal"), col("index")];
    let call = called(
        library()?,
        AggSlices::NAME,
        AggSlices::KIND,
        TWICE.into(),
        &inputs,
    )?;
    let schema = frame()?
        .lazy()
        .select([call])
        .collect_schema();
    let why = "agg_slices: kwargs refused: slices_include[0][1][1]: decoding error: recursive \
        structure found";
    let text = refusal(schema).unwrap_or_default();
    assert!(text.contains(&failed(why)), "{text}");
    Ok(())
}
