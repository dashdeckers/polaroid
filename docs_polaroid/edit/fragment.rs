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
            ["a_2", []],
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
    let mut fragment = copied(
        &document(from.clone())?,
        &Around::default(),
        &List::File,
        &[0],
    );
    // what is pasted is of another file
    fragment.from = None;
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
fn a_pasted_wire_follows_a_pasted_node_or_the_node_it_read_where_it_was_copied_else_it_is_let_go()
-> Result {
    let from = document(json!({ "nodes": [
        node("src", "scan", json!([])),
        node("a", "limit", json!(["src/frame"])),
        node("b", "join", json!(["src/frame", "a/frame", "gone/frame"])),
    ] }))?;
    let mut fragment = copied(&from, &Around::default(), &List::File, &[1, 2]);
    // `src` was not copied and stands where the two were copied; `gone` does not
    let after = paste(&from, &fragment)?;
    let pasted = json!([
        ["a_2", ["src/frame"]],
        [
            "b_2",
            ["src/frame", "a_2/frame"]
        ]
    ]);
    assert_eq!(wires(&after["nodes"])[3], pasted[0]);
    assert_eq!(wires(&after["nodes"])[4], pasted[1]);
    // copied in a group of the same file, `src` is a node of that group
    fragment.from = Some(List::Group("trim".into()));
    let after = paste(&from, &fragment)?;
    assert_eq!(wires(&after["nodes"])[3], json!(["a_2", []]));
    // and the `src` of another file is another node
    fragment.from = None;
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
fn nodes_pasted_as_a_new_group_get_the_ends_that_a_group_made_of_them_has() -> Result {
    let from = document(json!({ "nodes": [
        node("src", "scan", json!([])),
        node("a", "limit", json!(["src/frame"])),
        node("b", "limit", json!(["a/frame"])),
    ] }))?;
    let around = Around {
        blocks: [("limit".to_owned(), vec!["frame".to_owned()])].into(),
        ..Around::default()
    };
    let kept = |list: &List, fragment: &Fragment| -> Result<Value> {
        let edit = pasted(&from, &around, list, fragment);
        Ok(serde_json::to_value(
            apply(&from, &around, &edit)?.document,
        )?)
    };
    let list = List::Group("pair".into());
    let after = kept(&list, &copied(&from, &around, &List::File, &[1, 2]))?;
    let ends = json!([
        ["in_1", []],
        ["a", ["in_1/frame"]],
        ["b", ["a/frame"]],
        ["out_1", ["b/frame"]],
    ]);
    assert_eq!(wires(&after["groups"]["pair"]["nodes"]), ends);
    assert_eq!(
        wires(&after["nodes"])
            .as_array()
            .map(Vec::len),
        Some(3)
    );

    // the ends that are copied along are those of the new group
    let grouped = document(after)?;
    let all = copied(&grouped, &around, &list, &[0, 1, 2, 3]);
    let after = kept(&List::Group("again".into()), &all)?;
    assert_eq!(wires(&after["groups"]["again"]["nodes"]), ends);
    Ok(())
}

#[test]
fn an_end_of_a_group_is_not_pasted_into_the_file() -> Result {
    let from = document(json!({ "nodes": [], "groups": { "keep": { "nodes": [
        node("rows", "input", json!([])),
        node("a", "limit", json!(["rows/frame"])),
        node("b", "limit", json!(["a/frame"])),
        node("written", "output", json!(["b/frame"])),
    ] } } }))?;
    let list = List::Group("keep".into());
    let whole = copied(&from, &Around::default(), &list, &[0, 1, 2, 3]);
    let after = paste(&from, &whole)?;
    assert_eq!(
        wires(&after["nodes"]),
        json!([["a", []], ["b", ["a/frame"]]])
    );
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
        json!({ "x": 100, "y": 130, "open": true })
    );
    assert_eq!(moved["nodes"][1]["ui"], json!({ "x": 130, "y": 100 }));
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

#[test]
fn a_copy_keeps_the_id_of_its_node_with_a_number_from_two_where_that_is_taken() -> Result {
    let file = document(json!({ "nodes": [node("tones", "scan", json!([]))] }))?;
    let fragment = copied(&file, &Around::default(), &List::File, &[0]);
    let once = document(paste(&file, &fragment)?)?;
    let twice = paste(&once, &fragment)?;
    let ids = json!([
        ["tones", []],
        ["tones_2", []],
        ["tones_3", []]
    ]);
    assert_eq!(wires(&twice["nodes"]), ids);
    Ok(())
}

#[test]
fn a_paste_uses_what_an_earlier_one_brought_and_so_does_what_names_it() -> Result {
    let from = document(json!({
        "nodes": [{ "id": "a", "block": "select", "args": { "exprs": [{ "$expr": "wide" }] } }],
        "expressions": { "wide": { "$expr": "clean" }, "clean": { "Column": "a" } },
    }))?;
    let mut fragment = copied(&from, &Around::default(), &List::File, &[0]);
    fragment.from = None;
    // both names are something else in this file, and `wide` stands before what it names
    let into = document(json!({
        "nodes": [],
        "expressions": { "wide": { "Column": "c" }, "clean": { "Column": "b" } },
    }))?;
    let once = paste(&into, &fragment)?;
    assert_eq!(
        keys(&once["expressions"]),
        [
            "wide", "clean", "wide_2", "clean_2"
        ]
    );
    let twice = paste(&document(once.clone())?, &fragment)?;
    assert_eq!(twice["expressions"], once["expressions"]);
    assert_eq!(twice["nodes"][1]["args"], once["nodes"][0]["args"]);
    Ok(())
}

#[test]
fn a_group_is_the_same_wherever_its_nodes_lie() -> Result {
    let mut file = names::file();
    let mut fragment = copied(
        &document(file.clone())?,
        &Around::default(),
        &List::File,
        &[1],
    );
    fragment.from = None;
    file["groups"]["trim"]["nodes"][1]["ui"] = json!({ "x": 30, "open": true });
    let into = document(file.clone())?;
    let after = paste(&into, &fragment)?;
    assert_eq!(after["groups"], serde_json::to_value(&into.groups)?);
    assert_eq!(after["nodes"][2]["block"], "trim");
    // a group that does something else is another one
    file["groups"]["trim"]["nodes"][1]["args"] = json!({ "n": 3 });
    let after = paste(&document(file)?, &fragment)?;
    assert_eq!(after["nodes"][2]["block"], "trim_2");
    Ok(())
}

#[test]
fn in_the_file_it_was_copied_from_a_pasted_name_is_what_the_file_has_under_it_by_then() -> Result {
    let named = |expressions| {
        document(json!({
            "nodes": [{ "id": "a", "block": "select", "args": { "exprs": [{ "$expr": "wide" }] } }],
            "expressions": expressions,
        }))
    };
    let from = named(json!({ "wide": { "$expr": "clean" }, "clean": { "Column": "a" } }))?;
    let fragment = copied(&from, &Around::default(), &List::File, &[0]);
    // `clean` is changed and gone in turn, and is not brought where nothing names it any more
    for expressions in [
        json!({ "wide": { "$expr": "clean" }, "clean": { "Column": "b" } }),
        json!({ "wide": { "Column": "c" } }),
    ] {
        let after = paste(&named(expressions.clone())?, &fragment)?;
        assert_eq!(after["expressions"], expressions);
        assert_eq!(after["nodes"][1]["args"], after["nodes"][0]["args"]);
    }
    // what the file lacks by then is brought again
    let after = paste(&document(json!({ "nodes": [] }))?, &fragment)?;
    assert_eq!(keys(&after["expressions"]), ["wide", "clean"]);
    Ok(())
}

#[test]
fn what_is_kept_of_a_copied_node_is_kept_of_its_copy() -> Result {
    let from = document(json!({
        "nodes": [node("a", "scan", json!([])), node("b", "scan", json!([]))],
        "keep": ["b/frame", "a/frame"],
    }))?;
    let fragment = copied(&from, &Around::default(), &List::File, &[0]);
    assert_eq!(serde_json::to_value(&fragment)?["keep"], json!(["a/frame"]));
    let after = paste(&from, &fragment)?;
    assert_eq!(
        after["keep"],
        json!([
            "b/frame",
            "a/frame",
            "a_2/frame"
        ])
    );
    // a group keeps no frame
    let group = List::Group("part".into());
    let edit = pasted(&from, &Around::default(), &group, &fragment);
    let after = apply(&from, &Around::default(), &edit)?;
    assert_eq!(after.document.keep, from.keep);
    Ok(())
}
