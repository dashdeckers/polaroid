//! Groups unfolded: the nodes of a group under each use by path, and the wires led to them.

mod refused;

use serde_json::{Result, Value, json};

use super::{checked, faults, node, order, reads};

/// Returns the group `export`: an `input` node `rows`, a filter `keep`, an `output` node `written`.
fn export() -> Value {
    json!({ "export": { "nodes": [
        node("rows", "input", json!([])),
        node("keep", "filter", json!(["rows/frame"])),
        node("written", "output", json!(["keep/frame"])),
    ] } })
}

/// Returns a file of a source `a`, a use `left` of `export` over it, and `top` over what it gives.
fn file() -> Value {
    json!({
        "nodes": [
            node("a", "scan", json!([])),
            node("left", "export", json!(["a/frame"])),
            node("top", "filter", json!(["left/written"])),
        ],
        "groups": export(),
        "keep": ["left/written"],
    })
}

/// Returns `Some` of a frame as text.
fn wire(frame: &str) -> Option<String> {
    Some(frame.to_owned())
}

#[test]
fn the_nodes_of_a_group_come_right_after_each_use_under_its_path() -> Result<()> {
    let pipeline = checked(file())?;
    assert_eq!(
        order(&pipeline),
        "a left left/rows left/keep left/written top"
    );
    let kind = |id: &str| {
        pipeline
            .node(&id.into())
            .map(|node| (node.block.as_str(), node.is_use))
    };
    assert_eq!(kind("left"), Some(("export", true)));
    assert_eq!(kind("left/keep"), Some(("filter", false)));
    assert_eq!(faults(&pipeline), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_wire_is_led_under_the_path_and_to_the_output_node_it_names() -> Result<()> {
    let pipeline = checked(file())?;
    assert_eq!(reads(&pipeline, "left/keep"), [wire("left/rows/frame")]);
    assert_eq!(reads(&pipeline, "left/written"), [wire("left/keep/frame")]);
    assert_eq!(reads(&pipeline, "top"), [wire("left/written/frame")]);
    Ok(())
}

#[test]
fn a_reason_names_a_wire_as_it_is_written() -> Result<()> {
    let mut file = file();
    if let Some(nodes) = file["groups"]["export"]["nodes"].as_array_mut() {
        nodes[1]["args"] = json!({});
        nodes.push(node("late", "filter", json!(["written/frame"])));
    }
    let faults = faults(&checked(file)?);
    let reads = |id: &str| {
        let reads = format!("{id}: reads ");
        faults
            .iter()
            .find_map(|fault| fault.strip_prefix(&reads))
    };
    assert_eq!(reads("top"), Some("'left/written', which is faulty"));
    // in its own list an `output` node is read by its frame, as any node is
    assert_eq!(
        reads("left/late"),
        Some("'left/written/frame', which is faulty")
    );
    Ok(())
}

#[test]
fn the_input_nodes_of_a_use_take_its_wires_by_place() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            node("a", "scan", json!([])),
            node("b", "scan", json!([])),
            node("both", "pair", json!(["a/frame", "b/frame"])),
            node("one", "pair", json!(["b/frame"])),
        ],
        "groups": { "pair": { "nodes": [
            node("first", "input", json!([])),
            node("join", "join", json!(["first/frame", "second/frame"])),
            node("second", "input", json!([])),
        ] } },
    }))?;
    assert_eq!(reads(&pipeline, "both"), []);
    assert_eq!(reads(&pipeline, "both/first"), [wire("a/frame")]);
    assert_eq!(reads(&pipeline, "both/second"), [wire("b/frame")]);
    // where the use has no wire, its `input` node reads none
    assert_eq!(reads(&pipeline, "one/second"), [None]);
    Ok(())
}

#[test]
fn the_frames_the_file_keeps_are_led_as_wires_are() -> Result<()> {
    let mut file = file();
    file["keep"] = json!([
        "left/written",
        "a/frame",
        "left/kept"
    ]);
    let pipeline = checked(file)?;
    let kept: Vec<String> = pipeline
        .kept()
        .iter()
        .map(ToString::to_string)
        .collect();
    // a frame that the group does not give stays a frame of the use
    assert_eq!(
        kept,
        [
            "left/written/frame",
            "a/frame",
            "left/kept"
        ]
    );
    Ok(())
}

#[test]
fn groups_nest_and_the_path_grows() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            node("x", "scan", json!([])),
            node("a", "outer", json!(["x/frame"])),
        ],
        "groups": {
            "outer": { "nodes": [
                node("rows", "input", json!([])),
                node("keep", "filter", json!(["rows/frame"])),
                node("b", "inner", json!(["keep/frame"])),
                node("last", "filter", json!(["b/done"])),
            ] },
            "inner": { "nodes": [
                node("rows", "input", json!([])),
                node("keep", "filter", json!(["rows/frame"])),
                node("done", "output", json!(["keep/frame"])),
            ] },
        },
    }))?;
    assert_eq!(
        order(&pipeline),
        "x a a/rows a/keep a/b a/b/rows a/b/keep a/b/done a/last"
    );
    assert_eq!(reads(&pipeline, "a/b/rows"), [wire("a/keep/frame")]);
    assert_eq!(reads(&pipeline, "a/last"), [wire("a/b/done/frame")]);
    assert_eq!(faults(&pipeline), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_wire_is_led_to_a_use_that_comes_later_in_the_list() -> Result<()> {
    let pipeline = checked(json!({
        "nodes": [
            node("top", "filter", json!(["left/written"])),
            node("left", "export", json!(["a/frame"])),
            node("a", "scan", json!([])),
        ],
        "groups": export(),
    }))?;
    assert_eq!(reads(&pipeline, "top"), [wire("left/written/frame")]);
    assert_eq!(faults(&pipeline), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_chain_of_thousands_of_nested_groups_is_checked_without_a_crash() -> Result<()> {
    let levels = 5000;
    let groups: serde_json::Map<String, Value> = (0..levels)
        .map(|level| {
            let inner = match level + 1 < levels {
                true => node("g", &format!("g{}", level + 1), json!([])),
                false => node("g", "scan", json!([])),
            };
            (format!("g{level}"), json!({ "nodes": [inner] }))
        })
        .collect();
    let file = json!({ "nodes": [node("g", "g0", json!([]))], "groups": groups });
    let pipeline = checked(file)?;
    assert_eq!(
        pipeline
            .order()
            .len(),
        levels + 1
    );
    assert_eq!(faults(&pipeline), Vec::<String>::new());
    Ok(())
}
