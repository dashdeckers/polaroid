//! A block read from its args: the files it reads and writes, and its calls with their faults.

use std::path::{Path, PathBuf};

use polaroid_core::registry::{Erased, Writes};
use polaroid_core::{Fault, Stage};
use polars::prelude::*;
use serde_json::json;

use super::{planned, refused};
use crate::blocks::{csv, input, polars_path, registry, three};
use crate::temporary;

/// Returns the block `name` read with `args`, or panics if they are refused.
fn read(
    name: &str,
    args: serde_json::Value,
) -> Erased {
    let Ok(read) = registry().read(name, &args) else {
        panic!("`{name}` refused its args");
    };
    read
}

#[test]
fn the_files_a_block_reads_and_writes_are_known_once_its_args_are_read() {
    let scan = read("scan", json!({ "path": "trips.csv" }));
    assert_eq!(scan.reads(), [PathBuf::from("trips.csv")]);
    assert!(
        scan.target()
            .is_none()
    );
    let save = read("save_csv", json!({ "path": "a.csv" }));
    let Some((path, Writes::Sink(_))) = save.target() else {
        panic!("`save_csv` does not sink");
    };
    assert_eq!(path, Path::new("a.csv"));
    let write = read("write_csv", json!({ "path": "b.csv" }));
    let Some((path, Writes::Write(_))) = write.target() else {
        panic!("`write_csv` does not write");
    };
    assert_eq!(path, Path::new("b.csv"));
}

#[test]
fn plan_is_given_as_many_inputs_as_the_block_reads() -> PolarsResult<()> {
    let registry = registry();
    let rows = three()?;
    let split = json!({ "predicate": { "BinaryExpr": {
        "left": { "Column": "n" }, "op": "Gt", "right": { "Literal": { "Dyn": { "Int": 1 } } },
    } } });
    let both = planned(&registry, "split", split.clone(), &[&rows]);
    assert_eq!(
        both,
        Ok(vec![
            df!("n" => [2i64, 3])?,
            df!("n" => [1i64])?
        ])
    );
    let why = "the block reads 1 inputs, and 2 were given";
    let twice = planned(&registry, "split", split, &[&rows, &rows]);
    assert_eq!(twice, Err(Fault::new(Stage::Plan, why)));
    Ok(())
}

#[test]
fn a_refusal_of_plan_is_a_fault_at_stage_plan_at_its_arg() -> PolarsResult<()> {
    let rows = three()?;
    let fault = planned(&registry(), "join", json!({ "on": "id" }), &[&rows, &rows]).err();
    let why = "the left frame has no column `id`";
    let expected = Fault {
        at: Some("/on".into()),
        ..Fault::new(Stage::Plan, why)
    };
    assert_eq!(fault, Some(expected));
    Ok(())
}

#[test]
fn the_caller_matches_on_the_target_to_sink_or_to_write() -> PolarsResult<()> {
    let (sunk, written) = (temporary(), temporary());
    let rows = three()?;
    for (name, path) in [
        ("save_csv", &sunk),
        ("write_csv", &written),
    ] {
        let block = read(name, json!({ "path": path }));
        let done = match block.target() {
            Some((path, Writes::Sink(sink))) => {
                let to = SinkTarget::Path(polars_path(path));
                sink(input(&rows), to).map(|plan| {
                    plan.collect()
                        .map(drop)
                })
            }
            Some((_, Writes::Write(write))) => write(rows.clone()).map(Ok),
            None => panic!("`{name}` writes nothing"),
        };
        assert_eq!(done.map(|polars| polars.is_ok()), Ok(true));
        assert_eq!(csv(path)?, rows);
        std::fs::remove_file(path).ok();
    }
    Ok(())
}

#[test]
fn a_refusal_of_write_is_a_fault_at_stage_run_with_its_row() -> PolarsResult<()> {
    let rows = df!("n" => [1i64, -2])?;
    let block = read("write_csv", json!({ "path": "never.csv" }));
    let Some((_, Writes::Write(write))) = block.target() else {
        panic!("the block does not write");
    };
    let expected = Fault {
        row: Some(1),
        ..Fault::new(Stage::Run, "a negative `n` is not written")
    };
    assert_eq!(write(rows), Err(expected));
    Ok(())
}

#[test]
fn a_panic_in_block_code_is_a_fault_at_stage_panic() -> PolarsResult<()> {
    let rows = three()?;
    let broke = |call: &str| Some(Fault::new(Stage::Panic, format!("{call} broke")));
    for call in [
        "deserialize",
        "valid",
        "reads",
        "target",
    ] {
        let fault = refused(&registry(), "panics", json!({ "during": call }));
        assert_eq!(fault, broke(call));
    }
    let plan = read("panics", json!({ "during": "plan" })).plan(vec![input(&rows)]);
    assert_eq!(plan.err(), broke("plan"));
    let block = read("panics_in_sink", json!({ "during": "sink" }));
    let Some((_, Writes::Sink(sink))) = block.target() else {
        panic!("the block does not sink");
    };
    let to = SinkTarget::Path(polars_path(Path::new("never.csv")));
    assert_eq!(sink(input(&rows), to).err(), broke("sink"));
    let block = read("panics", json!({ "during": "write" }));
    let Some((_, Writes::Write(write))) = block.target() else {
        panic!("the block does not write");
    };
    assert_eq!(write(rows).err(), broke("write"));
    Ok(())
}
