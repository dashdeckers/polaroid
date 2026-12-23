//! Checkpoints and branches deleted: what goes with them, and what stays.

use std::fs::File;

use zip::ZipArchive;

use crate::{Result, Scratch, drawn, set};

#[test]
fn a_branch_that_is_deleted_takes_along_what_nothing_else_leads_to() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [one, two, _, four] = set(&mut window, ["one", "two", "three", "four"])?;
    window.add_label("sent", two)?;
    window.go(one)?;
    set(&mut window, ["other"])?;
    window.delete_branch("main", four)?;
    assert_eq!(
        drawn(&mut window)?,
        [
            "other on one branch-1",
            "two on one #sent",
            "one"
        ]
    );
    Ok(())
}

#[test]
fn neither_the_one_branch_where_the_window_stands_nor_what_it_stands_on_goes() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [_, two, three] = set(&mut window, ["one", "two", "three"])?;
    assert!(
        window
            .delete_branch("main", three)
            .is_err()
    );
    // one of two goes, and the other one is moved next
    window.begin_branch("trial", three)?;
    window.delete_branch("trial", three)?;
    let list = window.checkpoints()?;
    assert_eq!(window.branch(&list), Some(&"main".to_owned()));
    window.go(two)?;
    window.delete_branch("main", three)?;
    assert_eq!(drawn(&mut window)?, ["two on one branch-1", "one"]);
    Ok(())
}

#[test]
fn what_stood_on_a_deleted_checkpoint_stands_on_its_parent() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [one, two, three] = set(&mut window, ["one", "two", "three"])?;
    window.go(two)?;
    set(&mut window, ["other"])?;
    window.delete(two)?;
    assert_eq!(
        drawn(&mut window)?,
        [
            "other on one branch-1",
            "three on one main",
            "one"
        ]
    );
    // the branch that ended at one that goes ends at its parent, as a window that stood on it
    window.go(three)?;
    window.delete(three)?;
    assert_eq!(window.here(), Some(one));
    assert_eq!(
        drawn(&mut window)?,
        [
            "other on one branch-1",
            "one main"
        ]
    );
    window.delete(one)?;
    assert_eq!(window.here(), None);
    assert_eq!(drawn(&mut window)?, ["other branch-1"]);
    Ok(())
}

#[test]
fn a_label_goes_with_its_checkpoint_and_what_only_it_led_to_begins_a_branch() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [one, two] = set(&mut window, ["one", "two"])?;
    window.add_label("sent", two)?;
    window.go(one)?;
    window.delete_branch("main", two)?;
    window.delete(two)?;
    assert_eq!(drawn(&mut window)?, ["one branch-1"]);
    Ok(())
}

#[test]
fn the_next_window_stands_on_the_nearest_checkpoint_that_is_left() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [one, two, three] = set(&mut window, ["one", "two", "three"])?;
    window.go(one)?;
    window.delete(three)?;
    assert_eq!(
        scratch
            .window()?
            .here(),
        Some(two)
    );
    window.delete_branch("main", two)?;
    assert_eq!(
        scratch
            .window()?
            .here(),
        Some(one)
    );
    Ok(())
}

#[test]
fn a_deleted_checkpoint_is_gone_from_the_archive_and_its_number_is_not_given_again() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [_, two] = set(&mut window, ["one", "two"])?;
    window.delete(two)?;
    assert!(
        window
            .document(two)
            .is_err()
    );
    set(&mut window, ["three"])?;
    let archive = ZipArchive::new(File::open(scratch.inside("history.zip"))?)?;
    let mut names: Vec<_> = archive
        .file_names()
        .collect::<std::result::Result<_, _>>()?;
    names.sort();
    assert_eq!(
        names,
        [
            "1.json",
            "3.json",
            "history-1.json"
        ]
    );
    Ok(())
}
