//! The columns and the plans of frames, asked of a pipeline, and the nodes that write.

use std::path::Path;

use polaroid_core::FrameId;
use polaroid_core::registry::Writes;
use polars::prelude::DataType;
use serde_json::{Map, Value, json};

use super::{Result, collected, example, frame, rows};
use crate::blocks::registry;
use crate::check::{checked, node, set};

#[test]
fn the_columns_of_a_frame_are_those_that_check_found() -> Result {
    let pipeline = example()?;
    let columns = pipeline.columns(&frame("split/dropped"))?;
    let names: Vec<&str> = columns
        .iter_names()
        .map(|name| name.as_str())
        .collect();
    assert_eq!(names, ["n"]);
    assert_eq!(columns.get("n"), Some(&DataType::Int64));
    Ok(())
}

#[test]
fn a_frame_without_columns_returns_the_fault_that_says_why() -> Result {
    let pipeline = example()?;
    let why = |frame: &FrameId| {
        pipeline
            .columns(frame)
            .err()
            .map(|fault| fault.to_string())
    };
    let said: Vec<Option<String>> = [
        "nope/frame",
        "split/third",
        "gone/frame",
        "half/frame",
        "left/keep",
    ]
    .map(|text| why(&frame(text)))
    .into();
    assert_eq!(
        said,
        [
            Some("nope: there is no node 'nope'".to_owned()),
            Some("split: `split` gives no output 'third'".to_owned()),
            Some("gone: no block or group is called `nothing`".to_owned()),
            Some("half: input 'right' is not wired".to_owned()),
            Some("left: `export` gives no output 'keep'".to_owned()),
        ]
    );
    // a frame in `keep` that no node gives is refused when it is asked for
    let faults: Vec<Option<String>> = pipeline
        .kept()
        .iter()
        .map(why)
        .collect();
    let kept = "left: `export` gives no output 'kept'".to_owned();
    assert_eq!(faults, [None, Some(kept)]);
    Ok(())
}

#[test]
fn plans_are_built_when_asked_from_the_plans_of_what_they_read() -> Result {
    let pipeline = example()?;
    let asked = [
        "split/kept",
        "half/frame",
        "split/dropped",
        "left/written",
    ];
    assert_eq!(
        collected(&pipeline, &asked),
        [
            Ok(vec![2, 3]),
            Err("half: input 'right' is not wired".to_owned()),
            Ok(vec![1]),
            Ok(vec![2, 3]),
        ]
    );
    Ok(())
}

#[test]
fn a_pipeline_given_more_args_of_a_node_reads_its_block_again_and_is_left_as_it_was() -> Result {
    let some = node("some", "filter", json!(["in/frame"]));
    let pipeline = checked(json!({ "nodes": [rows("in"), some] }))?;
    let more = |args: Value| {
        let args = args
            .as_object()
            .cloned()
            .unwrap_or_default();
        pipeline.given(&registry(), &"in".into(), args)
    };
    let given = more(json!({ "columns": { "n": [7, 0] } })).ok_or("the block takes them")?;
    assert_eq!(collected(&given, &["some/frame"]), [Ok(vec![7])]);
    assert_eq!(collected(&pipeline, &["some/frame"]), [Ok(vec![1, 2, 3])]);
    // args that its block refuses, and a node that holds no block, give none
    assert!(more(json!({ "nope": 1 })).is_none());
    let nowhere = pipeline.given(&registry(), &"gone".into(), Map::new());
    assert!(nowhere.is_none());
    Ok(())
}

#[test]
fn a_plan_reads_no_file_until_it_is_collected() -> Result {
    let scan = node("in", "scan", json!([]));
    let pipeline = checked(json!({ "nodes": [
        set(scan, "args", json!({ "path": "nowhere/in.csv" }))
    ] }))?;
    let [plan] = &pipeline.plans(&[frame("in/frame")])[..] else {
        return Err("one plan was asked for".into());
    };
    assert!(
        plan.clone()?
            .collect()
            .is_err()
    );
    Ok(())
}

#[test]
fn a_long_chain_is_planned_and_run() -> Result {
    let mut nodes = vec![rows("f0")];
    nodes.extend((1..5000).map(|n| {
        node(
            &format!("f{n}"),
            "filter",
            json!([format!("f{}/frame", n - 1)]),
        )
    }));
    let pipeline = checked(json!({ "nodes": nodes }))?;
    assert_eq!(collected(&pipeline, &["f4999/frame"]), [Ok(vec![1, 2, 3])]);
    Ok(())
}

#[test]
fn the_writes_are_the_sound_nodes_that_write_in_order() -> Result {
    let write = |id: &str, block: &str, inputs: Value, path: &str| {
        set(node(id, block, inputs), "args", json!({ "path": path }))
    };
    let faulty = write("faulty", "save_csv", json!(["rows/frame"]), "c.csv");
    let faulty = set(faulty, "with", json!({ "tax": 1 }));
    let pipeline = checked(json!({ "nodes": [
        rows("rows"),
        write("sunk", "save_csv", json!(["rows/frame"]), "a.csv"),
        write("written", "write_csv", json!(["rows/frame"]), "b.csv"),
        write("incomplete", "write_csv", json!([null]), "d.csv"),
        set(node("each", "write_each", json!(["rows/frame"])), "args", json!({ "directory": "e" })),
        faulty,
        node("kept", "filter", json!(["rows/frame"])),
    ] }))?;
    let writes: Vec<(String, &Path, &str)> = pipeline
        .writes()
        .map(|writing| {
            let how = match writing.writes {
                Writes::Sink(format) => format.extension(),
                Writes::Write(_) => "write",
                Writes::WriteFiles(_) => "write files",
            };
            (
                writing
                    .frame
                    .to_string(),
                writing.target,
                how,
            )
        })
        .collect();
    assert_eq!(
        writes,
        [
            ("sunk/frame".to_owned(), Path::new("a.csv"), "csv"),
            ("written/frame".to_owned(), Path::new("b.csv"), "write"),
            ("each/frame".to_owned(), Path::new("e"), "write files"),
        ]
    );
    Ok(())
}

#[test]
fn a_run_has_every_writer_of_a_sound_file_or_the_first_fault_of_one_that_is_not() -> Result {
    let save = |id: &str, inputs: Value| {
        let path = json!({ "path": format!("{id}.csv") });
        set(node(id, "write_csv", inputs), "args", path)
    };
    let one = || save("one", json!(["rows/frame"]));
    let open = save("open", json!([null]));
    let sound = checked(json!({ "nodes": [rows("rows"), one(), open] }))?;
    assert_eq!(sound.writers(), Ok(vec!["one".into()]));

    let odd = node("odd", "filter", json!(["rows/frame"]));
    let odd = set(odd, "with", json!({ "tax": 1 }));
    let below = save("below", json!(["odd/frame"]));
    let faulty = checked(json!({ "nodes": [rows("rows"), one(), below, odd] }))?;
    let refused = faulty
        .writers()
        .err()
        .and_then(|fault| fault.node.clone());
    // `one` is sound and is refused with the rest, and the fault is the one that `below` reads
    assert_eq!(refused, Some("odd".into()));
    Ok(())
}
