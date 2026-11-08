//! Reading: each node's args resolved and read into its block, and what each use gives.

mod holes;
mod uses;

use std::path::PathBuf;

use polaroid_core::Stage;
use serde_json::{Result, Value, json};

use super::{args, checked, fault_at, node, set};

/// Returns a node `id` of `block` with `args`, which reads nothing.
fn alone(
    id: &str,
    block: &str,
    args: Value,
) -> Value {
    set(node(id, block, json!([])), "args", args)
}

/// Returns a fault at stage `Args` at the arg `at`, or at none.
fn at(
    at: Option<&str>,
    why: &str,
) -> Option<(Stage, Option<String>, String)> {
    Some((Stage::Args, at.map(str::to_owned), why.to_owned()))
}

#[test]
fn a_node_is_read_with_every_name_resolved_and_keeps_its_args_and_block() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            alone("a", "scan", json!({ "path": { "$value": "rows" } })),
            alone("b", "filter", json!({ "predicates": [{ "$expr": "big" }] })),
        ],
        "values": { "rows": "in/rows.csv" },
        "expressions": { "big": { "Column": "n" } },
    }))?;
    assert_eq!(args(&pipeline, "a"), Some(json!({ "path": "in/rows.csv" })));
    let big = json!({ "predicates": [{ "Column": "n" }] });
    assert_eq!(args(&pipeline, "b"), Some(big));
    let reads = pipeline
        .block(&"a".into())
        .map(|block| {
            block
                .reads()
                .to_vec()
        });
    assert_eq!(reads, Some(vec![PathBuf::from("in/rows.csv")]));
    Ok(())
}

#[test]
fn each_way_a_node_is_faulty_alone_points_at_its_arg() -> Result<()> {
    let pipeline = checked(json!({ "nodes": [
        alone("unnamed", "scan", json!({ "path": { "$value": "gone" } })),
        alone("hole", "scan", json!({ "path": { "$arg": "x" } })),
        alone("extra", "scan", json!({ "path": "a.csv", "nope": 1 })),
        alone("unread", "scan", json!({ "path": 1 })),
        alone("invalid", "filter", json!({ "predicates": [] })),
        alone("deep", "rows", json!({ "columns": { "n": [1, "x"] } })),
    ] }))?;
    let cases = [
        ("unnamed", at(Some("/path"), "no value is called 'gone'")),
        ("hole", at(Some("/path"), "`$x` is not given")),
        ("extra", at(Some("/nope"), "there is no field `nope`")),
        (
            "unread",
            at(
                Some("/path"),
                "invalid type: integer `1`, expected a string",
            ),
        ),
        (
            "invalid",
            at(Some("/predicates"), "a filter needs a predicate"),
        ),
        (
            "deep",
            at(
                Some("/columns/n/1"),
                "invalid type: string \"x\", expected i64",
            ),
        ),
    ];
    for (id, fault) in cases {
        assert_eq!(fault_at(&pipeline, id), fault, "{id}");
    }
    Ok(())
}

#[test]
fn a_node_is_faulty_at_no_arg_for_an_extra_entry_a_panic_or_a_target() -> Result<()> {
    let save = |id: &str, block: &str, path: &str| {
        set(
            node(id, block, json!(["rows/frame"])),
            "args",
            json!({ "path": path }),
        )
    };
    let pipeline = checked(json!({ "nodes": [
        node("rows", "rows", json!([])),
        set(node("more", "scan", json!([])), "with", json!({ "tax": 1 })),
        alone("panics", "panics", json!({ "during": "deserialize" })),
        save("up", "save_csv", "out/../x"),
        save("cloud", "save_csv", "s3://bucket/x.csv"),
        save("own", "write_csv", "s3://bucket/y.csv"),
        save("apart", "save_csv", "../elsewhere"),
    ] }))?;
    let cases = [
        ("more", at(None, "`more` takes no `tax`")),
        (
            "panics",
            Some((Stage::Panic, None, "deserialize broke".to_owned())),
        ),
        // a target that steps out after a name, or that Polars would open elsewhere
        (
            "up",
            at(
                None,
                "the target `out/../x` steps out with `..` after a name",
            ),
        ),
        (
            "cloud",
            at(
                None,
                "the target `s3://bucket/x.csv` is no path on this machine",
            ),
        ),
        // a write opens its own file, so a scheme is its own affair
        ("own", None),
        ("apart", None),
    ];
    for (id, fault) in cases {
        assert_eq!(fault_at(&pipeline, id), fault, "{id}");
    }
    Ok(())
}

#[test]
fn a_fault_inside_what_a_name_puts_in_is_shown_at_the_name() -> Result<()> {
    let table = json!({ "n": ["x"] });
    let pipeline = checked(json!({
        "nodes": [
            alone("named", "rows", json!({ "columns": { "$value": "table" } })),
            set(
                alone("given", "rows", json!({ "columns": { "$arg": "c" } })),
                "with",
                json!({ "c": table }),
            ),
            alone("written", "rows", json!({ "columns": table })),
        ],
        "values": { "table": table },
    }))?;
    let pointer = |id: &str| fault_at(&pipeline, id).and_then(|(_, at, _)| at);
    for id in ["named", "given"] {
        assert_eq!(pointer(id), Some("/columns".to_owned()), "{id}");
    }
    assert_eq!(pointer("written"), Some("/columns/n/0".to_owned()));
    Ok(())
}

#[test]
fn a_node_keeps_its_args_once_they_resolve_even_if_its_block_refuses_them() -> Result<()> {
    let pipeline = checked(json!({ "nodes": [
        alone("gone", "scan", json!({ "path": { "$value": "gone" } })),
        alone("unread", "scan", json!({ "path": 1 })),
        alone("unknown", "nothing", json!({ "path": 1 })),
    ] }))?;
    assert_eq!(args(&pipeline, "gone"), None);
    assert_eq!(args(&pipeline, "unread"), Some(json!({ "path": 1 })));
    // a block the registry does not know reads nothing
    assert_eq!(args(&pipeline, "unknown"), None);
    let block = |id: &str| {
        pipeline
            .block(&id.into())
            .is_some()
    };
    assert!(!block("unread") && !block("unknown"));
    Ok(())
}
