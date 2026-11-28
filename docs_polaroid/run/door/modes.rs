//! The modes: swap moves all new targets in at the end or puts all back; direct writes in place.

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use polaroid_core::Pipeline;
use polaroid_run::{Mode, Output};
use serde_json::{Value, json};

use crate::{Result, files, kept, node, place, put, text, writer, writing, wrote};

/// Returns a pipeline that sinks `rows.csv` and then has a block's `write` refuse a name.
fn failing() -> Result<Pipeline> {
    let args = json!({ "directory": "plots", "names": ["/x.txt"] });
    let refuses: Value = node("plots", "makes", json!(["rows/frame"]), args);
    writing(vec![
        writer("save", "save_csv", "rows.csv"),
        refuses,
    ])
}

#[test]
fn in_swap_mode_a_run_that_fails_before_its_end_leaves_every_old_target() -> Result {
    let (_scratch, output) = place()?;
    put(
        &output
            .directory()
            .join("rows.csv"),
        "old rows",
    )?;
    put(
        &output
            .directory()
            .join("plots/0.txt"),
        "old 0",
    )?;
    let before = files(output.directory())?;
    let fault = wrote(&failing()?, &["save", "plots"], &output, Mode::Swap);
    assert_eq!(fault.and_then(|fault| fault.node), Some("plots".into()));
    assert_eq!(files(output.directory())?, before);
    assert_eq!(kept(&output)?, ["lock"]);
    Ok(())
}

#[test]
fn in_direct_mode_a_run_that_fails_leaves_what_it_wrote_and_nothing_in_old() -> Result {
    let (_scratch, output) = place()?;
    let at = |name: &str| {
        output
            .directory()
            .join(name)
    };
    put(&at("rows.csv"), "old rows")?;
    put(&at("day.csv"), "old day")?;
    let fault = wrote(&failing()?, &["save", "plots"], &output, Mode::Direct);
    assert_eq!(fault.and_then(|fault| fault.node), Some("plots".into()));
    assert_eq!(text(&at("rows.csv")), Some("n\n1\n2\n".to_owned()));
    assert!(at("plots").is_dir());
    assert_eq!(text(&at("day.csv")), Some("old day".to_owned()));
    assert_eq!(kept(&output)?, ["lock"]);
    Ok(())
}

/// Takes the write right of the directory `name`, so only root may move a file in or out of it.
fn locked(
    output: &Output,
    name: &str,
) -> Result<bool> {
    let directory = output
        .directory()
        .join(name);
    fs::create_dir_all(&directory)?;
    fs::set_permissions(&directory, Permissions::from_mode(0o555))?;
    if fs::write(directory.join("probe"), "").is_ok() {
        eprintln!("run as root, which a directory without its write right does not stop: skipped");
        return Ok(false);
    }
    Ok(true)
}

/// Gives the write right of the directory `name` back.
fn unlocked(
    output: &Output,
    name: &str,
) -> Result {
    let directory = output
        .directory()
        .join(name);
    Ok(fs::set_permissions(
        directory,
        Permissions::from_mode(0o755),
    )?)
}

#[test]
fn a_swap_that_cannot_move_an_old_target_aside_leaves_everything_as_it_was() -> Result {
    let (_scratch, output) = place()?;
    put(
        &output
            .directory()
            .join("day/a.csv"),
        "old a",
    )?;
    put(
        &output
            .directory()
            .join("locked/b.csv"),
        "old b",
    )?;
    let before = files(output.directory())?;
    if !locked(&output, "locked")? {
        return Ok(());
    }
    let pipeline = writing(vec![
        writer("a", "save_csv", "day/a.csv"),
        writer("b", "save_csv", "locked/b.csv"),
    ])?;
    let fault = wrote(&pipeline, &["a", "b"], &output, Mode::Swap);
    unlocked(&output, "locked")?;
    let fault = fault.ok_or("the swap did not fail")?;
    assert_eq!(fault.node, Some("b".into()));
    assert!(
        fault
            .why
            .starts_with("cannot write `locked/b.csv`: ")
    );
    assert_eq!(files(output.directory())?, before);
    assert_eq!(kept(&output)?, ["lock"]);
    Ok(())
}

#[test]
fn a_final_swap_that_fails_puts_back_every_move_it_made_and_removes_an_empty_old() -> Result {
    let (_scratch, output) = place()?;
    put(
        &output
            .directory()
            .join("day/a.csv"),
        "old a",
    )?;
    if !locked(&output, "locked")? {
        return Ok(());
    }
    let before = files(output.directory())?;
    let pipeline = writing(vec![
        writer("a", "save_csv", "day/a.csv"),
        writer("new", "save_csv", "new/c.csv"),
        writer("b", "save_csv", "locked/b.csv"),
    ])?;
    let fault = wrote(&pipeline, &["a", "new", "b"], &output, Mode::Swap);
    unlocked(&output, "locked")?;
    let fault = fault.ok_or("the final swap did not fail")?;
    assert_eq!(fault.node, Some("b".into()));
    assert!(
        fault
            .why
            .starts_with("cannot write `locked/b.csv`: ")
    );
    assert!(
        !fault
            .why
            .contains("could not be put back")
    );
    assert_eq!(files(output.directory())?, before);
    assert_eq!(kept(&output)?, ["lock"]);
    Ok(())
}
