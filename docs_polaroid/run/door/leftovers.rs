//! Leftovers of an earlier run in `.polaroid_run`: `new` is removed, and a full `old` refuses runs.

use std::fs;
use std::os::unix::fs::symlink;

use polaroid_run::Mode;

use crate::{Result, kept, place, put, text, writer, writing, wrote};

#[test]
fn a_leftover_new_that_is_a_link_a_file_or_a_full_directory_is_removed_and_not_followed() -> Result
{
    let (scratch, output) = place()?;
    let elsewhere = scratch
        .0
        .join("elsewhere");
    put(&elsewhere.join("theirs.csv"), "theirs")?;
    let new = output
        .directory()
        .join(".polaroid_run/new");
    let pipeline = writing(vec![writer(
        "save", "save_csv", "rows.csv",
    )])?;
    for leftover in ["link", "file", "directory"] {
        match leftover {
            "link" => symlink(&elsewhere, &new)?,
            "file" => put(&new, "a file")?,
            _ => put(&new.join("rows.csv"), "left over")?,
        }
        assert_eq!(wrote(&pipeline, &["save"], &output, Mode::Swap), None);
        assert_eq!(kept(&output)?, ["lock"]);
        assert_eq!(
            text(
                &output
                    .directory()
                    .join("rows.csv")
            ),
            Some("n\n1\n2\n".to_owned())
        );
    }
    assert_eq!(fs::read_dir(&elsewhere)?.count(), 1);
    assert_eq!(
        text(&elsewhere.join("theirs.csv")),
        Some("theirs".to_owned())
    );
    Ok(())
}

#[test]
fn an_old_that_is_a_link_or_a_file_is_refused() -> Result {
    let (scratch, output) = place()?;
    let elsewhere = scratch
        .0
        .join("elsewhere");
    fs::create_dir(&elsewhere)?;
    let old = output
        .directory()
        .join(".polaroid_run/old");
    let pipeline = writing(vec![writer(
        "save", "save_csv", "rows.csv",
    )])?;
    let why =
        "`.polaroid_run/old` cannot be used: it is a link or a file, where a directory must be";
    symlink(&elsewhere, &old)?;
    for mode in [Mode::Swap, Mode::Direct] {
        let refused = wrote(&pipeline, &["save"], &output, mode).map(|fault| fault.why);
        assert_eq!(refused, Some(why.to_owned()));
    }
    fs::remove_file(&old)?;
    put(&old, "a file")?;
    let refused = wrote(&pipeline, &["save"], &output, Mode::Swap).map(|fault| fault.why);
    assert_eq!(refused, Some(why.to_owned()));
    assert_eq!(text(&old), Some("a file".to_owned()));
    assert!(
        !output
            .directory()
            .join("rows.csv")
            .exists()
    );
    Ok(())
}

#[test]
fn old_targets_left_in_old_refuse_every_run_until_a_person_empties_it() -> Result {
    let (_scratch, output) = place()?;
    let old = output
        .directory()
        .join(".polaroid_run/old");
    put(&old.join("other.csv"), "the only copy")?;
    let pipeline = writing(vec![writer(
        "save", "save_csv", "rows.csv",
    )])?;
    let why = format!(
        "old targets of an earlier run are in `{}`: \
         a person must check them and empty that directory",
        old.display()
    );
    for mode in [Mode::Swap, Mode::Direct] {
        let refused = wrote(&pipeline, &["save"], &output, mode).map(|fault| fault.why);
        assert_eq!(refused, Some(why.clone()));
    }
    assert_eq!(
        text(&old.join("other.csv")),
        Some("the only copy".to_owned())
    );
    assert!(
        !output
            .directory()
            .join("rows.csv")
            .exists()
    );
    fs::remove_file(old.join("other.csv"))?;
    assert_eq!(wrote(&pipeline, &["save"], &output, Mode::Swap), None);
    assert_eq!(kept(&output)?, ["lock"]);
    Ok(())
}
