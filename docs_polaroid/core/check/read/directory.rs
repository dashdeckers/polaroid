//! Reading: a relative path a block reads starts at the pipeline's directory, given to `check`.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use polaroid_core::{FrameId, Group, Kernels, Name, Pipeline, Stage, check};
use serde_json::{Value, json};

use super::alone;
use crate::blocks::{Scratch, registry};
use crate::check::{document, fault_at, node};

/// The result of a test that may fail in Polars or in writing a file.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// Returns the pipeline of `nodes`, checked in `pipeline_directory`, or with no place where none.
fn checked_in(
    nodes: Value,
    pipeline_directory: Option<&Path>,
) -> Result<Pipeline> {
    let file = document(json!({ "nodes": nodes }))?;
    Ok(check(
        &file,
        &registry(),
        &Kernels::default(),
        pipeline_directory,
    ))
}

/// Returns the path that an `echo` of `args` was handed, and the path it reads as written.
fn handed(
    args: Value,
    pipeline_directory: &str,
) -> Result<(String, Vec<(PathBuf, bool)>)> {
    let echo = alone("echo", "echo", args);
    let pipeline = checked_in(json!([echo]), Some(Path::new(pipeline_directory)))?;
    let [plan] = &pipeline.plans(&[FrameId::new(
        "echo".into(),
        "frame",
    )])[..] else {
        return Err("no plan".into());
    };
    let rows = plan
        .clone()?
        .collect()?;
    let handed = rows
        .column("path")?
        .str()?
        .get(0)
        .ok_or("no row")?
        .to_owned();
    let written = pipeline
        .block(&"echo".into())
        .ok_or("no block")?
        .reads()
        .to_vec();
    Ok((handed, written))
}

#[test]
fn a_relative_path_starts_at_the_pipelines_directory_a_tilde_too_and_an_absolute_one_is_kept()
-> Result {
    for (path, read) in [
        ("trips.csv", "/data/plant/trips.csv"),
        ("../trips.csv", "/data/plant/../trips.csv"),
        ("/elsewhere/trips.csv", "/elsewhere/trips.csv"),
        ("~/trips.csv", "/data/plant/~/trips.csv"),
    ] {
        let (handed, written) = handed(json!({ "path": path }), "/data/plant")?;
        assert_eq!(handed, read);
        assert_eq!(written, [(PathBuf::from(path), false)]);
    }
    Ok(())
}

#[test]
fn the_pipelines_directory_is_escaped_where_a_path_is_a_glob_so_that_its_name_stays_a_name()
-> Result {
    let directory = "/data [old]/a*b?c";
    for (path, read) in [
        ("trips.csv", "/data [old]/a*b?c/trips.csv"),
        ("eu/*.csv", "/data [[]old[]]/a[*]b[?]c/eu/*.csv"),
    ] {
        assert_eq!(handed(json!({ "path": path }), directory)?.0, read);
    }
    Ok(())
}

#[test]
fn a_path_read_as_plain_text_is_joined_as_it_is_and_kept_as_written_with_its_answer() -> Result {
    let args = json!({ "path": "eu [old].csv", "plain": true });
    let (handed, written) = handed(args, "/data [old]")?;
    assert_eq!(handed, "/data [old]/eu [old].csv");
    assert_eq!(written, [(PathBuf::from("eu [old].csv"), false)]);
    Ok(())
}

#[test]
fn the_rules_that_read_a_path_as_text_judge_it_as_written() -> Result {
    let nodes = json!([
        alone("url", "echo", json!({ "path": "file:trips.csv" })),
        alone("empty", "echo", json!({ "path": "" })),
    ]);
    let pipeline = checked_in(nodes, Some(Path::new("/data/plant")))?;
    let why = "the source `file:trips.csv` names a scheme, and a block reads files on this machine \
               only";
    assert_eq!(
        fault_at(&pipeline, "url").map(|(_, _, said)| said),
        Some(why.to_owned())
    );
    let why = "the source is empty, and must name a file, a directory or a glob";
    assert_eq!(
        fault_at(&pipeline, "empty").map(|(_, _, said)| said),
        Some(why.to_owned())
    );
    Ok(())
}

#[test]
fn a_relative_source_of_a_file_with_no_place_is_refused() -> Result {
    let relative = |path: &str| {
        format!(
            "the file is not saved yet, so the source `{path}` has no directory to start from: save \
             the file, or give the whole path"
        )
    };
    for (path, why) in [
        ("trips.csv", Some(relative("trips.csv"))),
        ("../trips.csv", Some(relative("../trips.csv"))),
        ("eu/*.csv", Some(relative("eu/*.csv"))),
        ("/elsewhere/trips.csv", None),
        (
            "",
            Some("the source is empty, and must name a file, a directory or a glob".to_owned()),
        ),
    ] {
        let echo = alone("echo", "echo", json!({ "path": path }));
        let pipeline = checked_in(json!([echo]), None)?;
        let fault = fault_at(&pipeline, "echo").map(|(stage, _, said)| (stage, said));
        assert_eq!(fault, why.map(|why| (Stage::Args, why)), "{path}");
    }
    Ok(())
}

#[test]
fn two_pipelines_in_two_directories_are_checked_in_one_process_and_each_reads_its_own_file()
-> Result {
    let scratch = Scratch::new();
    let mut read = Vec::new();
    for (directory, n) in [("one", 1), ("two", 2)] {
        let directory = scratch
            .0
            .join(directory);
        fs::create_dir(&directory)?;
        fs::write(directory.join("in.csv"), format!("n\n{n}\n"))?;
        let scan = alone("scan", "scan", json!({ "path": "in.csv" }));
        read.push(checked_in(json!([scan]), Some(&directory))?);
    }
    for (pipeline, n) in read
        .iter()
        .zip([1i64, 2])
    {
        let [plan] = &pipeline.plans(&[FrameId::new(
            "scan".into(),
            "frame",
        )])[..] else {
            return Err("no plan".into());
        };
        let rows = plan
            .clone()?
            .collect()?;
        assert_eq!(
            rows.column("n")?
                .i64()?
                .get(0),
            Some(n)
        );
    }
    Ok(())
}

#[test]
fn a_relative_path_in_a_group_of_a_plugin_starts_at_the_pipeline_files_directory_too() -> Result {
    let mut registry = registry();
    let echo = alone("echo", "echo", json!({ "path": "data.csv" }));
    let group: Group = serde_json::from_value(json!({ "nodes": [echo] }))?;
    registry.plugin("kit", [(Name::from("load"), group)]);
    let file = document(json!({ "nodes": [node("s", "kit.load", json!([]))] }))?;
    let pipeline = check(
        &file,
        &registry,
        &Kernels::default(),
        Some(Path::new("/data/plant")),
    );
    let plan = pipeline
        .plans(&[FrameId::new(
            "s/echo".into(),
            "frame",
        )])
        .pop()
        .ok_or("no plan")?;
    let rows = plan?.collect()?;
    let handed = rows
        .column("path")?
        .str()?
        .get(0)
        .ok_or("no row")?
        .to_owned();
    assert_eq!(handed, "/data/plant/data.csv");
    Ok(())
}
