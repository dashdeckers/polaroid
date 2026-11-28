//! A chain of five thousand nodes through the binary: `check` and `run` end, with the rows right.

use std::fs;

use polars::prelude::col;
use serde_json::json;

use crate::{Result, Scratch, node};

#[test]
fn check_and_run_of_a_chain_of_five_thousand_nodes_end_with_the_rows_written() -> Result {
    let scratch = Scratch::new()?;
    let kept = json!({ "predicates": [serde_json::to_value(col("n").gt(1))?] });
    let mut nodes = vec![node(
        "f0",
        "table",
        json!([]),
        json!({ "rows": { "n": [1, 2, 3] } }),
    )];
    nodes.extend((1..5000).map(|n| {
        let above = json!([format!("f{}/frame", n - 1)]);
        node(&format!("f{n}"), "filter", above, kept.clone())
    }));
    nodes.push(node(
        "save",
        "write_csv",
        json!(["f4999/frame"]),
        json!({ "path": "n.csv" }),
    ));
    scratch.pipeline("plant/plant.json", json!({ "nodes": nodes }))?;
    let checked = scratch.polaroid("plant", &["check", "plant.json"])?;
    assert_eq!(checked.status, Some(0), "{}", checked.err);
    let ran = scratch.polaroid("plant", &["run", "plant.json"])?;
    assert_eq!(ran.status, Some(0), "{}", ran.err);
    let written = fs::read_to_string(
        scratch
            .0
            .join("plant/out/n.csv"),
    )?;
    assert_eq!(written, "n\n2\n3\n");
    Ok(())
}
