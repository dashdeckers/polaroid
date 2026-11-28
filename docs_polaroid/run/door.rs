//! Writing targets: each new, through no link or file, and replaced whole.

mod directory;
#[cfg(unix)]
mod leftovers;
#[cfg(unix)]
mod links;
mod lock;
#[cfg(unix)]
mod modes;

use std::fs;

use polaroid_run::Mode;

use super::{Result, kept, place, put, text, writer, writing, wrote};

#[test]
fn a_file_where_a_directory_must_be_is_refused_and_missing_directories_are_made() -> Result {
    let (_scratch, output) = place()?;
    let at = |name: &str| {
        output
            .directory()
            .join(name)
    };
    put(&at("day"), "a file")?;
    let pipeline = writing(vec![
        writer("into", "save_csv", "day/rows.csv"),
        writer("deep", "save_csv", "a/b/rows.csv"),
    ])?;
    for mode in [Mode::Swap, Mode::Direct] {
        let refused =
            wrote(&pipeline, &["into"], &output, mode).map(|fault| (fault.node, fault.why));
        let why =
            "cannot write `day/rows.csv`: `day` is a link or a file, where a directory must be";
        assert_eq!(refused, Some((Some("into".into()), why.to_owned())));
        assert_eq!(wrote(&pipeline, &["deep"], &output, mode), None);
        assert_eq!(text(&at("a/b/rows.csv")), Some("n\n1\n2\n".to_owned()));
    }
    assert_eq!(text(&at("day")), Some("a file".to_owned()));
    Ok(())
}

#[test]
fn a_backslash_in_a_target_makes_a_directory_on_every_platform() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = writing(vec![writer(
        "save",
        "save_csv",
        "pics\\a.csv",
    )])?;
    assert_eq!(wrote(&pipeline, &["save"], &output, Mode::Swap), None);
    let made = output
        .directory()
        .join("pics");
    assert!(made.is_dir());
    assert_eq!(text(&made.join("a.csv")), Some("n\n1\n2\n".to_owned()));
    Ok(())
}

#[test]
fn a_target_inside_polaroids_own_directory_is_refused_by_the_check_and_never_runs() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = writing(vec![writer(
        "save",
        "save_csv",
        ".Polaroid_Run/lock",
    )])?;
    let checked = pipeline
        .faults()
        .next()
        .map(|fault| fault.why.clone());
    let why = "the target `.Polaroid_Run/lock` is inside `.polaroid_run`, polaroid's own directory";
    assert_eq!(checked, Some(why.to_owned()));
    let ran = wrote(&pipeline, &["save"], &output, Mode::Swap).map(|fault| fault.why);
    assert_eq!(ran, Some("writes nothing: it is faulty".to_owned()));
    Ok(())
}

#[test]
fn a_hard_link_at_the_target_keeps_the_old_bytes_under_its_other_name() -> Result {
    let (scratch, output) = place()?;
    let other = scratch
        .0
        .join("other.csv");
    let target = output
        .directory()
        .join("rows.csv");
    let pipeline = writing(vec![writer(
        "save", "save_csv", "rows.csv",
    )])?;
    for mode in [Mode::Swap, Mode::Direct] {
        put(&other, "old")?;
        fs::remove_file(&target).ok();
        fs::hard_link(&other, &target)?;
        assert_eq!(wrote(&pipeline, &["save"], &output, mode), None);
        assert_eq!(text(&target), Some("n\n1\n2\n".to_owned()));
        assert_eq!(text(&other), Some("old".to_owned()));
    }
    Ok(())
}

#[test]
fn a_target_is_replaced_whole_and_nothing_beside_it_is_touched() -> Result {
    let (_scratch, output) = place()?;
    let at = |name: &str| {
        output
            .directory()
            .join(name)
    };
    put(&at("notes.txt"), "mine")?;
    put(&at("each-old/0.txt"), "mine too")?;
    let pipeline = writing(vec![
        writer("save", "save_csv", "rows.csv"),
        writer("each", "write_each", "each"),
    ])?;
    for mode in [Mode::Swap, Mode::Direct] {
        put(&at("rows.csv"), "old rows")?;
        put(&at("each/0.txt"), "old 0")?;
        put(&at("each/9.txt"), "old 9")?;
        assert_eq!(wrote(&pipeline, &["save", "each"], &output, mode), None);
        assert_eq!(text(&at("rows.csv")), Some("n\n1\n2\n".to_owned()));
        assert_eq!(text(&at("each/0.txt")), Some("1".to_owned()));
        assert_eq!(text(&at("each/9.txt")), None);
        assert_eq!(text(&at("notes.txt")), Some("mine".to_owned()));
        assert_eq!(text(&at("each-old/0.txt")), Some("mine too".to_owned()));
        assert_eq!(kept(&output)?, ["lock"]);
    }
    Ok(())
}

#[test]
fn a_target_that_was_a_file_and_is_now_a_directory_or_the_reverse_is_replaced_whole() -> Result {
    let (_scratch, output) = place()?;
    let at = |name: &str| {
        output
            .directory()
            .join(name)
    };
    let pipeline = writing(vec![
        writer("save", "save_csv", "rows"),
        writer("each", "write_each", "each"),
    ])?;
    for mode in [Mode::Swap, Mode::Direct] {
        fs::remove_file(at("rows")).ok();
        fs::remove_dir_all(at("each")).ok();
        put(&at("rows/old.txt"), "an old directory")?;
        put(&at("each"), "an old file")?;
        assert_eq!(wrote(&pipeline, &["save", "each"], &output, mode), None);
        assert_eq!(text(&at("rows")), Some("n\n1\n2\n".to_owned()));
        assert_eq!(text(&at("each/0.txt")), Some("1".to_owned()));
        assert_eq!(kept(&output)?, ["lock"]);
    }
    Ok(())
}
