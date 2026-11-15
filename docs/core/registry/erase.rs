//! A block read from its args: the files it reads and writes, and its calls with their faults.

use std::fs::File;
use std::path::{Path, PathBuf};

use polaroid_core::registry::{Erased, Writes};
use polaroid_core::{Fault, Stage};
use polars::prelude::*;
use serde_json::json;

use super::{planned, refused};
use crate::blocks::{Scratch, csv, input, registry, sunk, three};
use crate::temporary;

/// Returns the block `name` read with `args`, or panics if they are refused.
fn read(
    name: &str,
    args: serde_json::Value,
) -> Erased {
    let Ok(read) = registry().read(name, &args, Path::new("")) else {
        panic!("`{name}` refused its args");
    };
    read
}

#[test]
fn the_files_a_block_reads_and_writes_are_known_once_its_args_are_read() {
    let scan = read("scan", json!({ "path": "trips.csv" }));
    assert_eq!(scan.reads(), [(PathBuf::from("trips.csv"), false)]);
    assert!(
        scan.target()
            .is_none()
    );
    let save = read("save_csv", json!({ "path": "a.csv" }));
    let Some((path, Writes::Sink(format))) = save.target() else {
        panic!("`save_csv` does not sink");
    };
    assert_eq!((path, format.extension()), (Path::new("a.csv"), "csv"));
    let write = read("write_csv", json!({ "path": "b.csv" }));
    let Some((path, Writes::Write(_))) = write.target() else {
        panic!("`write_csv` does not write");
    };
    assert_eq!(path, Path::new("b.csv"));
    let each = read("write_each", json!({ "directory": "c" }));
    let Some((path, Writes::WriteFiles(_))) = each.target() else {
        panic!("`write_each` does not write files");
    };
    assert_eq!(path, Path::new("c"));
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
    let rows = three()?;
    let directory = Scratch::new();
    for (name, args) in [
        ("save_csv", json!({ "path": "a.csv" })),
        ("write_csv", json!({ "path": "b.csv" })),
        ("write_each", json!({ "directory": "c" })),
    ] {
        let block = read(name, args);
        let file = || {
            File::create(
                directory
                    .0
                    .join(name),
            )
        };
        let done = match block.target() {
            Some((_, Writes::Sink(format))) => {
                Ok(sunk(rows.clone().lazy(), format.clone(), file()?)?)
            }
            Some((_, Writes::Write(write))) => write(rows.clone(), file()?),
            Some((_, Writes::WriteFiles(write))) => write(rows.clone(), &directory),
            None => panic!("`{name}` writes nothing"),
        };
        assert_eq!(done, Ok(()), "{name}");
    }
    assert_eq!(
        csv(&directory
            .0
            .join("save_csv"))?,
        rows
    );
    assert_eq!(
        csv(&directory
            .0
            .join("write_csv"))?,
        rows
    );
    assert_eq!(directory.text("2.txt"), Some("3".to_owned()));
    Ok(())
}

#[test]
fn a_refusal_of_write_is_a_fault_at_stage_run_with_its_row() -> PolarsResult<()> {
    let directory = Scratch::new();
    let block = read("write_csv", json!({ "path": "b.csv" }));
    let Some((_, Writes::Write(write))) = block.target() else {
        panic!("the block does not write");
    };
    let expected = Fault {
        row: Some(1),
        ..Fault::new(Stage::Run, "a negative `n` is not written")
    };
    let file = File::create(
        directory
            .0
            .join("b.csv"),
    )?;
    assert_eq!(write(df!("n" => [1i64, -2])?, file), Err(expected));
    let gone = Scratch(temporary());
    let block = read("write_each", json!({ "directory": "c" }));
    let Some((_, Writes::WriteFiles(write))) = block.target() else {
        panic!("the block does not write files");
    };
    let stage = write(three()?, &gone).map_err(|fault| fault.stage);
    assert_eq!(stage, Err(Stage::Run));
    Ok(())
}

#[test]
fn a_panic_in_block_code_is_a_fault_at_stage_panic() -> PolarsResult<()> {
    let rows = three()?;
    let broke = |call: &str| Some(Fault::new(Stage::Panic, format!("{call} broke")));
    for (name, call) in [
        ("panics", "deserialize"),
        ("panics", "valid"),
        ("panics", "reads"),
        ("panics", "target"),
        ("panics_in_sink", "format"),
    ] {
        let fault = refused(&registry(), name, json!({ "during": call }));
        assert_eq!(fault, broke(call));
    }
    let plan = read("panics", json!({ "during": "plan" })).plan(vec![input(&rows)]);
    assert_eq!(plan.err(), broke("plan"));
    let directory = Scratch::new();
    let block = read("panics", json!({ "during": "write" }));
    let Some((_, Writes::Write(write))) = block.target() else {
        panic!("the block does not write");
    };
    let file = File::create(
        directory
            .0
            .join("panics.csv"),
    )?;
    assert_eq!(write(rows.clone(), file).err(), broke("write"));
    let block = read("panics_in_files", json!({ "during": "write" }));
    let Some((_, Writes::WriteFiles(write))) = block.target() else {
        panic!("the block does not write files");
    };
    assert_eq!(write(rows, &directory).err(), broke("write"));
    Ok(())
}
