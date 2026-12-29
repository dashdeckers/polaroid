//! A copy of nodes with the names they need, and the edit that pastes it.

use polaroid_core::Document;
use polaroid_edit::{Around, Edit, Fragment, List, apply, copied, pasted};
use serde_json::{Value, json};

use super::nodes::{node, wires};
use super::{Result, document, names};

/// Returns the keys of the object `named`, in their order.
fn keys(named: &Value) -> Vec<&str> {
    named
        .as_object()
        .into_iter()
        .flat_map(|named| named.keys())
        .map(String::as_str)
        .collect()
}

/// Returns the file `into` after `fragment` is pasted into its own list.
fn paste(
    into: &Document,
    fragment: &Fragment,
) -> Result<Value> {
    let edit = pasted(into, &Around::default(), &List::File, fragment);
    let after = apply(into, &Around::default(), &edit)?;
    Ok(serde_json::to_value(after.document)?)
}

#[test]
fn a_copy_takes_the_nodes_with_every_name_they_need_and_nothing_else() -> Result {
    let file = document(names::file())?;
    let filter = serde_json::to_value(copied(&file, &Around::default(), &List::File, &[0]))?;
    assert_eq!(wires(&filter["nodes"]), json!([["a", []]]));
    assert_eq!(keys(&filter["expressions"]), ["clean"]);
    assert_eq!(keys(&filter["values"]), ["limits"]);
    assert_eq!(filter.get("groups"), None);
    // a card needs its group, and the group what its defaults name
    let card = serde_json::to_value(copied(&file, &Around::default(), &List::File, &[1]))?;
    assert_eq!(card.get("expressions"), None);
    assert_eq!(keys(&card["values"]), ["limits"]);
    assert_eq!(keys(&card["groups"]), ["trim"]);
    Ok(())
}

#[test]
fn a_paste_puts_the_names_the_file_lacks_then_adds_the_nodes_under_fresh_ids() -> Result {
    let fragment = copied(
        &document(names::file())?,
        &Around::default(),
        &List::File,
        &[0, 1],
    );
    let into = document(json!({ "nodes": [node("a", "scan", json!([]))] }))?;
    let edit = pasted(&into, &Around::default(), &List::File, &fragment);
    let Edit::All(edits) = &edit else {
        return Err("a paste is several edits as one".into());
    };
    assert!(matches!(
        edits.as_slice(),
        [
            Edit::Put(..),
            Edit::Put(..),
            Edit::Put(..),
            Edit::Add(..)
        ]
    ));
    let after = paste(&into, &fragment)?;
    assert_eq!(
        wires(&after["nodes"]),
        json!([
            ["a", []],
            ["filter_1", []],
            ["t", []]
        ])
    );
    assert_eq!(after["expressions"], json!({ "clean": { "$arg": "most" } }));
    assert_eq!(after["values"], json!({ "limits": { "most": 5 } }));
    assert_eq!(
        wires(&after["groups"]["trim"]["nodes"]),
        json!([["in", []], ["x", []]])
    );
    Ok(())
}

#[test]
fn a_pasted_name_the_file_has_is_used_where_it_is_the_same_and_comes_in_under_a_free_name_else()
-> Result {
    let from = json!({
        "nodes": [{ "id": "a", "block": "select", "args": { "exprs": [{ "$expr": "wide" }] } }],
        "expressions": { "wide": { "$expr": "clean" }, "clean": { "Column": "a" } },
        "values": { "limits": 5 },
    });
    let fragment = copied(
        &document(from.clone())?,
        &Around::default(),
        &List::File,
        &[0],
    );
    let same = paste(
        &document(json!({ "nodes": [], "expressions": from["expressions"] }))?,
        &fragment,
    )?;
    assert_eq!(same["expressions"], from["expressions"]);
    assert_eq!(
        same["nodes"][0]["args"]["exprs"][0],
        json!({ "$expr": "wide" })
    );
    // `clean` is another thing here, so what named it comes in anew as well and names the new one
    let other = json!({ "wide": { "$expr": "clean" }, "clean": { "Column": "b" }, "clean_2": 1 });
    let other = paste(
        &document(json!({ "nodes": [], "expressions": other }))?,
        &fragment,
    )?;
    assert_eq!(
        keys(&other["expressions"]),
        [
            "wide", "clean", "clean_2", "wide_2", "clean_3"
        ]
    );
    assert_eq!(
        other["expressions"]["wide_2"],
        json!({ "$expr": "clean_3" })
    );
    assert_eq!(other["expressions"]["clean_3"], json!({ "Column": "a" }));
    assert_eq!(
        other["nodes"][0]["args"]["exprs"][0],
        json!({ "$expr": "wide_2" })
    );
    Ok(())
}

#[test]
fn a_pasted_wire_follows_a_pasted_node_and_is_unwired_otherwise() -> Result {
    let from = document(json!({ "nodes": [
        node("src", "scan", json!([])),
        node("a", "limit", json!(["src/frame"])),
        node("b", "join", json!(["src/frame", "a/frame", "gone/frame"])),
    ] }))?;
    let fragment = copied(&from, &Around::default(), &List::File, &[1, 2]);
    // `src` was not copied, so no wire is led to it, though it stands in the list
    let after = paste(&from, &fragment)?;
    let pasted = json!([
        ["limit_1", []],
        [
            "join_1",
            [null, "limit_1/frame"]
        ]
    ]);
    assert_eq!(wires(&after["nodes"])[3], pasted[0]);
    assert_eq!(wires(&after["nodes"])[4], pasted[1]);
    // and the `src` of another file is another node
    let other = document(json!({ "nodes": [node("src", "table", json!([]))] }))?;
    let after = paste(&other, &fragment)?;
    let pasted = json!([
        ["src", []],
        ["a", []],
        ["b", [null, "a/frame"]]
    ]);
    assert_eq!(wires(&after["nodes"]), pasted);
    Ok(())
}

#[test]
fn a_fragment_is_moved_so_that_its_top_left_lies_where_it_is_pasted() -> Result {
    let mut placed = node("a", "scan", json!([]));
    placed["ui"] = json!({ "x": 10.0, "y": 50.0, "open": true });
    let mut other = node("b", "scan", json!([]));
    other["ui"] = json!({ "x": 40.0, "y": 20.0 });
    let from = document(json!({ "nodes": [placed, other, node("c", "scan", json!([]))] }))?;
    let moved = copied(&from, &Around::default(), &List::File, &[0, 1, 2]).moved_to(100.0, 100.0);
    let moved = serde_json::to_value(moved)?;
    assert_eq!(
        moved["nodes"][0]["ui"],
        json!({ "x": 100.0, "y": 130.0, "open": true })
    );
    assert_eq!(moved["nodes"][1]["ui"], json!({ "x": 130.0, "y": 100.0 }));
    assert_eq!(moved["nodes"][2].get("ui"), None);
    Ok(())
}

#[test]
fn a_copy_takes_the_nodes_of_a_plugins_group_too() -> Result {
    let file = document(names::file())?;
    let brought = file.groups["trim"].clone();
    let nodes = serde_json::to_value(&brought.nodes)?;
    let around = Around {
        groups: [("own.trim".into(), brought)]
            .into_iter()
            .collect(),
        ..Around::default()
    };
    let places: Vec<usize> = (0..file.groups["trim"]
        .nodes
        .len())
        .collect();
    let list = List::Library("own.trim".into());
    let part = copied(&file, &around, &list, &places);
    assert_eq!(serde_json::to_value(&part.nodes)?, nodes);
    Ok(())
}
