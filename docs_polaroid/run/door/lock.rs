//! One run at a time: the lock is taken before anything is made and held until the run ends.

use std::fs::File;
use std::io::Write;

use polaroid_run::{Mode, Output};
use serde_json::json;

use crate::{Result, node, place, planted, text, writer, writing, wrote};

#[test]
fn a_second_run_is_refused_while_another_holds_the_lock() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = writing(vec![writer(
        "save", "save_csv", "rows.csv",
    )])?;
    assert_eq!(wrote(&pipeline, &["save"], &output, Mode::Swap), None);
    let lock = File::open(
        output
            .directory()
            .join(".polaroid_run/lock"),
    )?;
    lock.try_lock()?;
    let refused = wrote(&pipeline, &["save"], &output, Mode::Swap).map(|fault| fault.why);
    let why = format!(
        "another run is writing into `{}`",
        output
            .directory()
            .display()
    );
    assert_eq!(refused, Some(why));
    drop(lock);
    assert_eq!(wrote(&pipeline, &["save"], &output, Mode::Direct), None);
    Ok(())
}

#[test]
fn the_lock_is_held_for_the_whole_run() -> Result {
    let (scratch, pipeline_file) = planted()?;
    let out = scratch
        .0
        .join("out");
    let args = json!({ "path": "again.csv", "output": out, "pipeline": pipeline_file });
    let pipeline = writing(vec![
        writer("save", "save_csv", "rows.csv"),
        node("again", "reruns", json!(["rows/frame"]), args),
    ])?;
    let output = Output::open(&out, &pipeline_file)?;
    let fault = wrote(&pipeline, &["save", "again"], &output, Mode::Swap);
    let why = format!(
        "another run is writing into `{}`",
        output
            .directory()
            .display()
    );
    assert_eq!(
        fault.map(|fault| (fault.node, fault.why)),
        Some((Some("again".into()), why))
    );
    Ok(())
}

#[test]
fn the_log_is_made_anew_and_a_second_log_is_refused_while_one_is_open() -> Result {
    let (_scratch, output) = place()?;
    let path = output
        .directory()
        .join(".polaroid_run/log");
    let mut log = output.log()?;
    log.write_all(b"the first run\n")?;
    let refused = output
        .log()
        .err()
        .map(|fault| fault.why);
    let why = format!(
        "another run is writing into `{}`",
        output
            .directory()
            .display()
    );
    assert_eq!(refused, Some(why));
    assert_eq!(text(&path), Some("the first run\n".to_owned()));
    drop(log);
    let _log = output.log()?;
    assert_eq!(text(&path), Some(String::new()));
    Ok(())
}

#[test]
fn a_run_goes_on_while_its_log_is_held() -> Result {
    let (_scratch, output) = place()?;
    let _log = output.log()?;
    let pipeline = writing(vec![writer(
        "save", "save_csv", "rows.csv",
    )])?;
    assert_eq!(wrote(&pipeline, &["save"], &output, Mode::Swap), None);
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_lock_that_cannot_be_written_still_takes_a_run() -> Result {
    use std::fs::{self, Permissions};
    use std::os::unix::fs::PermissionsExt;
    let (_scratch, output) = place()?;
    let pipeline = writing(vec![writer(
        "save", "save_csv", "rows.csv",
    )])?;
    assert_eq!(wrote(&pipeline, &["save"], &output, Mode::Swap), None);
    let lock = output
        .directory()
        .join(".polaroid_run/lock");
    fs::set_permissions(&lock, Permissions::from_mode(0o444))?;
    assert_eq!(wrote(&pipeline, &["save"], &output, Mode::Swap), None);
    Ok(())
}
