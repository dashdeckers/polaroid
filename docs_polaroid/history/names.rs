//! Branches and labels: begun, renamed, and taken off.

use crate::{Result, Scratch, drawn, set};

#[test]
fn the_next_checkpoint_moves_the_branch_that_was_begun_where_the_window_stands() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [one] = set(&mut window, ["one"])?;
    window.begin_branch("trial", one)?;
    let list = window.checkpoints()?;
    assert_eq!(window.branch(&list), Some(&"trial".to_owned()));
    set(&mut window, ["two"])?;
    assert_eq!(drawn(&mut window)?, ["two on one trial", "one main"]);

    // begun elsewhere, it waits there for whoever goes there
    window.begin_branch("later", one)?;
    set(&mut window, ["three"])?;
    assert_eq!(
        drawn(&mut window)?,
        [
            "three on two trial",
            "two on one",
            "one main later"
        ]
    );
    Ok(())
}

#[test]
fn the_next_window_goes_on_with_the_branch_that_was_begun_where_it_stands() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [one] = set(&mut window, ["one"])?;
    window.begin_branch("trial", one)?;
    set(&mut scratch.window()?, ["two"])?;
    assert_eq!(drawn(&mut window)?, ["two on one trial", "one main"]);
    Ok(())
}

#[test]
fn a_window_goes_on_with_its_branch_whichever_another_one_begins() -> Result {
    let scratch = Scratch::new()?;
    let (mut window, mut other) = (scratch.window()?, scratch.window()?);
    let [one] = set(&mut window, ["one"])?;
    other.go(one)?;
    window.begin_branch("trial", one)?;
    // so does the next window, where this one rested last
    other.rest()?;
    let list = other.checkpoints()?;
    assert_eq!(
        scratch
            .window()?
            .branch(&list),
        Some(&"main".to_owned())
    );
    let [two] = set(&mut other, ["two"])?;
    assert_eq!(drawn(&mut window)?, ["two on one main", "one trial"]);
    // it does so where it set the checkpoint too, whichever it begins elsewhere
    window.begin_branch("later", two)?;
    other.begin_branch("last", one)?;
    set(&mut other, ["three"])?;
    assert_eq!(
        drawn(&mut window)?,
        [
            "three on two main",
            "two on one later",
            "one trial last"
        ]
    );
    Ok(())
}

#[test]
fn whoever_comes_to_a_checkpoint_goes_on_with_the_newest_branch_that_ends_there() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [one, _] = set(&mut window, ["one", "two"])?;
    window.begin_branch("trial", one)?;
    window.begin_branch("later", one)?;
    window.go(one)?;
    set(&mut window, ["three"])?;
    assert_eq!(
        drawn(&mut window)?,
        [
            "three on one later",
            "two on one main",
            "one trial"
        ]
    );
    Ok(())
}

#[test]
fn a_branch_is_renamed_and_stays_the_one_that_the_window_moves() -> Result {
    let scratch = Scratch::new()?;
    let (mut window, mut other) = (scratch.window()?, scratch.window()?);
    let [one] = set(&mut window, ["one"])?;
    window.begin_branch(" trial", one)?;
    window.rename_branch("trial", "less wobble ")?;
    // this window does not mean another one that is begun or renamed here
    other.begin_branch("later", one)?;
    window.rename_branch("main", "first")?;
    set(&mut window, ["two"])?;
    assert_eq!(
        drawn(&mut window)?,
        [
            "two on one less wobble",
            "one later first"
        ]
    );
    Ok(())
}

#[test]
fn a_name_that_is_empty_or_taken_is_refused_and_changes_nothing() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [one, _] = set(&mut window, ["one", "two"])?;
    window.add_label("sent", one)?;
    window.begin_branch("trial", one)?;
    let before = window.checkpoints()?;
    for name in ["", " ", "main", " main "] {
        assert!(
            window
                .begin_branch(name, one)
                .is_err()
        );
        assert!(
            window
                .rename_branch("trial", name)
                .is_err()
        );
    }
    assert!(
        window
            .add_label("sent", one)
            .is_err()
    );
    assert_eq!(window.checkpoints()?, before);
    // a branch and a label are two things, so one of each may be called the same
    window.add_label("main", one)?;
    Ok(())
}

#[test]
fn a_label_stays_on_its_checkpoint_and_what_only_it_led_to_begins_a_branch_without_it() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [one, two] = set(&mut window, ["one", "two"])?;
    window.add_label("sent", two)?;
    window.go(one)?;
    set(&mut window, ["other"])?;
    window.delete_branch("main", two)?;
    assert_eq!(
        drawn(&mut window)?,
        [
            "other on one branch-1",
            "two on one #sent",
            "one"
        ]
    );
    window.remove_label("sent")?;
    assert_eq!(
        drawn(&mut window)?,
        [
            "other on one branch-1",
            "two on one branch-2",
            "one"
        ]
    );
    Ok(())
}
