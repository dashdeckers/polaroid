//! `Put`: a value at a place of a node or of the file, as the file writes it.

use std::collections::HashMap;

use polaroid_core::Name;
use polaroid_edit::{Around, Came, Changed, Edit, List, Place, Root, Spot, apply};
use polars::VERSION;
use serde_json::{Value, json};

use super::{Result, after, applied, document, in_file, in_node, put, refused};

/// Returns a file of the one node `a`, a `limit` with `fields` beside its id and block.
fn one(fields: Value) -> Value {
    let mut node = json!({ "id": "a", "block": "limit" });
    node.as_object_mut()
        .into_iter()
        .zip(fields.as_object())
        .for_each(|(node, fields)| node.extend(fields.clone()));
    json!({ "nodes": [node] })
}

#[test]
fn a_put_writes_a_value_at_a_pointer_into_a_node_as_the_file_writes_it() -> Result {
    let file = one(json!({ "args": { "n": 1 } }));
    let file = after(file, put(in_node(0, "/args/n"), json!(3)))?;
    assert_eq!(file["nodes"][0]["args"], json!({ "n": 3 }));
    Ok(())
}

#[test]
fn a_put_of_nothing_takes_out_what_is_there_and_the_later_items_of_a_list_move_up() -> Result {
    let file = || one(json!({ "args": { "n": 1, "by": ["a", "b", "c"] } }));
    let less = after(file(), Edit::Put(in_node(0, "/args/n"), None))?;
    assert_eq!(less["nodes"][0]["args"], json!({ "by": ["a", "b", "c"] }));
    let less = after(file(), Edit::Put(in_node(0, "/args/by/1"), None))?;
    assert_eq!(less["nodes"][0]["args"]["by"], json!(["a", "c"]));
    // what is not there is taken out of nothing, and the file stays as it was
    for at in [
        "/args/m",
        "/args/by/7",
        "/args/n/deep",
        "/args/m/deep",
    ] {
        let same = after(file(), Edit::Put(in_node(0, at), None))?;
        assert_eq!(same["nodes"], file()["nodes"], "{at}");
    }
    Ok(())
}

#[test]
fn a_put_makes_each_object_its_pointer_lacks() -> Result {
    let file = after(one(json!({})), put(in_node(0, "/ui/x"), json!(40)))?;
    assert_eq!(file["nodes"][0]["ui"], json!({ "x": 40 }));
    let file = after(
        one(json!({})),
        put(in_node(0, "/args/options/deep/n"), json!(1)),
    )?;
    assert_eq!(
        file["nodes"][0]["args"],
        json!({ "options": { "deep": { "n": 1 } } })
    );
    Ok(())
}

#[test]
fn a_put_at_the_length_of_a_list_adds_an_item_and_past_it_is_refused() -> Result {
    let file = || one(json!({ "args": { "n": 1, "by": ["a"] } }));
    let more = after(file(), put(in_node(0, "/args/by/1"), json!("b")))?;
    assert_eq!(more["nodes"][0]["args"]["by"], json!(["a", "b"]));
    let why = refused(file(), put(in_node(0, "/args/by/3"), json!("d")))?;
    assert_eq!(
        why,
        "nothing is put at `/args/by/3`: a list of 1 has no item `3`"
    );
    let why = refused(file(), put(in_node(0, "/args/by/last"), json!("d")))?;
    assert_eq!(
        why,
        "nothing is put at `/args/by/last`: `last` is no item of a list"
    );
    // a number or a text holds nothing
    let why = refused(file(), put(in_node(0, "/args/n/deep"), json!(2)))?;
    let no_key = "`1` is neither an object nor a list, so it has no `deep`";
    assert_eq!(why, format!("nothing is put at `/args/n/deep`: {no_key}"));
    Ok(())
}

#[test]
fn a_put_at_an_input_of_a_kernels_call_makes_those_before_it_that_the_call_lacks_null() -> Result {
    let n = || json!({ "Column": "n" });
    let puts = [
        (
            json!({ "$kernel": "t.pair" }),
            "/args/by/inputs/0",
            json!([n()]),
        ),
        (
            json!({ "$kernel": "t.pair", "inputs": [] }),
            "/args/by/inputs/1",
            json!([null, n()]),
        ),
        (
            json!({ "$kernel": "t.pair", "inputs": [n(), 1] }),
            "/args/by/inputs/0",
            json!([n(), 1]),
        ),
    ];
    for (call, at, inputs) in puts {
        let file = after(
            one(json!({ "args": { "by": call } })),
            put(in_node(0, at), n()),
        )?;
        assert_eq!(
            file["nodes"][0]["args"]["by"],
            json!({ "$kernel": "t.pair", "inputs": inputs })
        );
    }
    Ok(())
}

#[test]
fn args_taken_out_whole_are_empty_and_a_node_whose_enabled_is_taken_out_is_on() -> Result {
    let file = one(json!({ "args": { "n": 1 }, "enabled": false }));
    let both = Edit::All(vec![
        Edit::Put(in_node(0, "/args"), None),
        Edit::Put(in_node(0, "/enabled"), None),
    ]);
    assert_eq!(
        after(file, both)?,
        after(one(json!({})), Edit::All(vec![]))?
    );
    Ok(())
}

#[test]
fn an_input_is_wired_by_a_put_at_its_number_and_the_inputs_end_in_no_null() -> Result {
    let wired = after(
        one(json!({})),
        put(in_node(0, "/inputs/1"), json!("b/frame")),
    )?;
    assert_eq!(wired["nodes"][0]["inputs"], json!([null, "b/frame"]));
    // not wired any more, by null or by nothing, the inputs are not written
    for nothing in [Some(Value::Null), None] {
        let file = one(json!({ "inputs": [null, "b/frame"] }));
        let unwired = after(file, Edit::Put(in_node(0, "/inputs/1"), nothing))?;
        assert_eq!(unwired["nodes"][0].get("inputs"), None);
    }
    let why = refused(one(json!({})), put(in_node(0, "/inputs/0"), json!("b")))?;
    let no_frame = "a frame is written `node/output`, not `b`";
    assert_eq!(why, format!("nothing is put at `/inputs/0`: {no_frame}"));
    let why = refused(
        one(json!({})),
        put(in_node(0, "/inputs"), json!(["b/frame"])),
    )?;
    let by_number = "an input is put by its number, as `/inputs/1`";
    assert_eq!(why, format!("nothing is put at `/inputs`: {by_number}"));
    Ok(())
}

#[test]
fn a_put_into_with_gives_a_hole_its_value_and_nothing_takes_the_entry_out() -> Result {
    let given = after(one(json!({})), put(in_node(0, "/with/n"), json!(3)))?;
    assert_eq!(given["nodes"][0]["with"], json!({ "n": 3 }));
    let file = one(json!({ "with": { "n": 3 } }));
    let open = after(file, Edit::Put(in_node(0, "/with/n"), None))?;
    assert_eq!(open["nodes"][0].get("with"), None);
    // `with` gives holes by their names, so it stays an object
    let why = refused(one(json!({})), put(in_node(0, "/with"), json!([3])))?;
    assert!(
        why.starts_with("nothing is put at `/with`: invalid type: sequence"),
        "{why}"
    );
    Ok(())
}

#[test]
fn a_put_reaches_neither_the_id_nor_the_block_of_a_node_nor_a_place_that_names_no_field() -> Result
{
    let why = refused(one(json!({})), put(in_node(0, "/id"), json!("b")))?;
    assert_eq!(
        why,
        "nothing is put at `/id`: no edit puts at `id` of a node"
    );
    let why = refused(one(json!({})), put(in_node(0, "/block"), json!("filter")))?;
    assert_eq!(
        why,
        "nothing is put at `/block`: no edit puts at `block` of a node"
    );
    let why = refused(one(json!({})), put(in_file("/nodes"), json!([])))?;
    assert_eq!(
        why,
        "nothing is put at `/nodes`: no edit puts at `nodes` of the file"
    );
    let why = refused(one(json!({})), put(in_node(0, ""), json!({})))?;
    assert_eq!(why, "a place names a field of a node or of the file");
    Ok(())
}

#[test]
fn a_put_at_a_node_that_does_not_stand_there_or_stands_in_a_plugins_group_is_refused() -> Result {
    let why = refused(one(json!({})), put(in_node(4, "/ui/x"), json!(1)))?;
    assert_eq!(why, "the file has no node 4");
    let in_list = |list| Place {
        root: Root::Node(Spot { list, at: 0 }),
        at: "/ui/x".into(),
    };
    let group = List::Group(Name::from("trim"));
    let why = refused(one(json!({})), put(in_list(group), json!(1)))?;
    assert_eq!(why, "the file has no group `trim`");
    let library = List::Library(Name::from("kit.trim"));
    let why = refused(one(json!({})), put(in_list(library), json!(1)))?;
    assert_eq!(
        why,
        "the group `kit.trim` of a plugin is not the file's to change"
    );
    Ok(())
}

#[test]
fn an_expression_a_value_a_default_of_a_group_and_the_directory_are_put_as_the_file_writes_them()
-> Result {
    let file = json!({
        "nodes": [],
        "expressions": { "clean": { "Column": "a" } },
        "values": { "limits": { "most": 5 } },
        "groups": { "trim": { "nodes": [] } },
    });
    let puts = Edit::All(vec![
        put(in_file("/expressions/late"), json!(null)),
        put(in_file("/values/limits/most"), json!(9)),
        put(in_file("/groups/trim/defaults/n"), json!(2)),
        put(in_file("/directory"), json!("results")),
        put(in_file("/ui/sorted/values"), json!(true)),
    ]);
    let file = after(file, puts)?;
    // a new entry stands last in its list
    assert_eq!(
        serde_json::to_string(&file["expressions"])?,
        r#"{"clean":{"Column":"a"},"late":null}"#
    );
    assert_eq!(file["values"], json!({ "limits": { "most": 9 } }));
    assert_eq!(
        file["groups"]["trim"],
        json!({ "defaults": { "n": 2 }, "nodes": [] })
    );
    assert_eq!(file["directory"], "results");
    assert_eq!(file["ui"], json!({ "sorted": { "values": true } }));
    Ok(())
}

#[test]
fn nothing_put_at_a_name_removes_the_entry_and_a_group_put_whole_is_a_list_made_anew() -> Result {
    let file = || {
        json!({
            "nodes": [],
            "expressions": { "clean": { "Column": "a" } },
            "groups": { "trim": { "nodes": [{ "id": "in", "block": "input" }] } },
        })
    };
    let gone = after(file(), Edit::Put(in_file("/expressions/clean"), None))?;
    assert_eq!(gone.get("expressions"), None);
    let trim = List::Group(Name::from("trim"));
    let gone = applied(file(), &Edit::Put(in_file("/groups/trim"), None))?;
    assert!(
        gone.document
            .groups
            .is_empty()
    );
    assert_eq!(gone.came.nodes[&trim], []);
    let nodes = json!([{ "id": "a", "block": "limit" }, { "id": "b", "block": "limit" }]);
    let made = applied(
        file(),
        &put(in_file("/groups/trim"), json!({ "nodes": nodes })),
    )?;
    assert_eq!(made.came.nodes[&trim], [None, None]);
    // a node of a group is a place of its own, and no put into the group reaches it
    let why = refused(file(), put(in_file("/groups/trim/nodes/0/args"), json!({})))?;
    let whole = "a group is put whole or by a default; its nodes are places of their own";
    assert_eq!(
        why,
        format!("nothing is put at `/groups/trim/nodes/0/args`: {whole}")
    );
    Ok(())
}

#[test]
fn a_put_that_moves_no_node_says_that_every_node_stands_where_it_stood() -> Result {
    let made = applied(one(json!({})), &put(in_node(0, "/ui/x"), json!(1)))?;
    assert_eq!(made.came, Came::default());
    let spot = Spot {
        list: List::File,
        at: 0,
    };
    assert_eq!(
        made.came
            .before(&spot),
        Some(spot)
    );
    Ok(())
}

#[test]
fn an_edit_after_which_the_core_would_refuse_the_file_is_refused_in_the_cores_words() -> Result {
    let file = || json!({ "nodes": [], "expressions": { "clean": { "Column": "a" } } });
    let why = refused(file(), put(in_file("/values/clean"), json!(1)))?;
    assert_eq!(why, "two things are called `clean`");
    // the names of blocks are told from around the file
    let group = put(in_file("/groups/filter"), json!({ "nodes": [] }));
    let around = Around {
        blocks: HashMap::from([("filter".to_owned(), Vec::new())]),
        ..Around::default()
    };
    let why = apply(&document(file())?, &around, &group).map(|_| ());
    assert_eq!(
        why,
        Err("the group `filter` has the name of a block".to_owned())
    );
    assert!(apply(&document(file())?, &Around::default(), &group).is_ok());
    Ok(())
}

#[test]
fn a_file_the_core_already_refuses_takes_every_edit_so_that_it_can_be_mended() -> Result {
    let twice = json!({ "nodes": [
        { "id": "a", "block": "limit" },
        { "id": "a", "block": "limit" },
    ] });
    let file = after(twice, put(in_node(1, "/args/n"), json!(3)))?;
    assert_eq!(file["nodes"][0]["args"], json!({}));
    assert_eq!(file["nodes"][1]["args"], json!({ "n": 3 }));
    Ok(())
}

#[test]
fn an_all_makes_each_edit_on_what_the_one_before_left_or_none_of_them() -> Result {
    let both = |at| {
        Edit::All(vec![
            put(in_node(0, "/args/by"), json!([])),
            put(in_node(0, at), json!("a")),
        ])
    };
    let file = after(one(json!({})), both("/args/by/0"))?;
    assert_eq!(file["nodes"][0]["args"], json!({ "by": ["a"] }));
    let why = refused(one(json!({})), both("/args/by/1"))?;
    assert_eq!(
        why,
        "nothing is put at `/args/by/1`: a list of 0 has no item `1`"
    );
    Ok(())
}

#[test]
fn an_edit_says_what_it_changed_nothing_a_look_ui_alone_or_what_the_core_reads() -> Result {
    let file = || {
        let mut file = one(json!({ "args": { "n": 1 }, "ui": { "x": 1 } }));
        file["ui"] = json!({ "tags": {} });
        file["values"] = json!({ "low": 1, "high": 2 });
        file
    };
    let changed = |edit: Edit| applied(file(), &edit).map(|applied| applied.changed);
    // a value put where it stands, and several edits of none
    assert_eq!(
        changed(put(in_node(0, "/args/n"), json!(1)))?,
        Changed::Nothing
    );
    assert_eq!(changed(Edit::All(vec![]))?, Changed::Nothing);
    // how a card and an entry lie open
    let open = put(in_node(0, "/ui/open"), json!(true));
    let low = put(in_file("/ui/open/low"), json!(true));
    assert_eq!(changed(open.clone())?, Changed::Look);
    assert_eq!(changed(low)?, Changed::Look);
    // `ui`, of a node and of the file
    let x = put(in_node(0, "/ui/x"), json!(2));
    assert_eq!(changed(Edit::All(vec![open, x.clone()]))?, Changed::Ui);
    let tags = put(in_file("/ui/tags/clean"), json!(["a"]));
    assert_eq!(changed(x.clone())?, Changed::Ui);
    assert_eq!(changed(tags.clone())?, Changed::Ui);
    assert_eq!(changed(Edit::All(vec![x.clone(), tags]))?, Changed::Ui);
    // all else, with `ui` or without
    let args = put(in_node(0, "/args/n"), json!(2));
    assert_eq!(changed(args.clone())?, Changed::File);
    assert_eq!(changed(Edit::All(vec![x, args]))?, Changed::File);
    // an order too, which leaves two files equal as documents and written otherwise
    assert_eq!(changed(Edit::Order("high".into(), 0))?, Changed::File);
    // and a frame kept: what reads it is planned from its rows
    let frame = "a/frame"
        .to_owned()
        .try_into()?;
    assert_eq!(changed(Edit::Keep(frame, true))?, Changed::File);
    Ok(())
}

#[test]
fn the_place_of_an_edit_is_the_place_of_its_put_or_of_the_first_in_an_all() {
    let x = put(in_node(0, "/ui/x"), json!(1));
    let tags = put(in_file("/ui/tags/clean"), json!(["a"]));
    let args = put(in_node(0, "/args/n"), json!(1));
    assert_eq!(args.place(), Some(&in_node(0, "/args/n")));
    assert_eq!(
        Edit::All(vec![tags, x]).place(),
        Some(&in_file("/ui/tags/clean"))
    );
    assert_eq!(Edit::All(vec![]).place(), None);
}

#[test]
fn the_version_of_polars_is_put_as_text_and_never_taken_out() -> Result {
    let old = serde_json::from_value(json!({ "polars": "0.20.0", "nodes": [] }))?;
    let taken = apply(
        &old,
        &Around::default(),
        &put(in_file("/polars"), json!(VERSION)),
    )?;
    assert_eq!(
        taken
            .document
            .polars,
        VERSION
    );
    for value in [None, Some(json!(3))] {
        let why = refused(json!({ "nodes": [] }), Edit::Put(in_file("/polars"), value))?;
        assert!(why.starts_with("nothing is put at `/polars`: "), "{why}");
    }
    Ok(())
}
