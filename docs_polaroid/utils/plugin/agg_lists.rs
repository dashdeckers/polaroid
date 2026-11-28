//! `agg_lists` through the library as an aggregation: in `group_by`, in `select` and over a key.

use polaroid_utils::AggLists;
use polars::prelude::*;
use serde_json::json;

use super::{frame, plugin};
use crate::{ENGINES, Result, collected, expr, kernel};

#[test]
fn agg_lists_through_the_library_gives_what_it_gives_in_process_in_group_by_select_and_over()
-> Result {
    let kwargs =
        json!({ "list_length": 16, "aggregation": "sum", "empty": "zero", "strict": false });
    let library = plugin::<AggLists>(&kwargs, &[col("signal")])?;
    let in_process = expr(kernel::<AggLists>(kwargs)?, &[col("signal")]);
    let rows = frame()?.lazy();
    let queries: [fn(LazyFrame, Expr) -> PolarsResult<LazyFrame>; 3] = [
        |rows, e| {
            Ok(rows
                .group_by([col("key")])
                .agg([e])
                .sort(["key"], SortMultipleOptions::default()))
        },
        |rows, e| Ok(rows.select([e])),
        |rows, e| {
            Ok(rows.select([
                col("key"),
                e.over([col("key")])?,
            ]))
        },
    ];
    for engine in ENGINES {
        for query in queries {
            let got = collected(query(rows.clone(), library.clone())?, engine)?;
            let expected = collected(query(rows.clone(), in_process.clone())?, engine)?;
            assert!(got.equals_missing(&expected), "{got} in {engine:?}");
        }
    }
    Ok(())
}
