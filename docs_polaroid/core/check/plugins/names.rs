//! A group of a plugin sees blocks by bare names, every kernel and plugin, no name of the file.

use polars::prelude::{col, lit};
use serde_json::{Result, json};

use super::{file, keeps, kept, plugged, plugins};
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

#[test]
fn a_group_of_a_plugin_sees_no_value_of_the_file_in_its_args_or_in_enabled() -> Result<()> {
    let mut switched = keeps(json!({ "Column": "n" }));
    switched["nodes"][1]["enabled"] = json!({ "$value": "on" });
    let groups = json!({ "val": keeps(json!({ "$value": "v" })), "switched": switched });
    let fields = json!({
        "nodes": [
            node("a", "scan", json!([])),
            node("v", "kit.val", json!(["a/frame"])),
            node("e", "kit.switched", json!(["a/frame"])),
        ],
        "values": { "v": 1, "on": true },
    });
    let pipeline = plugged(fields, groups)?;
    assert_eq!(
        faults(&pipeline),
        [
            "v: `kit.val`: no value is called 'v'",
            "v/kept, at /predicates/0/BinaryExpr/left: no value is called 'v'",
            "v/frame: reads 'v/kept/frame', which is faulty",
            "e: `kit.switched`: no value is called 'on'",
            "e/kept: `enabled`: no value is called 'on'",
            "e/frame: reads 'e/kept/frame', which is faulty",
        ]
    );
    Ok(())
}

#[test]
fn a_group_of_a_plugin_calls_a_kernel_of_a_plugin_not_loaded_and_says_so_at_the_use_and_inside()
-> Result<()> {
    let off = json!({ "$kernel": "off.x", "inputs": [{ "Column": "n" }] });
    let pipeline = plugged(file("kit.k", json!({})), json!({ "k": keeps(off) }))?;
    let off = "`off.x`: the plugin `off` is found and not loaded";
    assert_eq!(
        faults(&pipeline),
        [
            format!("s: `kit.k`: {off}"),
            format!("s/kept, at /predicates/0/BinaryExpr/left: {off}"),
            "s/frame: reads 's/kept/frame', which is faulty".to_owned(),
            "top: reads 's/frame/frame', which is faulty".to_owned(),
        ]
    );
    Ok(())
}

#[test]
fn a_group_of_a_plugin_uses_the_groups_of_other_plugins_and_a_circle_across_them_is_a_fault()
-> Result<()> {
    let uses = |inner: &str| {
        json!({ "x": { "nodes": [
            node("rows", "input", json!([])),
            node("x", inner, json!(["rows/frame"])),
            node("frame", "output", json!(["x/frame"])),
        ] } })
    };
    let three = json!({ "c": keeps(json!({ "Column": "n" })) });
    let chain = [
        ("one", uses("two.x")),
        ("two", uses("three.c")),
        ("three", three),
    ];
    let pipeline = plugins(file("one.x", json!({})), chain)?;
    assert_eq!(
        order(&pipeline),
        "a s s/rows s/x s/x/rows s/x/x s/x/x/rows s/x/x/kept s/x/x/frame s/x/frame s/frame top"
    );
    assert_eq!(args(&pipeline, "s/x/x/kept"), kept());
    let circle = [
        ("one", uses("two.x")),
        ("two", uses("one.x")),
    ];
    let pipeline = plugins(file("one.x", json!({})), circle)?;
    let circle = "`one.x` uses `two.x`, which uses `one.x`";
    assert_eq!(
        faults(&pipeline),
        [
            format!("s: `one.x`: `two.x`: {circle}"),
            format!("s/x: `two.x`: {circle}"),
            format!("s/x/x: {circle}"),
            "s/x/frame: reads 's/x/x/frame', which is faulty".to_owned(),
            "s/frame: reads 's/x/frame/frame', which is faulty".to_owned(),
            "top: reads 's/frame/frame', which is faulty".to_owned(),
        ]
    );
    Ok(())
}
