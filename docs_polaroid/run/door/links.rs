//! Links on the way to a target, at it, and in `.polaroid_run`: a run never writes through one.

use std::fs;
use std::os::unix::fs::symlink;

use polaroid_run::{Mode, Output};

use crate::{Result, files, place, planted, put, text, writer, writing, wrote};

#[test]
fn a_link_on_the_way_to_a_target_is_refused_and_nothing_is_written_through_it() -> Result {
    let (scratch, output) = place()?;
    let elsewhere = scratch
        .0
        .join("elsewhere");
    fs::create_dir(&elsewhere)?;
    symlink(
        &elsewhere,
        output
            .directory()
            .join("day"),
    )?;
    let pipeline = writing(vec![
        writer("save", "save_csv", "day/rows.csv"),
        writer("each", "write_each", "day/plots"),
    ])?;
    let why = "`day` is a link or a file, where a directory must be";
    for mode in [Mode::Swap, Mode::Direct] {
        for (id, target) in [
            ("save", "day/rows.csv"),
            ("each", "day/plots"),
        ] {
            let refused = wrote(&pipeline, &[id], &output, mode).map(|fault| fault.why);
            assert_eq!(refused, Some(format!("cannot write `{target}`: {why}")));
        }
    }
    assert_eq!(fs::read_dir(&elsewhere)?.count(), 0);
    Ok(())
}

#[test]
fn in_direct_mode_a_refusal_known_beforehand_removes_nothing() -> Result {
    let (scratch, output) = place()?;
    let elsewhere = scratch
        .0
        .join("elsewhere");
    fs::create_dir(&elsewhere)?;
    symlink(
        &elsewhere,
        output
            .directory()
            .join("day"),
    )?;
    put(
        &output
            .directory()
            .join("a.csv"),
        "old",
    )?;
    let before = files(output.directory())?;
    let pipeline = writing(vec![
        writer("a", "save_csv", "a.csv"),
        writer("day", "save_csv", "day/x.csv"),
    ])?;
    let refused = wrote(&pipeline, &["a", "day"], &output, Mode::Direct);
    assert_eq!(refused.and_then(|fault| fault.node), Some("day".into()));
    assert_eq!(files(output.directory())?, before);
    Ok(())
}

#[test]
fn a_link_at_the_target_is_replaced_as_a_link_and_what_it_points_to_is_untouched() -> Result {
    let (scratch, output) = place()?;
    let pointed = scratch
        .0
        .join("pointed.csv");
    let target = output
        .directory()
        .join("rows.csv");
    let pipeline = writing(vec![writer(
        "save", "save_csv", "rows.csv",
    )])?;
    for mode in [Mode::Swap, Mode::Direct] {
        put(&pointed, "theirs")?;
        fs::remove_file(&target).ok();
        symlink(&pointed, &target)?;
        assert_eq!(wrote(&pipeline, &["save"], &output, mode), None);
        assert!(!fs::symlink_metadata(&target)?.is_symlink());
        assert_eq!(text(&target), Some("n\n1\n2\n".to_owned()));
        assert_eq!(text(&pointed), Some("theirs".to_owned()));
    }
    Ok(())
}

#[test]
fn a_link_at_polaroid_run_or_at_lock_is_refused_and_nothing_is_made_through_it() -> Result {
    let (scratch, pipeline_file) = planted()?;
    let out = scratch
        .0
        .join("out");
    let output = Output::open(&out, &pipeline_file)?;
    let elsewhere = scratch
        .0
        .join("elsewhere");
    fs::create_dir(&elsewhere)?;
    let pipeline = writing(vec![writer(
        "save", "save_csv", "rows.csv",
    )])?;
    fs::remove_dir(out.join(".polaroid_run"))?;
    symlink(&elsewhere, out.join(".polaroid_run"))?;
    let refused = Output::open(&out, &pipeline_file)
        .err()
        .map(|fault| fault.why);
    let mark = out.join(".polaroid_run");
    let why = format!(
        "`{}` is a link or a file, where a directory must be",
        mark.display()
    );
    assert_eq!(refused, Some(why));
    let ran = wrote(&pipeline, &["save"], &output, Mode::Swap).map(|fault| fault.why);
    let why = "`.polaroid_run` is a link or a file, where a directory must be";
    assert_eq!(ran, Some(format!("cannot lock `{}`: {why}", out.display())));
    fs::remove_file(out.join(".polaroid_run"))?;
    fs::create_dir(out.join(".polaroid_run"))?;
    put(&elsewhere.join("lock"), "theirs")?;
    symlink(elsewhere.join("lock"), out.join(".polaroid_run/lock"))?;
    let ran = wrote(&pipeline, &["save"], &output, Mode::Swap).map(|fault| fault.why);
    let why = "`.polaroid_run/lock` is a link or a directory, where a file must be";
    assert_eq!(ran, Some(format!("cannot lock `{}`: {why}", out.display())));
    assert_eq!(fs::read_dir(&elsewhere)?.count(), 1);
    assert!(
        !out.join("rows.csv")
            .exists()
    );
    Ok(())
}

#[test]
fn a_link_or_a_directory_at_the_log_is_refused_and_nothing_is_written_through_it() -> Result {
    let (scratch, output) = place()?;
    let log = output
        .directory()
        .join(".polaroid_run/log");
    let theirs = scratch
        .0
        .join("theirs.txt");
    put(&theirs, "theirs")?;
    let why = "`.polaroid_run/log` is a link or a directory, where a file must be";
    let why = format!(
        "cannot lock `{}`: {why}",
        output
            .directory()
            .display()
    );
    symlink(&theirs, &log)?;
    assert_eq!(
        output
            .log()
            .err()
            .map(|fault| fault.why),
        Some(why.clone())
    );
    assert_eq!(text(&theirs), Some("theirs".to_owned()));
    fs::remove_file(&log)?;
    fs::create_dir(&log)?;
    assert_eq!(
        output
            .log()
            .err()
            .map(|fault| fault.why),
        Some(why)
    );
    Ok(())
}
