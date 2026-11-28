//! A long chain: five thousand nodes run with the streaming engine on a test thread's small stack.

use polaroid_run::Mode;
use polars::prelude::col;
use serde_json::{Value, json};

use crate::{Result, checked, node, place, rows, text, wrote};

#[test]
fn a_chain_of_five_thousand_nodes_is_run_with_the_streaming_engine_on_a_small_stack() -> Result {
    let (_scratch, output) = place()?;
    let kept = json!({ "predicates": [serde_json::to_value(col("n").gt(0))?] });
    let mut nodes = vec![rows("f0", &[1, 2, 3])];
    nodes.extend((1..5000).map(|n| {
        let above = json!([format!("f{}/frame", n - 1)]);
        node(&format!("f{n}"), "filter", above, kept.clone())
    }));
    nodes.push(node(
        "save",
        "save_csv",
        json!(["f4999/frame"]),
        json!({ "path": "n.csv" }),
    ));
    let pipeline = checked(Value::Array(nodes))?;
    assert_eq!(wrote(&pipeline, &["save"], &output, Mode::Swap), None);
    let written = text(
        &output
            .directory()
            .join("n.csv"),
    );
    assert_eq!(written.as_deref(), Some("n\n1\n2\n3\n"));
    Ok(())
}
