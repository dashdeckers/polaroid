//! Two promises of every built-in block, each checked on a small pipeline in which it works.

use std::collections::BTreeSet;
use std::fs;

use polaroid_builtins::blocks;
use polaroid_core::{FrameId, Registry};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::core_tests::blocks::Scratch;
use crate::{Result, checked, node, parquet, streamed, temporary};

/// A built-in block, and the nodes of a file whose node `block` is of that block.
type Fixture = (&'static str, Value);

/// Returns a fixture for every built-in block, each reading `source`, or `file` for a source block.
fn fixtures(
    source: &Value,
    file: &str,
) -> Result<Vec<Fixture>> {
    let expr = |expr: Expr| serde_json::to_value(expr);
    let n = expr(col("n"))?;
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
    let one = |block: &'static str, args: Value| {
        let it = node("block", block, json!(["rows/frame"]), args);
        (block, json!([source, it]))
    };
    // the second input is `more`, a select of `exprs` over `rows`
    let two = |block: &'static str, exprs: Value, args: Value| {
        let more = node(
            "more",
            "select",
            json!(["rows/frame"]),
            json!({ "exprs": exprs }),
        );
        let it = node("block", block, json!(["rows/frame", "more/frame"]), args);
        (block, json!([source, more, it]))
    };
    let scan = |args: Value| {
        let it = node("block", "scan_parquet", json!([]), args);
        ("scan_parquet", json!([it]))
    };
    Ok(vec![
        scan(json!({ "path": file })),
        scan(json!({ "path": file, "each_file": true })),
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
        one("write_csv", json!({ "path": "rows.csv" })),
        one("write_parquet", json!({ "path": "rows.parquet" })),
    ])
}

/// Returns the columns the check of `nodes` found for `block/frame`, and those of its rows.
fn columns(nodes: Value) -> Result<(SchemaRef, SchemaRef)> {
    let pipeline = checked(nodes)?;
    let frame = FrameId::new("block".into(), "frame");
    let plan = pipeline
        .plans(std::slice::from_ref(&frame))
        .into_iter()
        .next()
        .ok_or("no plan")??;
    let rows = streamed(plan)?;
    Ok((
        pipeline.columns(&frame)?,
        rows.schema()
            .clone(),
    ))
}

#[test]
fn every_built_in_block_has_a_fixture() -> Result {
    // `input` and `output` are the core's own, in every registry
    let core: Vec<&str> = Registry::new(Vec::new())
        .names()
        .collect();
    let built_in: BTreeSet<&str> = Registry::new(blocks())
        .names()
        .filter(|name| !core.contains(name))
        .collect();
    let fixed: BTreeSet<&str> = fixtures(&Value::Null, "")?
        .into_iter()
        .map(|(block, _)| block)
        .collect();
    let unmatched: Vec<&&str> = built_in
        .symmetric_difference(&fixed)
        .collect();
    assert!(
        unmatched.is_empty(),
        "a block without a fixture, or the reverse: {unmatched:?}"
    );
    Ok(())
}

#[test]
fn the_columns_of_a_check_are_the_columns_of_a_run() -> Result {
    let rows = node(
        "rows",
        "rows",
        json!([]),
        json!({ "columns": { "n": [3, 1, 2, 2] } }),
    );
    let scratch = Scratch::new();
    let file = parquet(&scratch, "rows.parquet", df!("n" => [3i64, 1, 2, 2])?)?;
    for (block, nodes) in fixtures(
        &rows,
        &file
            .display()
            .to_string(),
    )? {
        let (found, ran) = columns(nodes).map_err(|error| format!("{block}: {error}"))?;
        assert_eq!(found, ran, "{block}");
    }
    Ok(())
}

/// Writes a Parquet file of `n` whose footer is sound and whose rows, after `PAR1`, are all 255.
fn broken(scratch: &Scratch) -> Result<String> {
    let path = parquet(scratch, "broken.parquet", df!("n" => [3i64, 1])?)?;
    let mut bytes = fs::read(&path)?;
    let end = bytes
        .len()
        .checked_sub(8)
        .ok_or("no footer")?;
    let length = bytes
        .get(end..end + 4)
        .ok_or("no footer")?
        .try_into()?;
    let footer = usize::try_from(u32::from_le_bytes(length))?;
    bytes
        .get_mut(4..end - footer)
        .ok_or("no rows")?
        .fill(255);
    fs::write(&path, bytes)?;
    Ok(path
        .display()
        .to_string())
}

#[test]
fn a_check_reads_no_rows_so_every_block_checks_over_a_file_whose_rows_cannot_be_read() -> Result {
    let scratch = Scratch::new();
    let broken = broken(&scratch)?;
    let gone = json!({ "path": temporary().with_extension("csv") });
    let scan = node("rows", "scan", json!([]), gone);
    for (block, nodes) in fixtures(&scan, &broken)? {
        assert_eq!(
            checked(nodes)?
                .faults()
                .next(),
            None,
            "{block}"
        );
    }
    // the file not there and the file of broken rows fail as soon as their rows are read
    let parquet = node("rows", "scan_parquet", json!([]), json!({ "path": broken }));
    for source in [scan, parquet] {
        let plan = checked(json!([source]))?
            .plans(&[FrameId::new(
                "rows".into(),
                "frame",
            )])
            .into_iter()
            .next()
            .ok_or("no plan")??;
        assert!(streamed(plan).is_err());
    }
    Ok(())
}
