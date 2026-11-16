//! `check` on disk: sources read from the pipeline file's directory, nothing written, closed pipes.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::{Ran, Result, Scratch, node, ran};

/// Returns each path under `directory` with the bytes of a file, or nothing for a directory.
fn files(directory: &Path) -> Result<BTreeMap<PathBuf, Option<Vec<u8>>>> {
    let mut found = BTreeMap::new();
    let mut todo = vec![directory.to_path_buf()];
    while let Some(next) = todo.pop() {
        for entry in fs::read_dir(next)? {
            let path = entry?.path();
            let bytes = match path.is_dir() {
                true => {
                    todo.push(path.clone());
                    None
                }
                false => Some(fs::read(&path)?),
            };
            found.insert(path, bytes);
        }
    }
    Ok(found)
}

#[test]
fn a_relative_source_is_read_from_the_pipeline_files_directory_wherever_polaroid_starts() -> Result
{
    let scratch = Scratch::new()?;
    scratch.write("plant/rows.csv", "km,day\n1,mon\n")?;
    scratch.write("rows.csv", "other\n1\n")?;
    let scan = node("rows", "scan_csv", json!([]), json!({ "path": "rows.csv" }));
    scratch.pipeline("plant/plant.json", json!({ "nodes": [scan] }))?;
    let columns = json!({ "rows/frame": [["km", "str"], ["day", "str"]] });
    let read = Ran {
        status: Some(0),
        out: format!(
            "{}\n",
            json!({ "faults": [], "incomplete": [], "columns": columns })
        ),
        err: String::new(),
    };
    assert_eq!(scratch.polaroid("", &["check", "plant/plant.json"])?, read);
    assert_eq!(scratch.polaroid("plant", &["check", "plant.json"])?, read);
    Ok(())
}

#[test]
fn check_writes_nothing_and_makes_no_output_directory() -> Result {
    let scratch = Scratch::new()?;
    scratch.write("plant/rows.csv", "n\n1\n")?;
    let scan = node("rows", "scan_csv", json!([]), json!({ "path": "rows.csv" }));
    let save = node(
        "save",
        "write_csv",
        json!(["rows/frame"]),
        json!({ "path": "copy.csv" }),
    );
    scratch.pipeline("plant/plant.json", json!({ "nodes": [scan, save] }))?;
    let before = files(&scratch.0)?;
    let ran = scratch.polaroid("", &["check", "plant/plant.json"])?;
    assert_eq!((ran.status, ran.err.as_str()), (Some(0), ""));
    assert_eq!(files(&scratch.0)?, before);
    Ok(())
}

#[test]
fn printing_into_a_closed_pipe_is_no_panic() -> Result {
    let scratch = Scratch::new()?;
    scratch.pipeline("plant.json", json!({ "nodes": [] }))?;
    let cases: [(&[&str], i32, &str); 3] = [
        (&["--help"], 0, ""),
        (&["check", "plant.json"], 0, ""),
        (
            &["check", "missing.json"],
            1,
            "missing.json: No such file or directory (os error 2)\n",
        ),
    ];
    for (arguments, status, err) in cases {
        let (reader, writer) = std::io::pipe()?;
        drop(reader);
        let output = scratch
            .command("")?
            .args(arguments)
            .stdout(writer)
            .output()?;
        let ended = Ran {
            status: Some(status),
            out: String::new(),
            err: err.to_owned(),
        };
        assert_eq!(ran(output)?, ended);
    }
    Ok(())
}
