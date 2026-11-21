//! `run`: every writer of a sound file run into its output directory, and the line that says so.

mod failed;
mod log;

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::{Ran, Result, Scratch, files, node};

/// Writes `plant/rows.csv` with `rows`, and `plant/plant.json` that reads it and writes it twice.
fn planted(
    scratch: &Scratch,
    rows: &str,
    more: &[Value],
) -> Result<PathBuf> {
    collecting(scratch, rows, more, &[])
}

/// Writes the files of `planted`, with the frames `collect` kept.
fn collecting(
    scratch: &Scratch,
    rows: &str,
    more: &[Value],
    collect: &[&str],
) -> Result<PathBuf> {
    scratch.write("plant/rows.csv", rows)?;
    let types = json!({ "path": "rows.csv", "schema_overrides": { "n": "Int64" } });
    let mut nodes = vec![
        node("rows", "scan_csv", json!([]), types),
        node(
            "save",
            "write_csv",
            json!(["rows/frame"]),
            json!({ "path": "rows.csv" }),
        ),
        node(
            "pq",
            "write_parquet",
            json!(["rows/frame"]),
            json!({ "path": "sub/rows.parquet" }),
        ),
    ];
    nodes.extend_from_slice(more);
    scratch.pipeline(
        "plant/plant.json",
        json!({ "nodes": nodes, "collect": collect }),
    )
}

/// Returns the real path of the output directory of `plant/plant.json`.
fn out(scratch: &Scratch) -> Result<PathBuf> {
    Ok(scratch
        .0
        .canonicalize()?
        .join("plant/out"))
}

/// Returns `text` with the seconds that end a line, as in `in 0.01 s`, written `in … s`.
fn untimed(text: &str) -> String {
    text.lines()
        .map(|line| match (line.ends_with(" s"), line.rfind(" in ")) {
            (true, Some(at)) => format!("{} in … s\n", &line[..at]),
            _ => format!("{line}\n"),
        })
        .collect()
}

/// Returns the names in `directory`, in order.
fn names(directory: &Path) -> Result<Vec<String>> {
    let mut names = fs::read_dir(directory)?
        .map(|entry| {
            Ok(entry?
                .file_name()
                .to_string_lossy()
                .into_owned())
        })
        .collect::<Result<Vec<String>>>()?;
    names.sort();
    Ok(names)
}

/// Returns what a run of `plant/plant.json` started in the scratch directory printed, untimed.
fn ran(
    scratch: &Scratch,
    flags: &[&str],
) -> Result<Ran> {
    let mut arguments = vec!["run", "plant/plant.json"];
    arguments.extend_from_slice(flags);
    let ran = scratch.polaroid("", &arguments)?;
    Ok(Ran {
        err: untimed(&ran.err),
        ..ran
    })
}

/// Returns the line of a run that wrote both targets into `out`.
fn wrote(out: &Path) -> String {
    format!(
        "wrote `rows.csv`, `sub/rows.parquet` into `{}` in … s\n",
        out.display()
    )
}

#[test]
fn run_writes_every_target_into_the_output_directory_and_prints_nothing_on_the_standard_output()
-> Result {
    let scratch = Scratch::new()?;
    planted(&scratch, "n\n1\n2\n", &[])?;
    let out = out(&scratch)?;
    let done = Ran {
        status: Some(0),
        out: String::new(),
        err: wrote(&out),
    };
    assert_eq!(ran(&scratch, &[])?, done);
    assert_eq!(fs::read_to_string(out.join("rows.csv"))?, "n\n1\n2\n");
    let parquet = fs::read(out.join("sub/rows.parquet"))?;
    assert!(parquet.starts_with(b"PAR1") && parquet.ends_with(b"PAR1"));
    assert_eq!(
        names(&out)?,
        [
            ".polaroid_run",
            "rows.csv",
            "sub"
        ]
    );
    Ok(())
}

#[test]
fn a_second_run_replaces_its_own_targets_and_touches_nothing_else() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch, "n\n1\n2\n", &[])?;
    ran(&scratch, &[])?;
    let out = out(&scratch)?;
    fs::write(out.join("mine.txt"), "a person's file")?;
    scratch.write("plant/rows.csv", "n\n3\n")?;
    assert_eq!(ran(&scratch, &[])?.status, Some(0));
    assert_eq!(fs::read_to_string(out.join("rows.csv"))?, "n\n3\n");
    assert_eq!(fs::read_to_string(out.join("mine.txt"))?, "a person's file");
    assert_eq!(names(&out.join(".polaroid_run"))?, ["lock", "log"]);
    Ok(())
}

#[test]
fn an_incomplete_writer_is_said_and_the_run_goes_on() -> Result {
    let scratch = Scratch::new()?;
    let draft = node(
        "draft",
        "write_csv",
        json!([]),
        json!({ "path": "draft.csv" }),
    );
    let loose = node("loose", "filter", json!([]), json!({ "predicates": [] }));
    planted(&scratch, "n\n1\n", &[draft, loose])?;
    let incomplete = "`draft` is incomplete and writes nothing: input 'frame' is not wired\n";
    let done = Ran {
        status: Some(0),
        out: String::new(),
        err: format!("{incomplete}{}", wrote(&out(&scratch)?)),
    };
    assert_eq!(ran(&scratch, &[])?, done);
    Ok(())
}

#[test]
fn run_refuses_a_file_with_a_fault_and_writes_nothing() -> Result {
    let scratch = Scratch::new()?;
    let odd = node(
        "odd",
        "drop",
        json!(["rows/frame"]),
        json!({ "columns": 3 }),
    );
    planted(&scratch, "n\n1\n", &[odd])?;
    let before = files(&scratch.0)?;
    let refused = Ran {
        status: Some(1),
        out: String::new(),
        err: "odd, at /columns: invalid type: integer `3`, expected a sequence\n".to_owned(),
    };
    assert_eq!(ran(&scratch, &[])?, refused);
    assert_eq!(files(&scratch.0)?, before);
    Ok(())
}

#[test]
fn a_file_without_a_writer_has_nothing_to_run_and_ends_with_3() -> Result {
    let scratch = Scratch::new()?;
    scratch.pipeline("plant/plant.json", json!({ "nodes": [] }))?;
    let nothing = Ran {
        status: Some(3),
        out: String::new(),
        err: "the file has no enabled node that writes: there is nothing to run\n".to_owned(),
    };
    assert_eq!(ran(&scratch, &[])?, nothing);
    assert!(
        !scratch
            .0
            .join("plant/out")
            .exists()
    );
    Ok(())
}

#[test]
fn check_writes_nothing_into_an_output_directory_that_a_run_made() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch, "n\n1\n", &[])?;
    ran(&scratch, &[])?;
    let before = files(&scratch.0)?;
    let checked = scratch.polaroid("", &["check", "plant/plant.json"])?;
    assert_eq!((checked.status, checked.err.as_str()), (Some(0), ""));
    assert_eq!(files(&scratch.0)?, before);
    Ok(())
}
