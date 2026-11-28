//! Each way a default is refused: a fault of its group, shown at every use.

use polaroid_core::Stage;
use serde_json::{Result, Value, json};

use super::{col, few, holes};
use crate::check::read::alone;
use crate::check::read::holes::refused;
use crate::check::read::uses::{holed, use_of};
use crate::check::{args, checked, fault, fault_at, faults};

/// The reason a default with a reference in it is refused, for the hole `one`.
const REFERENCE: &str = "`defaults`: `one` has a reference key, and a default is plain JSON";

/// Returns a group whose rows have the column `n` of the one number `$one`, with `defaults`.
fn ones(defaults: Value) -> Value {
    let args = json!({ "columns": { "n": [{ "$arg": "one" }] } });
    json!({ "defaults": defaults, "nodes": [alone("r", "rows", args)] })
}

#[test]
fn each_way_a_default_is_refused_is_a_fault_of_the_group_at_its_place_and_at_every_use()
-> Result<()> {
    let kind = "`defaults`: `one` is the text \"two\", where a number is taken";
    let cases = [
        (
            "extra",
            json!({ "one": 1, "tax": 1 }),
            "/defaults/tax",
            "`defaults` takes no `tax`",
        ),
        (
            "value",
            json!({ "one": { "$value": "v" } }),
            "/defaults/one",
            REFERENCE,
        ),
        (
            "expr",
            json!({ "one": { "$expr": "e" } }),
            "/defaults/one",
            REFERENCE,
        ),
        (
            "arg",
            json!({ "one": { "$arg": "two" } }),
            "/defaults/one",
            REFERENCE,
        ),
        (
            "kernel",
            json!({ "one": { "$kernel": "t.sum" } }),
            "/defaults/one",
            REFERENCE,
        ),
        (
            "inside",
            json!({ "one": [[{ "$value": "v" }]] }),
            "/defaults/one",
            REFERENCE,
        ),
        ("kind", json!({ "one": "two" }), "/defaults/one", kind),
    ];
    let mut groups = json!({ "wraps": { "nodes": [use_of("u", "kind", json!({}))] } });
    let mut nodes = Vec::new();
    for (name, defaults, _, _) in &cases {
        groups[*name] = ones(defaults.clone());
        nodes.push(use_of(name, name, json!({ "one": 1 })));
    }
    let pipeline = checked(json!({ "nodes": nodes, "groups": groups }))?;
    for (name, _, place, why) in cases {
        let expected = Some((place.to_owned(), why.to_owned()));
        assert_eq!(refused(&pipeline, name), expected, "{name}");
        let used = Some((Stage::Args, format!("`{name}`: {why}")));
        assert_eq!(fault(&pipeline, name), used, "{name}");
    }
    let wraps = Some(("/nodes/0".to_owned(), format!("`kind`: {kind}")));
    assert_eq!(refused(&pipeline, "wraps"), wraps, "a group that uses one");
    Ok(())
}

#[test]
fn a_wrong_default_of_a_group_that_no_node_uses_is_seen_only_in_its_holes() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [],
        "groups": { "unused": ones(json!({ "one": "two" })) },
    }))?;
    assert_eq!(faults(&pipeline), Vec::<String>::new());
    let why = "`defaults`: `one` is the text \"two\", where a number is taken";
    assert_eq!(
        refused(&pipeline, "unused"),
        Some(("/defaults/one".to_owned(), why.to_owned()))
    );
    Ok(())
}

#[test]
fn a_default_of_a_faulty_group_fills_no_use_so_nothing_refused_reaches_a_node() -> Result<()> {
    let columns = alone("r", "rows", json!({ "columns": { "$arg": "cols" } }));
    let pipeline = checked(json!({
        "nodes": [use_of("u", "look", json!({}))],
        "groups": { "look": { "defaults": { "cols": { "$value": [1] } }, "nodes": [columns] } },
    }))?;
    let why = "`look`: `defaults`: `cols` has a reference key, and a default is plain JSON";
    assert_eq!(fault(&pipeline, "u"), Some((Stage::Args, why.to_owned())));
    assert_eq!(args(&pipeline, "u"), Some(json!({})));
    let hole = Some((
        Stage::Args,
        Some("/columns".to_owned()),
        "`$cols` is not given by `u`".to_owned(),
    ));
    assert_eq!(fault_at(&pipeline, "u/r"), hole);
    Ok(())
}

#[test]
fn a_default_that_is_no_list_is_refused_where_a_list_is_taken() -> Result<()> {
    let mut groups = json!({ "few": few() });
    groups["few"]["defaults"]["ps"] = json!(5);
    let pipeline = checked(json!({ "nodes": [], "groups": groups }))?;
    let why = "`defaults`: `ps` is the number 5, where a list is taken";
    assert_eq!(
        refused(&pipeline, "few"),
        Some(("/defaults/ps".to_owned(), why.to_owned()))
    );
    Ok(())
}

#[test]
fn a_default_wrong_inside_is_seen_only_at_a_use_that_leaves_the_hole_out() -> Result<()> {
    let numbers = alone("r", "rows", json!({ "columns": { "n": { "$arg": "ns" } } }));
    let pipeline = checked(json!({
        "nodes": [
            use_of("given", "words", json!({ "ns": [1] })),
            use_of("left", "words", json!({})),
        ],
        "groups": { "words": { "defaults": { "ns": ["a"] }, "nodes": [numbers] } },
    }))?;
    let shown = holes(&pipeline, "words").map(|holes| holes["properties"]["ns"]["default"].clone());
    assert_eq!(shown, Some(json!(["a"])), "the group shows it as written");
    for id in ["given", "given/r", "left"] {
        assert_eq!(fault_at(&pipeline, id), None, "{id}");
    }
    let why = "invalid type: string \"a\", expected i64";
    let left = Some((Stage::Args, Some("/columns/n".to_owned()), why.to_owned()));
    assert_eq!(fault_at(&pipeline, "left/r"), left);
    Ok(())
}

#[test]
fn a_default_nested_deeply_is_checked_without_a_panic() -> Result<()> {
    let (mut list, mut table) = (json!(1), json!([1]));
    for _ in 0..120 {
        list = json!([list]);
        table = json!({ "t": table });
    }
    let mut groups = json!({ "few": few() });
    groups["few"]["defaults"]["keep"] = list;
    let columns = alone("r", "rows", json!({ "columns": { "$arg": "cols" } }));
    groups["table"] = json!({ "defaults": { "cols": table }, "nodes": [columns] });
    let pipeline =
        checked(json!({ "nodes": [use_of("u", "table", json!({}))], "groups": groups }))?;
    let why = "`defaults`: `keep` is a list, where an expression is taken";
    assert_eq!(
        refused(&pipeline, "few"),
        Some(("/defaults/keep".to_owned(), why.to_owned()))
    );
    let found = fault_at(&pipeline, "u/r").map(|(stage, at, _)| (stage, at));
    assert_eq!(found, Some((Stage::Args, Some("/columns".to_owned()))));
    Ok(())
}

#[test]
fn a_default_named_like_a_hole_of_another_group_is_refused_in_its_own() -> Result<()> {
    let mut groups = holed();
    groups["holed"]["defaults"] = json!({ "keep": col("n") });
    groups["few"] = few();
    let pipeline = checked(json!({ "nodes": [], "groups": groups }))?;
    let why = "`defaults` takes no `keep`";
    assert_eq!(
        refused(&pipeline, "holed"),
        Some(("/defaults/keep".to_owned(), why.to_owned()))
    );
    assert_eq!(refused(&pipeline, "few"), None);
    Ok(())
}
