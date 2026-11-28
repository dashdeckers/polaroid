//! `write_files`: a file for each row, named by an expression, run into an output directory.

mod names;

use std::fs;
use std::path::Path;

use polaroid_core::{Fault, FrameId, Stage};
use polaroid_run::{Mode, Output, run};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::core_tests::blocks::Scratch;
use crate::{Result, checked, faults, node};

/// Returns a scratch directory with a pipeline file in it, and its output directory `out`.
pub(super) fn place() -> Result<(Scratch, Output)> {
    let scratch = Scratch::new();
    let pipeline = scratch
        .0
        .join("plant.json");
    fs::write(&pipeline, "{}")?;
    let output = Output::open(
        &scratch
            .0
            .join("out"),
        &pipeline,
    )?;
    Ok((scratch, output))
}

/// Runs a `table` of `rows` and a node `write` of `write_files` with `args` into `output`.
pub(super) fn ran(
    rows: Value,
    args: Value,
    output: &Output,
) -> Result<std::result::Result<Vec<DataFrame>, Fault>> {
    let pipeline = checked(json!([
        node("rows", "table", json!([]), json!({ "rows": rows })),
        node("write", "write_files", json!(["rows/frame"]), args),
    ]))?;
    let frame = FrameId::new("write".into(), "frame");
    Ok(run(
        &pipeline,
        &[frame],
        &["write".into()],
        output,
        Mode::Swap,
    ))
}

/// Returns each file under `directory` by its path from there, with its text, in order.
pub(super) fn listed(directory: &Path) -> Result<Vec<(String, String)>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        let name = path
            .strip_prefix(directory)?
            .to_string_lossy()
            .into_owned();
        if path.is_dir() {
            for (inner, text) in listed(&path)? {
                files.push((format!("{name}/{inner}"), text));
            }
        } else {
            files.push((
                name,
                String::from_utf8_lossy(&fs::read(&path)?).into_owned(),
            ));
        }
    }
    files.sort();
    Ok(files)
}

/// Returns the args of a `write_files` into `files`, named by `name`, of `content` as `txt`.
pub(super) fn args(
    name: Expr,
    content: Expr,
) -> Result<Value> {
    Ok(json!({
        "directory": "files",
        "name": serde_json::to_value(name)?,
        "content": serde_json::to_value(content)?,
        "extension": serde_json::to_value(lit("txt"))?,
    }))
}

#[test]
fn write_files_writes_a_file_for_each_row_named_by_name_with_the_bytes_of_content() -> Result {
    let (_scratch, output) = place()?;
    let rows = json!({ "n": [1, 2, 3], "text": ["one", "two", null] });
    let name = concat_str([lit("day/"), col("n")], "", false);
    ran(
        rows,
        args(name, col("text").cast(DataType::Binary))?,
        &output,
    )??;
    let files = listed(
        &output
            .directory()
            .join("files"),
    )?;
    let expected = [
        ("day/1.txt", "one"),
        ("day/2.txt", "two"),
    ]
    .map(|(path, text)| (path.to_owned(), text.to_owned()));
    assert_eq!(files, expected);
    Ok(())
}

#[test]
fn write_files_hands_its_frame_on_unchanged() -> Result {
    let (_scratch, output) = place()?;
    let rows = json!({ "n": [1, 2], "text": ["one", "two"] });
    let frames = ran(rows, args(col("n"), col("text"))?, &output)??;
    let expected = df!("n" => [1i64, 2], "text" => ["one", "two"])?;
    assert_eq!(frames, [expected]);
    Ok(())
}

#[test]
fn its_directory_is_a_relative_target_inside_the_output_directory() -> Result {
    let (_scratch, output) = place()?;
    let rows = json!({ "n": [1] });
    let mut deep = args(col("n"), col("n").cast(DataType::String))?;
    deep["directory"] = json!("figures/plots");
    ran(rows.clone(), deep.clone(), &output)??;
    let at = output
        .directory()
        .join("figures/plots/1.txt");
    assert_eq!(fs::read_to_string(at)?, "1");
    for outside in [
        "../plots",
        "/plots",
        ".polaroid_run/plots",
    ] {
        deep["directory"] = json!(outside);
        let found = faults(rows.clone(), "write_files", deep.clone())?;
        assert!(
            matches!(found.as_slice(), [(Stage::Args, _, why)] if why.contains(outside)),
            "{outside}: {found:?}"
        );
    }
    Ok(())
}

#[test]
fn a_second_run_replaces_the_first_ones_files_and_leaves_none_of_them_behind() -> Result {
    let (_scratch, output) = place()?;
    let text = col("n").cast(DataType::String);
    ran(
        json!({ "n": [1, 2] }),
        args(col("n"), text.clone())?,
        &output,
    )??;
    ran(json!({ "n": [3] }), args(col("n"), text)?, &output)??;
    let files = listed(
        &output
            .directory()
            .join("files"),
    )?;
    assert_eq!(files, [("3.txt".to_owned(), "3".to_owned())]);
    Ok(())
}

#[test]
fn an_empty_frame_writes_an_empty_directory() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = checked(json!([
        node("rows", "table", json!([]), json!({ "rows": { "n": [1] } })),
        node(
            "none",
            "filter",
            json!(["rows/frame"]),
            json!({ "predicates": [serde_json::to_value(col("n").gt(5))?] })
        ),
        node(
            "write",
            "write_files",
            json!(["none/frame"]),
            args(col("n"), col("n").cast(DataType::String))?
        ),
    ]))?;
    run(&pipeline, &[], &["write".into()], &output, Mode::Swap)?;
    let files = output
        .directory()
        .join("files");
    assert!(files.is_dir());
    assert_eq!(listed(&files)?, []);
    Ok(())
}

#[test]
fn a_check_reads_no_row_writes_nothing_and_refuses_a_content_of_another_type() -> Result {
    let scratch = Scratch::new();
    let missing = scratch
        .0
        .join("missing.csv");
    let pipeline = checked(json!([
        node("rows", "scan", json!([]), json!({ "path": missing })),
        node(
            "write",
            "write_files",
            json!(["rows/frame"]),
            args(col("n"), col("n").cast(DataType::String))?
        ),
    ]))?;
    assert_eq!(
        pipeline
            .faults()
            .next(),
        None
    );
    assert_eq!(fs::read_dir(&scratch.0)?.count(), 0);
    let found = faults(
        json!({ "n": [1] }),
        "write_files",
        args(col("n"), col("n"))?,
    )?;
    let why = "a file has bytes or text, and the content is i64".to_owned();
    assert_eq!(found, [(Stage::Plan, Some("/content".into()), why)]);
    Ok(())
}
