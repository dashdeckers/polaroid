//! Expressions, values and groups renamed and moved, and what follows a name.

use polaroid_core::Name;
use polaroid_edit::{Edit, List, Spot, users};
use serde_json::{Value, json};

use super::{Result, after, applied, document, in_node, refused};

/// Returns a file whose nodes, named things and defaults name `clean`, `limits` and `trim`.
pub(super) fn file() -> Value {
    let most = json!({ "$value": "limits", "at": "/most" });
    let clean = json!({ "$expr": "clean", "with": { "most": { "Literal": most } } });
    json!({
        "nodes": [
            { "id": "a", "block": "filter", "args": { "predicate": clean } },
            { "id": "t", "block": "trim", "with": { "n": most } },
        ],
        "expressions": { "clean": { "$arg": "most" }, "wide": { "$expr": "clean" } },
        "values": {
            "limits": { "most": 5 },
            "on": true,
            "copy": { "$value": "limits" },
            "odd": { "$value": "limits", "with": {} },
        },
        "groups": {
            "trim": { "defaults": { "n": most }, "nodes": [
                { "id": "in", "block": "input" },
                { "id": "x", "block": "limit", "args": { "n": { "$arg": "n" } } },
            ] },
            "outer": { "nodes": [{ "id": "t", "block": "trim" }] },
        },
        "ui": {
            "tags": { "clean": ["a"], "limits": ["b"] },
            "chips": { "limits": { "x": 1 } },
            "groups": { "trim": { "chips": { "limits": { "x": 3 } } } },
            "open": { "limits": true },
            "unnamed": ["limits", "wide"],
        },
    })
}

/// Returns the edit that gives `from` the name `to`.
fn rename(
    from: &str,
    to: &str,
) -> Edit {
    Edit::RenameName(from.into(), to.into())
}

/// Returns the keys of the object `named`, in their order.
fn keys(named: &Value) -> Vec<&str> {
    named
        .as_object()
        .into_iter()
        .flat_map(|named| named.keys())
        .map(String::as_str)
        .collect()
}

#[test]
fn a_renamed_value_or_expression_is_named_anew_by_every_reference_and_stands_where_it_stood()
-> Result {
    let most = json!({ "$value": "bounds", "at": "/most" });
    let file_after = after(file(), rename("limits", "bounds"))?;
    let given = &file_after["nodes"][0]["args"]["predicate"]["with"]["most"]["Literal"];
    assert_eq!(given, &most);
    assert_eq!(file_after["nodes"][1]["with"]["n"], most);
    assert_eq!(file_after["values"]["copy"], json!({ "$value": "bounds" }));
    assert_eq!(file_after["groups"]["trim"]["defaults"]["n"], most);
    assert_eq!(keys(&file_after["values"]), ["bounds", "on", "copy", "odd"]);
    // an object the core reads as no reference keeps its text
    assert_eq!(file_after["values"]["odd"], file()["values"]["odd"]);
    let file_after = after(file(), rename("clean", "tidy"))?;
    assert_eq!(file_after["nodes"][0]["args"]["predicate"]["$expr"], "tidy");
    assert_eq!(
        file_after["expressions"]["wide"],
        json!({ "$expr": "tidy" })
    );
    assert_eq!(keys(&file_after["expressions"]), ["tidy", "wide"]);
    // an entry that names itself is there once, under its new name
    let own = json!({ "expressions": { "own": { "$expr": "own" } }, "nodes": [] });
    let file_after = after(own, rename("own", "self"))?;
    assert_eq!(
        file_after["expressions"],
        json!({ "self": { "$expr": "self" } })
    );
    Ok(())
}

#[test]
fn a_renamed_group_renames_every_card_of_it_and_came_says_where_its_nodes_stood() -> Result {
    let made = applied(file(), &rename("trim", "cut"))?;
    let (trim, cut) = (Name::from("trim"), Name::from("cut"));
    let stood = |at| {
        Some(Spot {
            list: List::Group(trim.clone()),
            at,
        })
    };
    assert_eq!(
        made.came.nodes[&List::Group(cut.clone())],
        [stood(0), stood(1)]
    );
    assert_eq!(made.came.nodes[&List::Group(trim.clone())], []);
    assert_eq!(made.came.names, [(trim, cut)]);
    let file_after = serde_json::to_value(made.document)?;
    assert_eq!(file_after["nodes"][1]["block"], "cut");
    assert_eq!(file_after["groups"]["outer"]["nodes"][0]["block"], "cut");
    assert_eq!(keys(&file_after["groups"]), ["cut", "outer"]);
    assert_eq!(keys(&file_after["ui"]["groups"]), ["cut"]);
    Ok(())
}

#[test]
fn the_users_of_a_name_are_the_users_of_its_new_name_after_a_rename_and_nothing_names_the_old_one()
-> Result {
    let mut file = file();
    file["nodes"][0]["enabled"] = json!({ "$value": "on" });
    for (from, to) in [
        ("limits", "bounds"),
        ("clean", "tidy"),
        ("on", "off"),
        ("trim", "cut"),
    ] {
        let before = users(&document(file.clone())?, &from.into());
        assert!(!before.is_empty(), "{from}");
        let renamed = applied(file.clone(), &rename(from, to))?.document;
        assert_eq!(users(&renamed, &to.into()), before);
        assert_eq!(users(&renamed, &from.into()), []);
    }
    Ok(())
}

#[test]
fn what_ui_keeps_under_a_name_moves_with_it_and_the_name_is_a_persons_from_then_on() -> Result {
    let ui = after(file(), rename("limits", "bounds"))?["ui"].take();
    assert_eq!(ui["tags"], json!({ "clean": ["a"], "bounds": ["b"] }));
    assert_eq!(ui["chips"], json!({ "bounds": { "x": 1 } }));
    assert_eq!(
        ui["groups"]["trim"]["chips"],
        json!({ "bounds": { "x": 3 } })
    );
    assert_eq!(ui["open"], json!({ "bounds": true }));
    assert_eq!(ui["unnamed"], json!(["wide"]));
    Ok(())
}

#[test]
fn a_name_the_core_refuses_is_refused_in_its_words_and_a_name_the_file_lacks_is_none() -> Result {
    assert_eq!(
        refused(file(), rename("limits", "clean"))?,
        "two things are called `clean`"
    );
    assert_eq!(refused(file(), rename("limits", ""))?, "a name is empty");
    let dotted = "the group `kit.trim` has a `.`, which only a group of a plugin has";
    assert_eq!(refused(file(), rename("trim", "kit.trim"))?, dotted);
    assert_eq!(
        refused(file(), rename("nope", "new"))?,
        "the file has nothing called `nope`"
    );
    // its own name is no other thing's, and nothing changes
    assert_eq!(
        after(file(), rename("limits", "limits"))?,
        after(file(), Edit::All(vec![]))?
    );
    Ok(())
}

#[test]
fn an_entry_is_moved_to_a_place_of_its_list_the_last_at_most() -> Result {
    let file_after = after(file(), Edit::Order("copy".into(), 0))?;
    assert_eq!(keys(&file_after["values"]), ["copy", "limits", "on", "odd"]);
    let file_after = after(file(), Edit::Order("limits".into(), 9))?;
    assert_eq!(keys(&file_after["values"]), ["on", "copy", "odd", "limits"]);
    let file_after = after(file(), Edit::Order("outer".into(), 0))?;
    assert_eq!(keys(&file_after["groups"]), ["outer", "trim"]);
    let why = refused(file(), Edit::Order("nope".into(), 0))?;
    assert_eq!(why, "the file has nothing called `nope`");
    Ok(())
}

#[test]
fn a_value_with_the_name_of_a_block_is_no_group_so_no_node_of_that_block_follows_it() -> Result {
    let args = json!({ "n": { "$value": "limit" } });
    let file = json!({
        "nodes": [{ "id": "a", "block": "limit", "args": args }],
        "values": { "limit": 5 },
    });
    assert_eq!(
        users(&document(file.clone())?, &Name::from("limit")),
        [in_node(0, "/args/n")]
    );
    let file_after = after(file, rename("limit", "cap"))?;
    assert_eq!(file_after["nodes"][0]["block"], "limit");
    assert_eq!(
        file_after["nodes"][0]["args"]["n"],
        json!({ "$value": "cap" })
    );
    Ok(())
}

#[test]
fn in_a_file_with_a_value_and_a_group_of_one_name_a_rename_is_the_values_and_the_cards_stay_with_the_group()
-> Result {
    for list in ["values", "expressions"] {
        let mut twins = json!({
            "nodes": [{ "id": "t", "block": "trim" }],
            "groups": { "trim": { "nodes": [] } },
        });
        twins[list] = json!({ "trim": 5 });
        let file_after = after(twins, rename("trim", "cap"))?;
        assert_eq!(keys(&file_after[list]), ["cap"]);
        assert_eq!(file_after["nodes"][0]["block"], "trim");
        assert_eq!(keys(&file_after["groups"]), ["trim"]);
    }
    Ok(())
}
