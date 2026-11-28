//! The transforms in queries: chained, both engines, and columns of several chunks or sliced.

use polaroid_plugin::Kernel;
use polaroid_utils::{ApplyButterworth, ApplyFft, ApplyInterp};
use polars::prelude::*;
use serde_json::json;

use super::FS;
use crate::columns::{list_dtype, lists, nullable};
use crate::results::values_at;
use crate::{ENGINES, Result, collected, expr, kernel};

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

#[test]
fn a_column_of_two_chunks_sliced_gives_what_the_same_rows_in_one_chunk_give() -> Result {
    let row = |shift: f64| {
        (0..32)
            .map(|i| Some(f64::from(i % 5) + shift))
            .collect::<Vec<_>>()
    };
    let holed = (0..32)
        .map(|i| (i != 4).then_some(f64::from(i % 3)))
        .collect::<Vec<_>>();
    let (a, b, c) = (row(0.0), row(1.0), row(2.0));
    let mut chunked = nullable("s", &[Some(&a), Some(&b)]);
    chunked.append(&nullable("s", &[Some(&holed), None, Some(&c)]))?;
    let sliced = chunked.slice(1, 4);
    assert_eq!(sliced.n_chunks(), 2);
    let whole = nullable(
        "s",
        &[
            Some(&b),
            Some(&holed),
            None,
            Some(&c),
        ],
    );
    let lowpass = kernel::<ApplyButterworth>(json!({ "sample_rate": FS, "max_freq": 50.0 }))?;
    let got = lowpass.call(&[sliced])?;
    assert!(got.equals_missing(&lowpass.call(&[whole])?), "{got:?}");
    Ok(())
}
