//! `hand-over`: a directory with files handed over to polaroid, and what `run` says before.

use std::fs;

use serde_json::json;

use crate::{Result, Scratch, node};

/// Writes `plant/plant.json`, which writes `n.csv` from a table into `out`, or the directory named.
fn planted(
    scratch: &Scratch,
    directory: &str,
) -> Result<()> {
    let table = node("rows", "table", json!([]), json!({ "rows": { "n": [1] } }));
    let save = node(
        "save",
        "write_csv",
        json!(["rows/frame"]),
        json!({ "path": "n.csv" }),
    );
    let nodes = json!([table, save]);
    scratch.pipeline(
        "plant/plant.json",
        json!({ "directory": directory, "nodes": nodes }),
    )?;
    Ok(())
}

/// Returns what `command` on `plant/plant.json`, started in the scratch directory, printed.
fn said(
    scratch: &Scratch,
    command: &str,
) -> Result<(Option<i32>, String)> {
    let ran = scratch.polaroid("", &[command, "plant/plant.json"])?;
    assert_eq!(ran.out, "");
    Ok((ran.status, ran.err))
}

#[test]
fn run_refuses_a_directory_with_files_until_hand_over_takes_it() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch, "out")?;
    scratch.write("plant/out/mine.txt", "a person's file")?;
    let out = scratch
        .0
        .canonicalize()?
        .join("plant/out");
    let not_ours = format!(
        "`{}` has files and no `.polaroid_run`, so it is not polaroid's: a person must hand it \
         over first\n",
        out.display()
    );
    assert_eq!(said(&scratch, "run")?, (Some(3), not_ours));
    let ours = format!(
        "`{}` is polaroid's now: a run replaces its own targets there and touches nothing else\n",
        out.display()
    );
    assert_eq!(said(&scratch, "hand-over")?, (Some(0), ours.clone()));
    assert_eq!(said(&scratch, "hand-over")?, (Some(0), ours));
    assert!(
        !out.join(".polaroid_run/log")
            .exists()
    );
    assert_eq!(said(&scratch, "run")?.0, Some(0));
    assert_eq!(fs::read_to_string(out.join("n.csv"))?, "n\n1\n");
    assert_eq!(fs::read_to_string(out.join("mine.txt"))?, "a person's file");
    Ok(())
}

#[test]
fn a_refused_file_ends_hand_over_with_1_and_a_directory_it_cannot_take_with_3() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch, "..")?;
    let up = "`directory`: `..` has a `..`, and must be a relative path in the pipeline's \
              directory\n";
    assert_eq!(said(&scratch, "hand-over")?, (Some(1), up.to_owned()));
    planted(&scratch, "out")?;
    scratch.write("plant/out", "a file")?;
    let file = format!(
        "`{}` is a file or a link to nothing, and cannot be the output directory\n",
        scratch
            .0
            .canonicalize()?
            .join("plant/out")
            .display()
    );
    assert_eq!(said(&scratch, "hand-over")?, (Some(3), file));
    Ok(())
}

#[test]
fn hand_over_needs_only_the_output_directory_so_faults_of_nodes_do_not_stop_it() -> Result {
    let scratch = Scratch::new()?;
    let odd = node("odd", "drop", json!([]), json!({ "columns": 3 }));
    let file = json!({ "directory": "h1", "nodes": [odd] });
    scratch.pipeline("plant/plant.json", file)?;
    scratch.write("plant/h1/mine.txt", "a person's file")?;
    let (status, _) = said(&scratch, "hand-over")?;
    assert_eq!(status, Some(0));
    assert!(
        scratch
            .0
            .join("plant/h1/.polaroid_run")
            .is_dir()
    );
    Ok(())
}
