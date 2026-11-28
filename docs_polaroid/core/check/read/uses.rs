//! A use: what its `with` gives the nodes under it, and each way it is refused.

use serde_json::{Result, Value, json};

use super::{alone, at};
use crate::check::{args, checked, fault_at, node, set};

/// Returns the group `holed`, whose `s` scans the file its hole `path` names.
pub(super) fn holed() -> Value {
    json!({ "holed": { "nodes": [alone("s", "scan", json!({ "path": { "$arg": "path" } }))] } })
}

/// Returns a use `id` of the group `group` that gives `with`.
pub(super) fn use_of(
    id: &str,
    group: &str,
    with: Value,
) -> Value {
    set(node(id, group, json!([])), "with", with)
}

#[test]
fn a_use_gives_the_nodes_under_it_its_with_and_each_use_its_own() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            use_of("left", "holed", json!({ "path": "l.csv" })),
            use_of("right", "holed", json!({ "path": { "$value": "right" } })),
        ],
        "values": { "right": "r.csv" },
        "groups": holed(),
    }))?;
    // the args of a use are what it gives each hole
    assert_eq!(args(&pipeline, "right"), Some(json!({ "path": "r.csv" })));
    assert_eq!(args(&pipeline, "left/s"), Some(json!({ "path": "l.csv" })));
    assert_eq!(args(&pipeline, "right/s"), Some(json!({ "path": "r.csv" })));
    Ok(())
}

#[test]
fn a_hole_is_passed_on_through_a_use_inside_a_group() -> Result<()> {
    let mut groups = holed();
    groups["outer"] =
        json!({ "nodes": [use_of("e", "holed", json!({ "path": { "$arg": "file" } }))] });
    let pipeline = checked(json!({
        "nodes": [use_of("o", "outer", json!({ "file": "x.csv" }))],
        "groups": groups,
    }))?;
    assert_eq!(args(&pipeline, "o/e"), Some(json!({ "path": "x.csv" })));
    assert_eq!(args(&pipeline, "o/e/s"), Some(json!({ "path": "x.csv" })));
    Ok(())
}

#[test]
fn each_way_a_use_is_refused_and_a_use_has_the_first_of_its_faults() -> Result<()> {
    let mut groups = holed();
    groups["named"] =
        json!({ "nodes": [alone("k", "scan", json!({ "path": { "$value": "gone" } }))] });
    let pipeline = checked(json!({
        "nodes": [
            set(use_of("args", "holed", json!({ "tax": 1 })), "args", json!({ "path": "a.csv" })),
            use_of("faulty", "named", json!({ "tax": 1 })),
            use_of("open", "holed", json!({ "tax": 1 })),
            use_of("more", "holed", json!({ "path": "a.csv", "tax": { "$value": "gone" } })),
            use_of("gone", "holed", json!({ "path": { "$value": "gone" } })),
            use_of("top", "holed", json!({ "path": { "$arg": "p" } })),
        ],
        "groups": groups,
    }))?;
    let use_fault = |why: &str| at(None, why);
    let cases = [
        (
            "args",
            at(
                Some(""),
                "a use has no args: what it gives stands in `with`",
            ),
        ),
        ("faulty", use_fault("`named`: no value is called 'gone'")),
        (
            "open",
            use_fault("`holed` takes `path`, which is not given"),
        ),
        ("more", use_fault("`holed` takes no `tax`")),
        ("gone", use_fault("`$path`: no value is called 'gone'")),
        (
            "top",
            use_fault("`$path`: `$p` is a hole, and stands in no function or group"),
        ),
        // the nodes under a refused use are still checked one by one
        ("faulty/k", at(Some("/path"), "no value is called 'gone'")),
        ("more/s", None),
    ];
    for (id, fault) in cases {
        assert_eq!(fault_at(&pipeline, id), fault, "{id}");
    }
    // a use whose `with` does not resolve has no args
    for id in ["gone", "top"] {
        assert_eq!(args(&pipeline, id), None, "{id}");
    }
    Ok(())
}

#[test]
fn a_fault_under_a_use_names_the_node_by_its_path() -> Result<()> {
    let taxed = set(node("x", "scan", json!([])), "with", json!({ "tax": 1 }));
    let pipeline = checked(json!({
        "nodes": [use_of("left", "taxed", json!({}))],
        "groups": { "taxed": { "nodes": [taxed] } },
    }))?;
    assert_eq!(fault_at(&pipeline, "left"), None);
    assert_eq!(
        fault_at(&pipeline, "left/x"),
        at(None, "`left/x` takes no `tax`")
    );
    Ok(())
}

#[test]
fn a_node_under_a_use_is_refused_at_its_hole_with_the_use() -> Result<()> {
    let five = serde_json::to_value(polars::prelude::lit(5))?;
    let pipeline = checked(json!({
        "nodes": [
            use_of("open", "holed", json!({})),
            use_of("gone", "holed", json!({ "path": { "$value": "gone" } })),
            use_of("kind", "holed", json!({ "path": { "$expr": "five" } })),
        ],
        "expressions": { "five": five },
        "groups": holed(),
    }))?;
    let hole = |why: &str| at(Some("/path"), why);
    assert_eq!(
        fault_at(&pipeline, "open/s"),
        hole("`$path` is not given by `open`")
    );
    assert_eq!(
        fault_at(&pipeline, "gone/s"),
        hole("`$path`: what `gone` gives is faulty")
    );
    // what a use gives is checked at its place, and fails there
    assert_eq!(fault_at(&pipeline, "kind"), None);
    assert_eq!(
        fault_at(&pipeline, "kind/s"),
        hole("`$path`, given by `kind`, is no text, which `path` takes")
    );
    Ok(())
}

#[test]
fn a_hole_given_null_is_given_and_its_block_takes_or_refuses_it() -> Result<()> {
    let under = |args: Value| json!({ "nodes": [alone("k", "filter", args)] });
    let pipeline = checked(json!({
        "nodes": [
            use_of("lifted", "lifted", json!({ "x": null })),
            use_of("bare", "bare", json!({ "x": null })),
            use_of("plain", "holed", json!({ "path": null })),
        ],
        "groups": {
            "lifted": under(json!({ "predicates": [{ "Literal": { "$arg": "x" } }] })),
            "bare": under(json!({ "predicates": [{ "$arg": "x" }] })),
            "holed": holed()["holed"],
        },
    }))?;
    let literal = serde_json::to_value(polars::prelude::lit(polars::prelude::NULL))?;
    assert_eq!(fault_at(&pipeline, "lifted/k"), None);
    assert_eq!(
        args(&pipeline, "lifted/k"),
        Some(json!({ "predicates": [literal] }))
    );
    let expected = "invalid type: null, expected string or map";
    assert_eq!(
        fault_at(&pipeline, "bare/k"),
        at(Some("/predicates/0"), expected)
    );
    let expected = "invalid type: null, expected path string";
    assert_eq!(fault_at(&pipeline, "plain/s"), at(Some("/path"), expected));
    for id in ["lifted", "bare", "plain"] {
        assert_eq!(fault_at(&pipeline, id), None, "{id}");
    }
    Ok(())
}
