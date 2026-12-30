//! A group made of nodes, and a card of a group turned back into its nodes.

use polaroid_core::Name;
use polaroid_edit::{Around, Edit, List, apply, copied_in};
use serde_json::{Value, json};

use super::nodes::{node, spot, wires};
use super::{Result, after, applied, document, refused};

/// Returns the list of the group `name`.
fn inside(name: &str) -> List {
    List::Group(Name::from(name))
}

/// Returns the edit that makes the group `part` of the nodes at `places` of the file.
fn part(places: &[usize]) -> Edit {
    Edit::Group(List::File, places.to_vec(), "part".into())
}

/// Returns the edit that ungroups the card at `at` of the file.
fn ungroup(at: usize) -> Edit {
    Edit::Ungroup(spot(List::File, at))
}

/// Returns a file of five nodes in a row and a fork, two of them placed, with two frames kept.
fn file() -> Value {
    let mut a = node("a", "limit", json!(["src/frame"]));
    a["args"] = json!({ "n": { "$arg": "n" } });
    a["with"] = json!({ "n": 3 });
    a["ui"] = json!({ "x": 200, "y": 50 });
    let mut b = node("b", "filter", json!(["a/frame", "src/frame"]));
    b["ui"] = json!({ "x": 400, "y": 20 });
    json!({
        "nodes": [
            node("src", "scan", json!([])),
            a,
            b,
            node("c", "sink", json!(["b/frame"])),
            node("d", "join", json!(["a/frame", "b/frame"])),
        ],
        "keep": ["b/frame", "src/frame"],
    })
}

/// Returns a file with a card `t` of the group `trim`, which has three holes and a default.
fn holes(given: Value) -> Value {
    let hole = |name: &str| json!({ "$arg": name });
    let mut x = node("x", "limit", json!(["in/frame"]));
    x["args"] = json!({ "n": hole("n"), "k": hole("k"), "m": hole("m") });
    x["with"] = json!({ "m": 1 });
    let mut t = node("t", "trim", json!(["src/frame"]));
    t["with"] = given;
    json!({
        "nodes": [node("src", "scan", json!([])), t],
        "values": { "limits": { "most": 5 } },
        "groups": { "trim": { "defaults": { "k": 2 }, "nodes": [
            node("in", "input", json!([])),
            x,
            node("out", "output", json!(["x/frame"])),
        ] } },
    })
}

#[test]
fn a_group_takes_the_nodes_and_a_card_of_it_stands_where_the_first_of_them_stood() -> Result {
    let made = applied(file(), &part(&[1, 2]))?;
    let stood = |at| Some(spot(List::File, at));
    assert_eq!(
        made.came.nodes[&List::File],
        [
            stood(0),
            None,
            stood(3),
            stood(4)
        ]
    );
    assert_eq!(
        made.came.nodes[&inside("part")],
        [
            None,
            stood(1),
            stood(2),
            None,
            None
        ]
    );
    let file = serde_json::to_value(made.document)?;
    let ids: Vec<&Value> = file["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|node| &node["id"])
        .collect();
    assert_eq!(ids, ["src", "part_1", "c", "d"]);
    assert_eq!(file["nodes"][1]["block"], "part");
    // the card lies at the top left of what it took, and what a node gave itself stays its own
    assert_eq!(file["nodes"][1]["ui"], json!({ "x": 200, "y": 20 }));
    assert_eq!(file["nodes"][1].get("with"), None);
    assert_eq!(
        file["groups"]["part"]["nodes"][1]["with"],
        json!({ "n": 3 })
    );
    Ok(())
}

#[test]
fn a_frame_read_from_outside_is_an_input_of_the_group_and_one_read_outside_kept_or_read_by_nothing_is_an_output()
-> Result {
    let file = after(file(), part(&[1, 2]))?;
    let within = json!([
        ["in_1", []],
        ["a", ["in_1/frame"]],
        ["b", ["a/frame", "in_1/frame"]],
        ["out_1", ["b/frame"]],
        ["out_2", ["a/frame"]],
    ]);
    assert_eq!(wires(&file["groups"]["part"]["nodes"]), within);
    let outside = json!([
        ["src", []],
        ["part_1", ["src/frame"]],
        ["c", ["part_1/out_1"]],
        [
            "d",
            ["part_1/out_2", "part_1/out_1"]
        ],
    ]);
    assert_eq!(wires(&file["nodes"]), outside);
    assert_eq!(file["keep"], json!(["part_1/out_1", "src/frame"]));

    // of two outputs one is read, and the other the card can still give
    let split = document(json!({ "nodes": [
        node("s", "split", json!([])),
        node("t", "limit", json!(["s/test"])),
    ] }))?;
    let around = Around {
        blocks: [(
            "split".to_owned(),
            ["train", "test"]
                .map(str::to_owned)
                .into(),
        )]
        .into(),
        ..Around::default()
    };
    let made = apply(&split, &around, &part(&[0]))?.document;
    let made = serde_json::to_value(made)?;
    let within = json!([
        ["s", []],
        ["out_1", ["s/test"]],
        ["out_2", ["s/train"]]
    ]);
    assert_eq!(wires(&made["groups"]["part"]["nodes"]), within);
    assert_eq!(
        wires(&made["nodes"]),
        json!([
            ["part_1", []],
            ["t", ["part_1/out_1"]]
        ])
    );
    Ok(())
}

#[test]
fn a_hole_the_nodes_of_a_group_leave_open_is_given_by_its_card_from_above() -> Result {
    let edit = Edit::Group(inside("trim"), vec![0, 1, 2], "part".into());
    let file = after(holes(json!({ "n": 1 })), edit)?;
    // the ports of a group are not grouped; they are read through the new card
    let outer = json!([
        ["in", []],
        ["part_1", ["in/frame"]],
        ["out", ["part_1/out_1"]]
    ]);
    assert_eq!(wires(&file["groups"]["trim"]["nodes"]), outer);
    let passed = json!({ "n": { "$arg": "n" }, "k": { "$arg": "k" } });
    assert_eq!(file["groups"]["trim"]["nodes"][1]["with"], passed);
    Ok(())
}

#[test]
fn a_group_of_no_node_of_a_node_the_list_lacks_or_under_a_name_that_is_taken_is_refused() -> Result
{
    let ports = Edit::Group(inside("trim"), vec![0, 2], "part".into());
    assert_eq!(
        refused(holes(json!({})), ports)?,
        "there is no node to group"
    );
    assert_eq!(refused(file(), part(&[]))?, "there is no node to group");
    assert_eq!(refused(file(), part(&[9]))?, "the file has no node 9");
    let taken = Edit::Group(List::File, vec![0], "trim".into());
    assert_eq!(
        refused(holes(json!({})), taken)?,
        "two things are called `trim`"
    );
    Ok(())
}

#[test]
fn a_card_ungrouped_right_after_its_group_was_made_leaves_the_nodes_as_they_were() -> Result {
    let mut before = document(file())?;
    let there = apply(&before, &Around::default(), &part(&[1, 2]))?.document;
    let back = apply(&there, &Around::default(), &ungroup(1))?;
    // the group stays, used or not
    before.groups = there.groups;
    assert_eq!(back.document, before);
    let stood = |at| Some(spot(List::File, at));
    assert_eq!(
        back.came.nodes[&List::File],
        [
            stood(0),
            None,
            None,
            stood(2),
            stood(3)
        ]
    );
    Ok(())
}

#[test]
fn a_hole_of_an_ungrouped_node_is_filled_with_what_the_card_gave_or_the_groups_default() -> Result {
    let most = json!({ "$value": "limits", "at": "/most" });
    let file = after(holes(json!({ "n": most })), ungroup(1))?;
    let x = &file["nodes"][1];
    // what the node gave itself stays a hole of its own
    assert_eq!(
        x["args"],
        json!({ "n": most, "k": 2, "m": { "$arg": "m" } })
    );
    assert_eq!(x["with"], json!({ "m": 1 }));
    assert_eq!(
        wires(&file["nodes"]),
        json!([
            ["src", []],
            ["x", ["src/frame"]]
        ])
    );
    let lifted = json!({ "Literal": { "$arg": "n" } });
    let mut file = holes(json!({ "n": { "Column": "a" } }));
    file["groups"]["trim"]["nodes"][1]["args"]["n"] = lifted;
    let why = "`t` is not ungrouped: `$n` is an expression, which is no literal";
    assert_eq!(refused(file, ungroup(1))?, why);
    Ok(())
}

#[test]
fn an_ungrouped_node_takes_a_fresh_id_where_its_own_is_taken_and_lies_where_the_card_lay() -> Result
{
    let mut file = holes(json!({ "n": 1 }));
    file["nodes"][0]["id"] = json!("x");
    file["nodes"][1]["inputs"] = json!(["x/frame"]);
    file["nodes"][1]["ui"] = json!({ "x": 300.0, "y": 100.0 });
    let inner = &mut file["groups"]["trim"]["nodes"];
    inner[1]["ui"] = json!({ "x": 10.0, "y": 20.0 });
    inner[2] = node("y", "sort", json!(["x/frame"]));
    inner[2]["ui"] = json!({ "x": 50.0, "y": 5.0 });
    let file = after(file, ungroup(1))?;
    let alone = json!([
        ["x", []],
        ["limit_1", ["x/frame"]],
        ["y", ["limit_1/frame"]]
    ]);
    assert_eq!(wires(&file["nodes"]), alone);
    assert_eq!(file["nodes"][1]["ui"], json!({ "x": 300, "y": 115 }));
    assert_eq!(file["nodes"][2]["ui"], json!({ "x": 340, "y": 100 }));
    Ok(())
}

#[test]
fn a_place_worked_out_for_a_card_or_a_node_is_written_as_a_whole_number() -> Result {
    let mut fields = file();
    fields["nodes"][1]["ui"] = json!({ "x": 200.4, "y": 50 });
    let there = applied(fields, &part(&[1, 2]))?.document;
    // the card stands at the least of what it took
    assert_eq!(there.nodes[1].ui, json!({ "x": 200, "y": 20 }));
    // a place with a fraction is rounded where its node is moved, here by less than one
    let back = apply(&there, &Around::default(), &ungroup(1))?.document;
    assert_eq!(back.nodes[1].ui, json!({ "x": 200, "y": 50 }));
    assert_eq!(back.nodes[2].ui, json!({ "x": 400, "y": 20 }));
    Ok(())
}

#[test]
fn what_read_an_ungrouped_card_reads_what_its_output_read_and_an_unwired_end_unwires() -> Result {
    let mut file = holes(json!({ "n": 1 }));
    let end = node("end", "sink", json!(["t/out", "t/gone"]));
    file["nodes"] = json!([
        file["nodes"][0],
        node("t", "trim", json!([])),
        end
    ]);
    file["keep"] = json!(["t/out", "t/gone"]);
    let mut through = file.clone();
    let file = after(file, ungroup(1))?;
    let alone = json!([
        ["src", []],
        ["x", []],
        ["end", ["x/frame"]]
    ]);
    assert_eq!(wires(&file["nodes"]), alone);
    assert_eq!(file["keep"], json!(["x/frame"]));
    // an output that reads an input of the group is the frame the card was wired to
    through["nodes"][1]["inputs"] = json!(["src/frame"]);
    through["groups"]["trim"]["nodes"][2]["inputs"] = json!(["in/frame"]);
    let through = after(through, ungroup(1))?;
    assert_eq!(wires(&through["nodes"])[2], json!(["end", ["src/frame"]]));
    assert_eq!(through["keep"], json!(["src/frame"]));
    Ok(())
}

#[test]
fn what_read_an_output_inside_the_group_reads_what_that_read_and_a_wire_to_no_node_is_let_go()
-> Result {
    let mut file = holes(json!({ "n": 1 }));
    // the list has another node of each id that `peek` reads
    file["nodes"] = json!([
        node("out", "scan", json!([])),
        node("t", "trim", json!(["out/frame"])),
        node("gone", "scan", json!([])),
    ]);
    let again = node("again", "output", json!(["out/frame"]));
    let peek = node(
        "peek",
        "join",
        json!([
            "gone/frame",
            "out/frame",
            "again/frame"
        ]),
    );
    let inner = &file["groups"]["trim"]["nodes"];
    file["groups"]["trim"]["nodes"] = json!([
        inner[0], inner[1], inner[2], again, peek
    ]);
    let copy = copied_in(
        &document(file.clone())?,
        &List::File,
        &Name::from("trim"),
        (0, 0),
    );
    let alone = after(file.clone(), ungroup(1))?;
    assert_eq!(
        wires(&alone["nodes"]),
        json!([
            ["out", []],
            ["x", ["out/frame"]],
            [
                "peek",
                [null, "x/frame", "x/frame"]
            ],
            ["gone", []]
        ])
    );
    let copy = after(file, copy)?;
    assert_eq!(
        wires(&copy["nodes"])[4],
        json!([
            "peek",
            [null, "x/frame", "x/frame"]
        ])
    );
    Ok(())
}

#[test]
fn a_card_of_a_plugins_group_is_ungrouped_too_and_a_card_of_no_group_is_refused() -> Result {
    let mut file = holes(json!({ "n": 1 }));
    file["nodes"][1]["block"] = json!("kit.trim");
    let file = document(file)?;
    let around = Around {
        groups: [(Name::from("kit.trim"), file.groups["trim"].clone())].into(),
        ..Around::default()
    };
    let alone = serde_json::to_value(apply(&file, &around, &ungroup(1))?.document)?;
    assert_eq!(
        wires(&alone["nodes"]),
        json!([
            ["src", []],
            ["x", ["src/frame"]]
        ])
    );
    let why = apply(&file, &around, &ungroup(0))
        .err()
        .unwrap_or_default();
    assert_eq!(why, "`src` is a card of no group");
    Ok(())
}
