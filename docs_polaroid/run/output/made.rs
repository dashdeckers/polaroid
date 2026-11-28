//! Making the output directory: listed or refused, made only where its parent exists, never a root.

use std::fs;
use std::path::Path;

use polaroid_run::Output;

use super::refused;
use crate::{Result, planted, put};

#[test]
fn a_missing_or_empty_directory_is_taken_and_one_whose_parent_is_missing_is_refused() -> Result {
    let (scratch, pipeline) = planted()?;
    let empty = scratch
        .0
        .join("empty");
    fs::create_dir(&empty)?;
    for directory in [
        scratch
            .0
            .join("out"),
        empty,
    ] {
        Output::open(&directory, &pipeline)?;
        assert!(
            directory
                .join(".polaroid_run")
                .is_dir()
        );
    }
    let orphan = scratch
        .0
        .canonicalize()?
        .join("missing/out");
    let why = "cannot be made, as the directory above it does not exist";
    assert_eq!(
        refused(&orphan, &pipeline),
        Some(format!("`{}` {why}", orphan.display()))
    );
    assert!(
        !scratch
            .0
            .join("missing")
            .exists()
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_directory_that_cannot_be_listed_is_refused_and_not_taken_as_empty() -> Result {
    use std::os::unix::fs::PermissionsExt;
    let (scratch, pipeline) = planted()?;
    let hidden = scratch
        .0
        .join("hidden");
    put(&hidden.join("theirs.csv"), "theirs")?;
    fs::set_permissions(&hidden, fs::Permissions::from_mode(0o300))?;
    let listed = fs::read_dir(&hidden).is_ok();
    let opened = Output::open(&hidden, &pipeline)
        .err()
        .map(|fault| fault.why);
    let marked = hidden
        .join(".polaroid_run")
        .exists();
    fs::set_permissions(&hidden, fs::Permissions::from_mode(0o755))?;
    if listed {
        eprintln!("run as root, which a directory without its read right does not stop: skipped");
        return Ok(());
    }
    let shown = hidden.canonicalize()?;
    let why = format!(
        "`{}` cannot be used: Permission denied (os error 13)",
        shown.display()
    );
    assert_eq!(opened, Some(why));
    assert!(!marked);
    Ok(())
}

#[cfg(unix)]
#[test]
fn the_root_of_a_mounted_file_system_is_refused() -> Result {
    let (_scratch, pipeline) = planted()?;
    // `/proc` is a file system of its own on every Linux, seen without root rights
    let proc = Path::new("/proc");
    if proc.is_dir() {
        let why = "`/proc` is the root of a file system, and cannot be the output directory";
        assert_eq!(refused(proc, &pipeline), Some(why.to_owned()));
    }
    Ok(())
}

#[test]
fn an_output_directory_inside_another_is_refused() -> Result {
    let (scratch, pipeline) = planted()?;
    let outer = Output::open(
        &scratch
            .0
            .join("out"),
        &pipeline,
    )?;
    fs::create_dir(
        outer
            .directory()
            .join("day"),
    )?;
    let inner = outer
        .directory()
        .join("day/inner");
    let why = format!(
        "`{}` is inside the output directory `{}`, and cannot be the output directory",
        inner.display(),
        outer
            .directory()
            .display()
    );
    assert_eq!(refused(&inner, &pipeline), Some(why.clone()));
    let handed = Output::hand_over(&inner, &pipeline)
        .err()
        .map(|fault| fault.why);
    assert_eq!(handed, Some(why));
    assert!(!inner.exists());
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_link_to_nothing_given_as_the_output_directory_is_refused_and_nothing_is_made() -> Result {
    let (scratch, pipeline) = planted()?;
    let missing = scratch
        .0
        .join("missing");
    let out = scratch
        .0
        .join("out");
    std::os::unix::fs::symlink(&missing, &out)?;
    let why = format!(
        "`{}` is a file or a link to nothing, and cannot be the output directory",
        scratch
            .0
            .canonicalize()?
            .join("out")
            .display()
    );
    assert_eq!(refused(&out, &pipeline), Some(why.clone()));
    let handed = Output::hand_over(&out, &pipeline)
        .err()
        .map(|fault| fault.why);
    assert_eq!(handed, Some(why));
    assert!(fs::symlink_metadata(&missing).is_err());
    Ok(())
}
