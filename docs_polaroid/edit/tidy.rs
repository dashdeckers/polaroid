//! What an edit takes along: what a `with` or a default gave a hole that is gone, and what `ui`
//! kept of a name.

use polaroid_edit::{Edit, List, Place, Root, Spot};
use serde_json::{Value, json};

use super::{Result, after, in_file, in_node, put};

/// Returns a file whose node, group and function each have two holes that are given.
fn file() -> Value {
    let hole = |name: &str| json!({ "$arg": name });
    let call = json!({ "$expr": "clean", "with": { "most": 1, "least": 0 } });
    let limit = json!({ "id": "x", "block": "limit", "args": { "n": hole("n"), "k": hole("k") } });
    let card = json!({ "id": "t", "block": "trim", "with": { "n": 1, "k": 2 } });
    json!({
        "nodes": [
            {
                "id": "a",
                "block": "limit",
                "args": { "n": hole("n"), "m": hole("m") },
                "with": { "n": 3, "m": 4, "stray": 5 },
            },
            card,
            { "id": "f", "block": "filter", "args": { "predicate": call } },
        ],
        "expressions": {
            "clean": [hole("most"), hole("least")],
            "loose": { "$expr": "inner" },
            "inner": { "Column": "a" },
            "orphan": { "Column": "b" },
        },
        "values": { "limits": 5 },
        "groups": {
            "trim": { "nodes": [limit] },
            "outer": { "nodes": [card] },
        },
        "ui": {
            "tags": { "limits": ["b"], "clean": ["c"] },
            "chips": { "limits": { "x": 1 }, "loose": { "x": 2 } },
            "open": { "limits": true },
            "unnamed": ["loose", "inner", "orphan"],
        },
    })
}

#[test]
fn a_with_entry_goes_with_the_hole_an_edit_takes_out_of_the_args_and_a_stray_one_stays() -> Result {
    let file = after(file(), Edit::Put(in_node(0, "/args/m"), None))?;
    assert_eq!(file["nodes"][0]["with"], json!({ "n": 3, "stray": 5 }));
    Ok(())
}

#[test]
fn a_hole_that_leaves_a_group_leaves_the_with_of_every_card_of_it_and_its_default() -> Result {
    let inner = Place {
        root: Root::Node(Spot {
            list: List::Group("trim".into()),
            at: 0,
        }),
        at: "/args/k".into(),
    };
    let edit = Edit::Put(inner, None);
    let mut given = file();
    given["groups"]["trim"]["defaults"] = json!({ "k": 2, "n": 1 });
    let mut twins = given.clone();
    twins["values"]["trim"] = json!(5);
    let stray = json!({ "$expr": "trim", "with": { "k": 2 } });
    given["values"]["limits"] = stray.clone();
    let left = after(given.clone(), edit.clone())?;
    assert_eq!(left["nodes"][1]["with"], json!({ "n": 1 }));
    assert_eq!(
        left["groups"]["outer"]["nodes"][0]["with"],
        json!({ "n": 1 })
    );
    assert_eq!(left["groups"]["trim"]["defaults"], json!({ "n": 1 }));
    // a group is no expression, so what calls it as one was stray before
    assert_eq!(left["values"]["limits"], stray);
    let twins = after(twins, edit.clone())?;
    assert_eq!(twins["nodes"][1]["with"], json!({ "n": 1, "k": 2 }));
    assert_eq!(twins["groups"]["trim"]["defaults"], json!({ "n": 1 }));

    // `outer` hands its own hole on to `trim`, so it loses that with the entry that read it
    given["groups"]["outer"] = json!({
        "nodes": [{ "id": "t", "block": "trim", "with": { "n": 1, "k": { "$arg": "k" } } }],
        "defaults": { "k": 3 },
    });
    given["nodes"]
        .as_array_mut()
        .ok_or("the file has nodes")?
        .push(json!({ "id": "o", "block": "outer", "with": { "k": 4 } }));
    let left = after(given, edit)?;
    let outer = &left["groups"]["outer"];
    assert_eq!(outer["nodes"][0]["with"], json!({ "n": 1 }));
    assert_eq!(outer.get("defaults"), None);
    assert_eq!(left["nodes"][3].get("with"), None);
    Ok(())
}

#[test]
fn a_hole_that_leaves_a_function_leaves_the_with_of_every_call_of_it() -> Result {
    let call = json!({ "$expr": "clean", "with": { "most": 1, "least": 0 } });
    let mut given = file();
    given["nodes"][0]["enabled"] = call.clone();
    given["nodes"][0]["with"]["n"] = call.clone();
    given["expressions"]["loose"] =
        json!({ "$expr": "clean", "with": { "most": call, "least": call } });
    given["values"]["limits"] = call.clone();
    given["groups"]["trim"]["defaults"] = json!({ "n": call });
    let body = json!([{ "$arg": "most" }]);
    let file = after(given.clone(), put(in_file("/expressions/clean"), body))?;
    let less = json!({ "$expr": "clean", "with": { "most": 1 } });
    assert_eq!(file["nodes"][0]["enabled"], less);
    assert_eq!(file["nodes"][0]["with"]["n"], less);
    assert_eq!(file["nodes"][2]["args"]["predicate"], less);
    assert_eq!(file["values"]["limits"], less);
    assert_eq!(file["groups"]["trim"]["defaults"]["n"], less);
    assert_eq!(
        file["expressions"]["loose"],
        json!({ "$expr": "clean", "with": { "most": less } })
    );
    // a call that gives nothing more has no `with`
    let file = after(given, put(in_file("/expressions/clean"), json!([])))?;
    let bare = json!({ "$expr": "clean" });
    assert_eq!(file["nodes"][2]["args"]["predicate"], bare);
    assert_eq!(file["expressions"]["loose"], bare);
    Ok(())
}

#[test]
fn what_ui_keeps_under_a_name_goes_with_the_name() -> Result {
    let file = after(file(), Edit::Put(in_file("/values/limits"), None))?;
    assert_eq!(file["ui"]["tags"], json!({ "clean": ["c"] }));
    assert_eq!(file["ui"]["chips"], json!({ "loose": { "x": 2 } }));
    assert_eq!(file["ui"]["open"], json!({}));
    Ok(())
}

#[test]
fn an_entry_with_no_name_of_a_persons_goes_once_nothing_names_or_places_it_then_what_it_named()
-> Result {
    let entries = |file: &Value| -> Vec<String> {
        file["expressions"]
            .as_object()
            .into_iter()
            .flat_map(|entries| {
                entries
                    .keys()
                    .cloned()
            })
            .collect()
    };
    let off = after(file(), Edit::Put(in_file("/ui/chips/loose"), None))?;
    // `inner` was named by `loose` alone; `orphan` was unplaced before, as a person wrote it
    assert_eq!(entries(&off), ["clean", "orphan"]);
    assert_eq!(off["ui"]["unnamed"], json!(["orphan"]));
    let off = after(file(), Edit::Put(in_file("/ui/chips/limits"), None))?;
    assert_eq!(off["values"], json!({ "limits": 5 }));
    assert_eq!(
        entries(&off),
        [
            "clean", "loose", "inner", "orphan"
        ]
    );
    Ok(())
}
