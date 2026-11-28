//! A small pipeline for every built-in block, in which it works over a source or over files.

use std::path::Path;

use polars::prelude::*;
use serde_json::{Value, json};

use crate::{Result, node};

/// Returns the nodes of a file for every built-in block, the last of `block`, reading `source`.
pub(super) fn fixtures(
    source: &Value,
    files: &Path,
) -> Result<Vec<Value>> {
    let expr = |expr: Expr| serde_json::to_value(expr);
    let n = expr(col("n"))?;
    let text = expr(col("n").cast(DataType::String))?;
    let txt = expr(lit("txt"))?;
    let m = expr((col("n") * lit(10)).alias("m"))?;
    let half = expr((col("n") / lit(2)).alias("half"))?;
    let big = expr(col("n").gt(lit(1)))?;
    let odd = expr((col("n") % lit(2)).alias("odd"))?;
    let sum = expr(
        col("n")
            .sum()
            .alias("sum"),
    )?;
    let mean = expr(
        col("n")
            .mean()
            .alias("mean"),
    )?;
    let point = expr(
        as_struct(vec![
            col("n").alias("x"),
            (col("n") * lit(10)).alias("y"),
        ])
        .alias("point"),
    )?;
    let list = expr(
        col("n")
            .implode(true)
            .alias("list"),
    )?;
    // an index of whole numbers in order, 0 to the last row
    let index = expr(int_range(lit(0), len(), 1, DataType::Int64).alias("i"))?;
    let i = expr(col("i"))?;
    let first = expr(element().first())?;
    let m_column = expr(col("m"))?;
    let list_column = expr(col("list"))?;
    let one = |block: &str, args: Value| {
        let it = node("block", block, json!(["rows/frame"]), args);
        json!([source, it])
    };
    // the second input is `more`, a select of `exprs` over `rows`
    let two = |block: &str, exprs: Value, args: Value| {
        let more = node(
            "more",
            "select",
            json!(["rows/frame"]),
            json!({ "exprs": exprs }),
        );
        let it = node("block", block, json!(["rows/frame", "more/frame"]), args);
        json!([source, more, it])
    };
    // the block reads `more`, `rows` with the columns of `exprs` added
    let over = |block: &str, exprs: Value, args: Value| {
        let more = node(
            "more",
            "with_columns",
            json!(["rows/frame"]),
            json!({ "exprs": exprs }),
        );
        let it = node("block", block, json!(["more/frame"]), args);
        json!([source, more, it])
    };
    // a source reads `file` in `files`
    let scan = |block: &str, file: &str, mut args: Value| {
        args["path"] = json!(
            files
                .join(file)
                .display()
                .to_string()
        );
        json!([node(
            "block",
            block,
            json!([]),
            args
        )])
    };
    Ok(vec![
        scan("scan_parquet", "rows.parquet", json!({})),
        scan("scan_parquet", "parts", json!({ "each_file": true })),
        scan(
            "scan_csv",
            "rows.csv",
            json!({ "schema_overrides": { "n": "Int64" } }),
        ),
        scan(
            "read_excel",
            "rows.xlsx",
            json!({ "schema_overrides": { "n": "Int64" } }),
        ),
        json!([node(
            "block",
            "table",
            json!([]),
            json!({ "rows": { "n": [3, 1, 2, 2] } })
        )]),
        one("with_columns", json!({ "exprs": [half] })),
        one("select", json!({ "exprs": [half, n] })),
        one("filter", json!({ "predicates": [big] })),
        one("group_by", json!({ "by": [odd], "aggs": [sum, mean] })),
        two(
            "join",
            json!([n, m]),
            json!({ "left_on": [n], "right_on": [n] }),
        ),
        two(
            "concat",
            json!([n, m]),
            json!({ "options": { "diagonal": true } }),
        ),
        two("concat_horizontal", json!([m]), json!({})),
        one(
            "sort",
            json!({ "by": [n], "options": { "descending": [true] } }),
        ),
        one("top_k", json!({ "k": 2, "by": [n] })),
        one("bottom_k", json!({ "k": 2, "by": [n] })),
        one("unique", json!({})),
        one("limit", json!({ "n": 2 })),
        one("tail", json!({ "n": 2 })),
        one("slice", json!({ "offset": 1, "length": 2 })),
        one("rename", json!({ "mapping": { "n": "renamed" } })),
        over("drop", json!([m]), json!({ "columns": [n] })),
        one("drop_nulls", json!({})),
        one("with_row_index", json!({})),
        over("unnest", json!([point]), json!({})),
        over(
            "explode",
            json!([list]),
            json!({ "columns": [list_column] }),
        ),
        over(
            "unpivot",
            json!([m]),
            json!({ "on": [m_column], "index": [n] }),
        ),
        over(
            "rolling",
            json!([index]),
            json!({ "index_column": i, "period": "2i", "aggs": [sum] }),
        ),
        over(
            "group_by_dynamic",
            json!([index]),
            json!({ "index_column": i, "every": "2i", "aggs": [sum], "include_boundaries": true }),
        ),
        over(
            "pivot",
            json!([odd]),
            json!({ "on": { "Column": "odd" }, "on_columns": [0, 1], "values": [n],
                    "aggregate_function": first }),
        ),
        one("write_csv", json!({ "path": "rows.csv" })),
        one("write_parquet", json!({ "path": "rows.parquet" })),
        one(
            "write_files",
            json!({ "directory": "rows", "name": n, "content": text, "extension": txt }),
        ),
    ])
}

/// Returns the block of a fixture, which is that of its last node.
pub(super) fn block(nodes: &Value) -> &str {
    nodes
        .as_array()
        .and_then(|nodes| nodes.last())
        .and_then(|last| last["block"].as_str())
        .unwrap_or_default()
}
