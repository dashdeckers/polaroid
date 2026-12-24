//! A file checked: the core's check, from the directory of the file opened.

use polaroid_core::{Fault, FrameId, NodeId, Stage, State};
use polaroid_work::{Check, Worker};
use polars::prelude::{DataType, Field, Schema};
use serde_json::{Value, json};

use crate::{Result, Scratch, checked, keep, rows};

/// Returns a worker over the built-in blocks, with no file opened and no plugin.
fn worker() -> Worker {
    Worker::new(polaroid_builtins::blocks(), Err("no user".to_owned()))
}

/// Returns a file of a table, its first rows written, a limit of text and a limit that reads none.
fn file() -> Value {
    json!({
        "values": { "most": 2 },
        "nodes": [
            rows(),
            { "id": "top", "block": "limit", "inputs": ["rows/frame"],
              "args": { "n": { "$value": "most" } } },
            { "id": "save", "block": "write_csv", "inputs": ["top/frame"],
              "args": { "path": "top.csv" } },
            { "id": "bad", "block": "limit", "inputs": ["rows/frame"], "args": { "n": "many" } },
            { "id": "loose", "block": "limit", "inputs": [null] },
        ],
    })
}

/// Returns the columns of the table `rows`.
fn columns() -> Schema {
    Schema::from_iter([
        Field::new("n".into(), DataType::Int64),
        Field::new("s".into(), DataType::String),
    ])
}

/// Returns in a word how the node `id` stands in `check`, and the stage of its fault.
fn state(
    check: &Check,
    id: &str,
) -> Option<(&'static str, Option<Stage>)> {
    Some(
        match &check
            .nodes
            .get(&NodeId::from(id))?
            .state
        {
            State::Sound => ("sound", None),
            State::Incomplete(fault) => ("incomplete", Some(fault.stage)),
            State::Faulty(fault) => ("faulty", Some(fault.stage)),
        },
    )
}

#[test]
fn a_check_tells_how_each_node_stands_what_it_reads_and_which_nodes_write() -> Result {
    let check = checked(&mut worker(), file(), &[])?;
    assert_eq!(check.revision, 4);
    assert!(
        check
            .file
            .is_empty()
            && check
                .shown
                .is_empty()
    );
    assert_eq!(check.nodes.len(), 5);
    for id in ["rows", "top", "save"] {
        assert_eq!(state(&check, id), Some(("sound", None)), "{id}");
    }
    assert_eq!(state(&check, "bad"), Some(("faulty", Some(Stage::Args))));
    assert_eq!(
        state(&check, "loose"),
        Some(("incomplete", Some(Stage::Graph)))
    );
    let top = &check.nodes[&NodeId::from("top")];
    assert_eq!((top.block.as_str(), top.is_enabled), ("limit", true));
    assert_eq!(
        top.inputs,
        [Some(FrameId::new(
            "rows".into(),
            "frame"
        ))]
    );
    assert_eq!(check.nodes[&NodeId::from("loose")].inputs, [None]);
    let writes = check
        .nodes
        .iter()
        .filter(|(_, found)| found.writes)
        .map(|(id, _)| id.as_str());
    assert_eq!(Vec::from_iter(writes), ["save"]);
    Ok(())
}

#[test]
fn a_check_tells_the_writers_of_a_run_or_the_fault_that_keeps_it_from_writing() -> Result {
    let mut file = file();
    let refused = checked(&mut worker(), file.clone(), &[])?.writers;
    let node = refused
        .err()
        .and_then(|fault| fault.node);
    assert_eq!(node, Some("bad".into()));
    // the limit that waits for a wire is no fault
    file["nodes"][3]["args"] = json!({ "n": 1 });
    let check = checked(&mut worker(), file, &[])?;
    assert_eq!(check.writers, Ok(vec!["save".into()]));
    Ok(())
}

#[test]
fn a_check_gives_the_columns_and_resolved_args_of_the_nodes_shown_and_of_no_other() -> Result {
    let check = checked(&mut worker(), file(), &["top", "loose", "gone"])?;
    assert_eq!(check.shown.len(), 2);
    let top = &check.shown[&NodeId::from("top")];
    assert_eq!(top.inputs, [Some(Ok(columns()))]);
    assert_eq!(
        top.outputs
            .get("frame"),
        Some(&Ok(columns()))
    );
    assert_eq!(top.args, Some(json!({ "n": 2 })));
    let loose = &check.shown[&NodeId::from("loose")];
    assert_eq!(loose.inputs, [None]);
    let why = loose.outputs["frame"]
        .as_ref()
        .err()
        .map(|fault| fault.stage);
    assert_eq!(why, Some(Stage::Graph));
    Ok(())
}

#[test]
fn a_check_gives_the_holes_of_each_group_and_of_each_named_expression() -> Result {
    let least = json!({ "BinaryExpr": {
        "left": { "Column": "n" }, "op": "Gt", "right": { "$arg": "least" },
    } });
    let file = json!({
        "expressions": { "big": least, "all": { "Column": "n" } },
        "groups": { "keep": keep() },
        "nodes": [rows(), { "id": "card", "block": "keep", "inputs": ["rows/frame"] }],
    });
    let check = checked(&mut worker(), file, &["card"])?;
    let holes = |holes: &std::result::Result<Value, Fault>| {
        let schema = holes
            .as_ref()
            .map_err(|fault| fault.why.clone())?;
        let names: Vec<String> = schema["properties"]
            .as_object()
            .into_iter()
            .flat_map(|holes| {
                holes
                    .keys()
                    .cloned()
            })
            .collect();
        Ok::<_, String>(names)
    };
    assert_eq!(holes(&check.holes["keep"]), Ok(vec!["keep".to_owned()]));
    assert_eq!(holes(&check.functions["big"]), Ok(vec!["least".to_owned()]));
    assert_eq!(holes(&check.functions["all"]), Ok(Vec::new()));
    // a card of a group gives what the `output` nodes of its group give
    let card = &check.shown[&NodeId::from("card")];
    assert_eq!(
        card.outputs
            .keys()
            .collect::<Vec<_>>(),
        ["frame"]
    );
    Ok(())
}

#[test]
fn a_relative_source_starts_at_the_directory_of_the_file_opened() -> Result {
    let scratch = Scratch::new()?;
    scratch.write("work/in.csv", "n\n1\n2\n")?;
    let file =
        || json!({ "nodes": [{ "id": "in", "block": "scan_csv", "args": { "path": "in.csv" } }] });
    let read = |check: Check| {
        check.shown[&NodeId::from("in")].outputs["frame"]
            .clone()
            .map_err(|fault| fault.stage)
    };
    let (mut opened, _) = scratch.opened(&[])?;
    let n = Schema::from_iter([Field::new(
        "n".into(),
        DataType::String,
    )]);
    assert_eq!(read(checked(&mut opened, file(), &["in"])?), Ok(n));
    assert_eq!(
        read(checked(&mut worker(), file(), &["in"])?),
        Err(Stage::Columns)
    );
    Ok(())
}
