//! `cum_agg_runs` inside a query: a literal on either side, both engines, and chunks.

use polaroid_utils::CumAggRuns;
use polars::prelude::*;
use serde_json::json;

use crate::columns::{lists, nullable};
use crate::results::lists_of;
use crate::{ENGINES, Result, called, collected, expr, kernel};

/// Returns the expression of `cum_agg_runs` summing `values` under `gates`, with `outside`.
fn summed(
    outside: &str,
    values: Expr,
    gates: Expr,
) -> Result<Expr> {
    let kwargs = json!({ "aggregation": "sum", "outside": outside });
    Ok(expr(kernel::<CumAggRuns>(kwargs)?, &[values, gates]))
}

/// Returns a frame of the columns `columns`.
fn frame(columns: Vec<Series>) -> Result<LazyFrame> {
    let columns = columns
        .into_iter()
        .map(Series::into_column)
        .collect();
    Ok(DataFrame::new_infer_height(columns)?.lazy())
}

#[test]
fn a_literal_gate_or_a_literal_value_is_broadcast_over_the_rows_in_both_engines() -> Result {
    let values = lists("v", &[&[1.0, 2.0], &[3.0, 4.0]]);
    let flags = [Some(true), Some(true)];
    let gates = nullable(
        "g",
        &[
            Some(&flags[..]),
            Some(&[Some(true), Some(false)][..]),
        ],
    );
    let open = lit(nullable("o", &[Some(&flags[..])])).first();
    let signal = lit(lists("s", &[&[1.0, 2.0]])).first();
    let plan = frame(vec![values, gates])?.select([
        summed("null", col("v"), open)?.alias("gate"),
        summed("null", signal, col("g"))?.alias("value"),
    ]);
    for engine in ENGINES {
        let gate = lists_of(&plan, engine, "gate")?;
        assert_eq!(
            gate,
            [
                [Some(1.0), Some(3.0)],
                [Some(3.0), Some(7.0)]
            ]
        );
        let value = lists_of(&plan, engine, "value")?;
        assert_eq!(
            value,
            [
                [Some(1.0), Some(3.0)],
                [Some(1.0), None]
            ]
        );
    }
    Ok(())
}

#[test]
fn a_query_of_many_rows_gives_the_same_rows_in_memory_and_streaming() -> Result {
    let rows = (0..2000)
        .map(|i| {
            [
                f64::from(i),
                f64::from(i) + 1.0,
                f64::from(i) + 2.0,
            ]
        })
        .collect::<Vec<_>>();
    let rows = rows
        .iter()
        .map(|row| &row[..])
        .collect::<Vec<_>>();
    let gates = lit(nullable(
        "g",
        &[Some(
            &[
                Some(true),
                Some(false),
                Some(true),
            ][..],
        )],
    ))
    .first();
    let plan =
        frame(vec![lists("v", &rows)])?.select([summed("zero", col("v"), gates)?.alias("r")]);
    let in_memory = collected(plan.clone(), Engine::InMemory)?;
    let streaming = collected(plan.clone(), Engine::Streaming)?;
    assert!(in_memory.equals_missing(&streaming));
    let last = lists_of(&plan, Engine::Streaming, "r")?;
    assert_eq!(
        last.get(1999),
        Some(&vec![
            Some(1999.0),
            Some(0.0),
            Some(2001.0)
        ])
    );
    Ok(())
}

#[test]
fn a_row_of_two_lengths_is_refused_with_one_text_however_it_is_chunked_or_run() -> Result {
    let row = [1.0, 2.0];
    let open = [Some(true), Some(true)];
    let mut values = lists("v", &[&row[..]; 1000]);
    let mut gates = nullable("g", &[Some(&open[..]); 1000]);
    let long = [1.0, 2.0, 3.0];
    for chunk in 1..4 {
        let rows = (0..1000)
            .map(|i| {
                if chunk == 3 && i == 500 {
                    &long[..]
                } else {
                    &row[..]
                }
            })
            .collect::<Vec<_>>();
        values.append(&lists("v", &rows))?;
        gates.append(&nullable("g", &[Some(&open[..]); 1000]))?;
    }
    assert_eq!(values.n_chunks(), 4);
    let chunked = frame(vec![values.clone(), gates.clone()])?;
    let rechunked = frame(vec![
        values.rechunk(),
        gates.rechunk(),
    ])?;
    let why = "cum_agg_runs: a row's value and gate lists differ in length (3 vs 2)";
    for (rows, engine) in [
        (&chunked, Engine::InMemory),
        (&rechunked, Engine::InMemory),
        (&chunked, Engine::Streaming),
    ] {
        let plan = rows
            .clone()
            .select([summed(
                "null",
                col("v"),
                col("g"),
            )?]);
        let refusal = collected(plan, engine)
            .err()
            .map(|error| error.to_string())
            .unwrap_or_default();
        assert!(
            refusal.contains(why) && !refusal.contains("at row"),
            "{refusal}"
        );
    }
    Ok(())
}

#[test]
fn a_column_of_two_chunks_sliced_gives_what_the_same_rows_in_one_chunk_give() -> Result {
    let mut chunked = lists("v", &[&[1.0, 2.0], &[3.0, 4.0]]);
    chunked.append(&lists("v", &[&[5.0, 6.0], &[7.0, 8.0]]))?;
    let sliced = chunked.slice(1, 3);
    assert_eq!(sliced.n_chunks(), 2);
    let whole = lists(
        "v",
        &[
            &[3.0, 4.0],
            &[5.0, 6.0],
            &[7.0, 8.0],
        ],
    );
    let gates = nullable(
        "g",
        &[Some(
            &[Some(true), Some(false)][..],
        )],
    );
    let sum = kernel::<CumAggRuns>(json!({ "aggregation": "sum", "outside": "zero" }))?;
    let got = called(&sum, &[sliced.clone(), gates.clone()])?;
    assert!(
        got.equals_missing(&called(&sum, &[whole, gates.clone()])?),
        "{got:?}"
    );
    let none = sliced.slice(0, 0);
    assert_eq!(
        called(
            &sum,
            &[
                none.clone(),
                gates.slice(0, 0)
            ]
        )?
        .len(),
        0
    );
    assert_eq!(called(&sum, &[none, gates])?.len(), 0);
    Ok(())
}
