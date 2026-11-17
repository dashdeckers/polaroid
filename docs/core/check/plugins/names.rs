//! A group of a plugin sees blocks by their bare names, no name of the file, and every kernel.

use polars::prelude::{col, lit};
use serde_json::{Result, json};

use super::{file, keeps, kept, plugged};
use crate::check::{args, faults, node, order, set};
use crate::kernels::{scale, written};

#[test]
fn a_bare_name_inside_a_group_of_a_plugin_is_a_block_and_never_a_group_of_the_file() -> Result<()> {
    let groups = json!({ "bare": { "nodes": [node("inner", "keep", json!([]))] } });
    let mut fields = json!({ "nodes": [node("s", "kit.bare", json!([]))] });
    fields["groups"] = json!({ "keep": { "nodes": [] } });
    let pipeline = plugged(fields, groups)?;
    assert_eq!(order(&pipeline), "s s/inner");
    assert_eq!(
        faults(&pipeline),
        ["s/inner: no block or group is called `keep`"]
    );
    Ok(())
}

#[test]
fn a_group_of_a_plugin_sees_no_expression_or_value_of_the_file_and_a_use_gives_from_the_files_names()
-> Result<()> {
    let groups = json!({
        "keep": keeps(json!({ "$arg": "keep" })),
        "named": keeps(json!({ "$expr": "rate" })),
    });
    let gives = json!({ "keep": { "$expr": "rate" } });
    let fields = json!({
        "nodes": [
            node("a", "scan", json!([])),
            set(node("s", "kit.keep", json!(["a/frame"])), "with", gives),
            node("n", "kit.named", json!(["a/frame"])),
        ],
        "expressions": { "rate": { "Column": "n" } },
    });
    let pipeline = plugged(fields, groups)?;
    assert_eq!(args(&pipeline, "s/kept"), kept());
    assert_eq!(
        faults(&pipeline),
        [
            "n: `kit.named`: no expression is called 'rate'",
            "n/kept, at /predicates/0/BinaryExpr/left: no expression is called 'rate'",
            "n/frame: reads 'n/kept/frame', which is faulty",
        ]
    );
    Ok(())
}

#[test]
fn a_group_of_a_plugin_calls_a_kernel_by_its_name_as_any_node_does() -> Result<()> {
    let groups =
        json!({ "scaled": keeps(scale(json!({ "Column": "n" }), json!({ "$arg": "by" }))) });
    let pipeline = plugged(file("kit.scaled", json!({ "by": 2 })), groups)?;
    let left =
        args(&pipeline, "s/kept").map(|args| args["predicates"][0]["BinaryExpr"]["left"].clone());
    assert_eq!(left, Some(written(col("n") * lit(2.0))));
    assert_eq!(faults(&pipeline), Vec::<String>::new());
    Ok(())
}
