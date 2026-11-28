//! `check` on disk: sources read from the pipeline file's directory, nothing written, closed pipes.

use std::fs::File;
use std::os::unix::fs::symlink;

use serde_json::json;

use crate::{Ran, Result, Scratch, files, node, ran};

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
    scratch.write("link/rows.csv", "linked\n1\n")?;
    symlink(
        "../plant/plant.json",
        scratch
            .0
            .join("link/plant.json"),
    )?;
    let linked = scratch.polaroid("", &["check", "link/plant.json"])?;
    let columns =
        json!({ "faults": [], "incomplete": [], "columns": { "rows/frame": [["linked", "str"]] } });
    assert_eq!(linked.out, format!("{columns}\n"));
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

#[test]
fn a_standard_output_that_cannot_be_written_ends_with_3() -> Result {
    let scratch = Scratch::new()?;
    scratch.pipeline("plant.json", json!({ "nodes": [] }))?;
    let failed = Ran {
        status: Some(3),
        out: String::new(),
        err: "the standard output cannot be written: No space left on device (os error 28)\n"
            .to_owned(),
    };
    for arguments in [
        &["check", "plant.json"][..],
        &["--help"],
        &["--version"],
    ] {
        let full = File::options()
            .write(true)
            .open("/dev/full")?;
        let output = scratch
            .command("")?
            .args(arguments)
            .stdout(full)
            .output()?;
        assert_eq!(ran(output)?, failed);
    }
    Ok(())
}
