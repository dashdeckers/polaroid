//! Nodes added, removed, renamed and kept, and the wires and kept frames that follow them.

use polaroid_core::{Name, Node};
use polaroid_edit::{Came, Edit, List, Spot, added, copied_in};
use serde_json::{Value, json};

use super::{Result, after, applied, document, refused};

/// Returns a node `id` of `block` that reads `inputs`.
pub(super) fn node(
    id: &str,
    block: &str,
    inputs: Value,
) -> Value {
    json!({ "id": id, "block": block, "inputs": inputs })
}

/// Returns the list of the group `trim`.
fn trim() -> List {
    List::Group(Name::from("trim"))
}

/// Returns the spot `at` of `list`.
pub(super) fn spot(
    list: List,
    at: usize,
) -> Spot {
    Spot { list, at }
}

/// Returns the edit that adds `nodes` to `list`.
fn add(
    list: List,
    nodes: Value,
) -> Result<Edit> {
    Ok(Edit::Add(list, serde_json::from_value::<Vec<Node>>(nodes)?))
}

/// Returns each of `nodes` as its id and the frames it reads.
pub(super) fn wires(nodes: &Value) -> Value {
    let inputs = |node: &Value| {
        node.get("inputs")
            .cloned()
            .unwrap_or(json!([]))
    };
    nodes
        .as_array()
        .into_iter()
        .flatten()
        .map(|node| json!([node["id"], inputs(node)]))
        .collect()
}

/// Returns a file whose `a` is read by three nodes, which keeps three frames, and whose group
/// `trim` is used twice.
fn file() -> Value {
    json!({
        "nodes": [
            node("a", "scan", json!([])),
            node("b", "limit", json!(["a/frame"])),
            node("c", "join", json!(["b/frame", "a/frame"])),
            node("t", "trim", json!(["a/frame", "b/frame"])),
            node("d", "limit", json!(["t/out"])),
        ],
        "keep": ["a/frame", "b/frame", "t/out"],
        "groups": {
            "trim": { "nodes": [
                node("first", "input", json!([])),
                node("second", "input", json!([])),
                node("out", "output", json!(["first/frame"])),
            ] },
            "outer": { "nodes": [
                node("t", "trim", json!([null, "x/frame"])),
                node("x", "limit", json!(["t/out"])),
            ] },
        },
    })
}

#[test]
fn nodes_are_added_at_the_end_of_their_list_and_came_says_which_are_new() -> Result {
    let made = applied(
        file(),
        &add(
            trim(),
            json!([node(
                "late",
                "limit",
                json!([])
            )]),
        )?,
    )?;
    let ids: Vec<&str> = made.document.groups["trim"]
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "first", "second", "out", "late"
        ]
    );
    let stood = |at| Some(spot(trim(), at));
    assert_eq!(
        made.came.nodes[&trim()],
        [
            stood(0),
            stood(1),
            stood(2),
            None
        ]
    );
    assert_eq!(
        made.came
            .before(&spot(List::File, 4)),
        Some(spot(List::File, 4))
    );
    Ok(())
}

#[test]
fn nodes_added_to_a_group_the_file_lacks_make_the_group() -> Result {
    let fresh = List::Group(Name::from("fresh"));
    let file = after(file(), add(fresh, json!([node("in", "input", json!([]))]))?)?;
    assert_eq!(
        wires(&file["groups"]["fresh"]["nodes"]),
        json!([["in", []]])
    );
    Ok(())
}

#[test]
fn a_card_added_where_its_group_would_hold_itself_is_refused() -> Result {
    let card = |block| {
        json!([node(
            "again",
            block,
            json!([])
        )])
    };
    let why = refused(file(), add(trim(), card("trim"))?)?;
    assert_eq!(why, "the group `trim` would hold itself, in `again`");
    // `outer` has a card of `trim`, so a card of `outer` in `trim` holds `trim` too
    let why = refused(file(), add(trim(), card("outer"))?)?;
    assert_eq!(why, "the group `trim` would hold itself, in `again`");
    assert!(after(file(), add(List::File, card("outer"))?).is_ok());
    Ok(())
}

#[test]
fn a_node_added_under_an_id_of_its_list_is_refused_in_the_cores_words() -> Result {
    let twin = |id| json!([node(id, "limit", json!([]))]);
    let why = refused(file(), add(List::File, twin("a"))?)?;
    assert_eq!(why, "two nodes have the id `a`");
    let why = refused(file(), add(trim(), twin("out"))?)?;
    assert_eq!(why, "group `trim`: two nodes have the id `out`");
    // one id in the file and in a group is no fault
    assert!(after(file(), add(trim(), twin("a"))?).is_ok());
    Ok(())
}

#[test]
fn a_removed_node_takes_along_the_wires_and_the_kept_frames_that_read_it() -> Result {
    let made = applied(file(), &Edit::Remove(List::File, vec![0]))?;
    let stood = |at| Some(spot(List::File, at));
    assert_eq!(
        made.came.nodes[&List::File],
        [
            stood(1),
            stood(2),
            stood(3),
            stood(4)
        ]
    );
    let file = serde_json::to_value(made.document)?;
    let left = json!([
        ["b", []],
        ["c", ["b/frame"]],
        ["t", [null, "b/frame"]],
        ["d", ["t/out"]]
    ]);
    assert_eq!(wires(&file["nodes"]), left);
    assert_eq!(file["keep"], json!(["b/frame", "t/out"]));
    Ok(())
}

#[test]
fn nodes_are_removed_by_where_they_stand_and_a_place_with_no_node_is_refused() -> Result {
    let file_after = after(file(), Edit::Remove(List::File, vec![4, 1]))?;
    let left = json!([
        ["a", []],
        ["c", ["a/frame", "a/frame"]],
        ["t", ["a/frame", "a/frame"]]
    ]);
    assert_eq!(wires(&file_after["nodes"]), left);
    let why = refused(file(), Edit::Remove(List::File, vec![0, 7]))?;
    assert_eq!(why, "the file has no node 7");
    Ok(())
}

#[test]
fn a_removed_step_of_one_input_hands_on_what_it_read() -> Result {
    // each but the first reads the one before it
    let chain = json!({
        "nodes": [
            node("a", "scan", json!([])),
            node("b", "limit", json!(["a/frame"])),
            node("c", "limit", json!(["b/frame"])),
            node("d", "limit", json!(["c/frame"])),
        ],
        "keep": ["b/frame"],
    });
    let left = after(chain.clone(), Edit::Remove(List::File, vec![1]))?;
    assert_eq!(wires(&left["nodes"])[1], json!(["c", ["a/frame"]]));
    assert_eq!(left.get("keep"), None);
    for places in [vec![1, 2], vec![2, 1]] {
        let left = after(chain.clone(), Edit::Remove(List::File, places))?;
        assert_eq!(wires(&left["nodes"])[1], json!(["d", ["a/frame"]]));
    }

    // what a node of these inputs hands on to one that reads this frame of it
    let handed = |inputs: Value, frame: &str| -> Result<Value> {
        let nodes = json!([
            node("a", "scan", json!([])),
            node("gone", "join", inputs),
            node("last", "limit", json!([frame])),
        ]);
        let left = after(json!({ "nodes": nodes }), Edit::Remove(List::File, vec![1]))?;
        Ok(wires(&left["nodes"])[1][1].clone())
    };
    assert_eq!(
        handed(json!(["a/frame"]), "gone/frame")?,
        json!(["a/frame"])
    );
    for inputs in [
        json!([]),
        json!([null, "a/frame"]),
        json!(["a/frame", "a/frame"]),
    ] {
        assert_eq!(handed(inputs, "gone/frame")?, json!([]));
    }
    assert_eq!(handed(json!(["a/frame"]), "gone/train")?, json!([]));
    Ok(())
}

#[test]
fn of_two_nodes_with_one_id_the_one_that_stays_keeps_the_wires_and_the_kept_frames() -> Result {
    let twins = json!({
        "nodes": [
            node("a", "scan", json!([])),
            node("a", "scan", json!([])),
            node("b", "limit", json!(["a/frame"])),
        ],
        "keep": ["a/frame"],
    });
    for edit in [
        Edit::Remove(List::File, vec![1]),
        Edit::RenameNode(spot(List::File, 0), "first".into()),
    ] {
        let file = after(twins.clone(), edit)?;
        let read = wires(&file["nodes"]);
        let last = read
            .as_array()
            .and_then(|nodes| nodes.last());
        assert_eq!(last, Some(&json!(["b", ["a/frame"]])));
        assert_eq!(file["keep"], json!(["a/frame"]));
    }
    Ok(())
}

#[test]
fn a_removed_output_node_unwires_its_output_of_every_card_of_the_group() -> Result {
    let file = after(file(), Edit::Remove(trim(), vec![2]))?;
    assert_eq!(wires(&file["nodes"])[4], json!(["d", []]));
    assert_eq!(file["keep"], json!(["a/frame", "b/frame"]));
    assert_eq!(
        wires(&file["groups"]["outer"]["nodes"])[1],
        json!(["x", []])
    );
    Ok(())
}

#[test]
fn a_removed_input_node_takes_that_input_out_of_every_card_of_the_group() -> Result {
    let file = after(file(), Edit::Remove(trim(), vec![0]))?;
    assert_eq!(wires(&file["nodes"])[3], json!(["t", ["b/frame"]]));
    assert_eq!(
        wires(&file["groups"]["outer"]["nodes"])[0],
        json!(["t", ["x/frame"]])
    );
    // the node that read the removed input reads nothing now
    assert_eq!(
        wires(&file["groups"]["trim"]["nodes"]),
        json!([["second", []], ["out", []]])
    );
    Ok(())
}

#[test]
fn a_renamed_node_is_read_under_its_new_id_by_every_wire_and_kept_frame_of_its_list() -> Result {
    let made = applied(
        file(),
        &Edit::RenameNode(spot(List::File, 0), "source".into()),
    )?;
    assert_eq!(made.came, Came::default());
    let file = serde_json::to_value(made.document)?;
    let read = json!([
        ["source", []],
        ["b", ["source/frame"]],
        [
            "c",
            ["b/frame", "source/frame"]
        ],
        [
            "t",
            ["source/frame", "b/frame"]
        ],
        ["d", ["t/out"]],
    ]);
    assert_eq!(wires(&file["nodes"]), read);
    assert_eq!(
        file["keep"],
        json!([
            "source/frame",
            "b/frame",
            "t/out"
        ])
    );
    // a node of the same id in a group is another node
    assert_eq!(
        wires(&file["groups"]["outer"]["nodes"])[1],
        json!(["x", ["t/out"]])
    );
    Ok(())
}

#[test]
fn a_renamed_output_node_renames_its_output_of_every_card_and_an_input_node_none() -> Result {
    let file_after = after(file(), Edit::RenameNode(spot(trim(), 2), "rows".into()))?;
    assert_eq!(wires(&file_after["nodes"])[4], json!(["d", ["t/rows"]]));
    assert_eq!(file_after["keep"], json!(["a/frame", "b/frame", "t/rows"]));
    assert_eq!(
        wires(&file_after["groups"]["outer"]["nodes"])[1],
        json!(["x", ["t/rows"]])
    );
    // an input of a card is its number, so the id of an `input` node is the group's own
    let file_after = after(file(), Edit::RenameNode(spot(trim(), 0), "rows".into()))?;
    assert_eq!(
        file_after["nodes"],
        after(file(), Edit::All(vec![]))?["nodes"]
    );
    let inner = json!([
        ["rows", []],
        ["second", []],
        ["out", ["rows/frame"]]
    ]);
    assert_eq!(wires(&file_after["groups"]["trim"]["nodes"]), inner);
    Ok(())
}

#[test]
fn a_node_renamed_to_an_id_the_core_refuses_is_refused_in_the_cores_words() -> Result {
    let why = refused(file(), Edit::RenameNode(spot(List::File, 0), "x/y".into()))?;
    assert_eq!(why, "the id `x/y` holds a `/`");
    let why = refused(file(), Edit::RenameNode(spot(List::File, 9), "z".into()))?;
    assert_eq!(why, "the file has no node 9");
    Ok(())
}

#[test]
fn a_node_cannot_be_given_the_id_of_another_node_of_its_list() -> Result {
    let given = |list, at, id: &str| Edit::RenameNode(spot(list, at), id.into());
    assert_eq!(
        refused(file(), given(List::File, 0, "b"))?,
        "the id `b` is taken"
    );
    assert_eq!(
        refused(file(), given(trim(), 0, "out"))?,
        "the id `out` is taken"
    );
    // its own id is that of no other, and a node of another list is no other of this one
    assert!(after(file(), given(List::File, 0, "a")).is_ok());
    assert!(after(file(), given(List::File, 0, "out")).is_ok());
    Ok(())
}

#[test]
fn a_frame_is_kept_once_and_let_go_and_one_that_names_no_node_is_refused() -> Result {
    let frame = |text: &str| serde_json::from_value(json!(text));
    let twice = Edit::All(vec![
        Edit::Keep(frame("c/frame")?, true),
        Edit::Keep(frame("c/frame")?, true),
        Edit::Keep(frame("a/frame")?, false),
    ]);
    assert_eq!(
        after(file(), twice)?["keep"],
        json!(["b/frame", "t/out", "c/frame"])
    );
    let why = refused(file(), Edit::Keep(frame("z/frame")?, true))?;
    assert_eq!(why, "'z/frame' in `keep` names no node of the file");
    Ok(())
}

#[test]
fn an_all_says_where_each_node_stood_before_the_first_of_its_edits() -> Result {
    let both = Edit::All(vec![
        Edit::Remove(List::File, vec![0]),
        add(
            List::File,
            json!([node(
                "late",
                "limit",
                json!([])
            )]),
        )?,
        Edit::Remove(List::File, vec![1]),
    ]);
    let made = applied(file(), &both)?;
    let stood = |at| Some(spot(List::File, at));
    assert_eq!(
        made.came.nodes[&List::File],
        [
            stood(1),
            stood(3),
            stood(4),
            None
        ]
    );
    Ok(())
}

#[test]
fn a_node_added_by_its_block_takes_an_id_that_is_free_and_lies_where_it_is_put() -> Result {
    let edit = added(&document(file())?, &List::File, "limit", (30, 40));
    let after = after(file(), edit)?;
    let limit =
        json!({ "id": "limit_1", "block": "limit", "args": {}, "ui": { "x": 30, "y": 40 } });
    assert_eq!(after["nodes"][5], limit);
    // a card of a group is added alike, and the first id that is free is taken
    let mut used = file();
    used["nodes"][0]["id"] = json!("trim_1");
    let edit = added(&document(used.clone())?, &List::File, "trim", (0, 0));
    assert_eq!(after_of(used, edit)?, json!(["trim_2", "trim"]));
    Ok(())
}

/// Returns the id and the block of the last node of the file `fields` after `edit`.
fn after_of(
    fields: Value,
    edit: Edit,
) -> Result<Value> {
    let after = after(fields, edit)?;
    let last = after["nodes"]
        .as_array()
        .and_then(|nodes| nodes.last())
        .ok_or("the file has no node")?;
    Ok(json!([last["id"], last["block"]]))
}

#[test]
fn a_group_put_in_as_a_copy_leaves_its_nodes_and_no_card_of_it() -> Result {
    let mut grouped = file();
    grouped["groups"]["pair"] = json!({ "nodes": [
        { "id": "b", "block": "limit", "ui": { "x": 10, "y": 10 } },
        { "id": "e", "block": "limit", "inputs": ["b/frame"], "ui": { "x": 110, "y": 30 } },
    ] });
    let edit = copied_in(
        &document(grouped.clone())?,
        &List::File,
        &"pair".into(),
        (300, 200),
    );
    let after = after(grouped, edit)?;
    // each node where it lay in the group, moved to where the copy was put; `b` is taken
    let copied = json!([
        { "id": "b_2", "block": "limit", "args": {}, "ui": { "x": 300, "y": 200 } },
        { "id": "e", "block": "limit", "inputs": ["b_2/frame"], "args": {},
          "ui": { "x": 400, "y": 220 } },
    ]);
    assert_eq!(
        json!([
            after["nodes"][5],
            after["nodes"][6]
        ]),
        copied
    );
    assert!(after["groups"]["pair"].is_object());
    Ok(())
}
