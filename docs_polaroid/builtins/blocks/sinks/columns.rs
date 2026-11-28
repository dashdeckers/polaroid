//! The columns of a plan, compared with the check's before anything runs, and Polars' own lists.

use std::fs;
use std::path::Path;

use polaroid_core::{Fault, FrameId, Pipeline, Stage};
use polaroid_run::{Mode, Output, run};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::blocks::files::place;
use crate::pipelines::checked_in;
use crate::{Result, checked, node};

/// Returns the node, stage and reason of `fault`.
fn said(fault: Option<Fault>) -> Option<(Option<String>, Stage, String)> {
    fault.map(|fault| {
        (
            fault
                .node
                .map(|node| node.to_string()),
            fault.stage,
            fault.why,
        )
    })
}

/// Returns each file under `directory` with its bytes, in order.
fn files(directory: &Path) -> Result<Vec<(String, Vec<u8>)>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        match path.is_dir() {
            true => found.extend(files(&path)?),
            false => found.push((
                path.display()
                    .to_string(),
                fs::read(&path)?,
            )),
        }
    }
    found.sort();
    Ok(found)
}

/// Checks `nodes` beside `source.csv` with `n` 1 and 2, then adds a column `m` to that file.
fn changed(
    directory: &Path,
    nodes: Value,
) -> Result<Pipeline> {
    let source = directory.join("source.csv");
    fs::write(&source, "n\n1\n2\n")?;
    let pipeline = checked_in(nodes, directory)?;
    fs::write(&source, "n,m\n1,x\n")?;
    Ok(pipeline)
}

/// Runs `pipeline` into `output` in `mode` with `frames` asked, and returns what the fault says.
fn refused(
    pipeline: &Pipeline,
    frames: &[&str],
    output: &Output,
    mode: Mode,
) -> Result<Option<(Option<String>, Stage, String)>> {
    let frames = frames
        .iter()
        .map(|&frame| FrameId::try_from(frame.to_owned()))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(said(
        run(pipeline, &frames, &["write".into()], output, mode).err(),
    ))
}

#[test]
fn a_sink_of_a_changed_source_is_refused_before_anything_is_written_also_when_no_row_passes()
-> Result {
    for mode in [Mode::Swap, Mode::Direct] {
        let (scratch, output) = place()?;
        let none = serde_json::to_value(col("n").eq(lit("none")))?;
        let pipeline = changed(
            &scratch.0,
            json!([
                node(
                    "source",
                    "scan_csv",
                    json!([]),
                    json!({ "path": "source.csv" })
                ),
                node(
                    "none",
                    "filter",
                    json!(["source/frame"]),
                    json!({ "predicates": [none] })
                ),
                node(
                    "write",
                    "write_csv",
                    json!(["none/frame"]),
                    json!({ "path": "none.csv" })
                ),
            ]),
        )?;
        fs::write(
            output
                .directory()
                .join("none.csv"),
            "old",
        )?;
        let before = files(output.directory())?;
        let why = "the run gave the columns n: str, m: str, and the check found n: str".to_owned();
        assert_eq!(
            refused(&pipeline, &[], &output, mode)?,
            Some((Some("write".to_owned()), Stage::Columns, why))
        );
        assert_eq!(files(output.directory())?, before);
    }
    Ok(())
}

#[test]
fn a_collected_frame_of_a_changed_source_is_refused_before_anything_is_written() -> Result {
    let (scratch, output) = place()?;
    let pipeline = changed(
        &scratch.0,
        json!([
            node(
                "source",
                "scan_csv",
                json!([]),
                json!({ "path": "source.csv" })
            ),
            node(
                "rows",
                "table",
                json!([]),
                json!({ "rows": { "n": [1, 2] } })
            ),
            node(
                "write",
                "write_csv",
                json!(["rows/frame"]),
                json!({ "path": "rows.csv" })
            ),
        ]),
    )?;
    fs::write(
        output
            .directory()
            .join("rows.csv"),
        "old",
    )?;
    let before = files(output.directory())?;
    let why = "the run gave the columns n: str, m: str, and the check found n: str".to_owned();
    assert_eq!(
        refused(&pipeline, &["source/frame"], &output, Mode::Direct)?,
        Some((Some("source".to_owned()), Stage::Columns, why))
    );
    assert_eq!(files(output.directory())?, before);
    Ok(())
}

#[test]
fn polars_refuses_at_the_parquet_sink_a_list_divided_into_another_type_than_planned() -> Result {
    let (_scratch, output) = place()?;
    let halved = serde_json::to_value(col("n") / lit(2))?;
    let pipeline = checked(json!([
        node(
            "rows",
            "table",
            json!([]),
            json!({ "rows": { "n": [[1, 2], [3]] } })
        ),
        node(
            "half",
            "with_columns",
            json!(["rows/frame"]),
            json!({ "exprs": [halved] })
        ),
        node(
            "write",
            "write_parquet",
            json!(["half/frame"]),
            json!({ "path": "half.parquet" })
        ),
    ]))?;
    let said = refused(&pipeline, &[], &output, Mode::Swap)?;
    let (node, stage, why) = said.ok_or("the run is refused")?;
    assert_eq!((node, stage), (None, Stage::Run));
    assert!(
        why.starts_with("to_arrow() conversion failed: cannot convert (Float64)"),
        "{why}"
    );
    Ok(())
}
