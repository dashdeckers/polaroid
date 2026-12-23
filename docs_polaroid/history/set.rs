//! Checkpoints set and gone to, and the branches that they move.

use serde_json::json;

use crate::{Result, Scratch, TIME, drawn, pipeline, set};

#[test]
fn a_file_without_a_history_opens_an_empty_one_and_nothing_is_written() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    assert_eq!(window.here(), None);
    assert_eq!(window.branch(&[]), None);
    assert_eq!(window.checkpoints()?, []);
    window.rest()?;
    assert!(
        !scratch
            .inside("")
            .exists()
    );
    Ok(())
}

#[test]
fn a_checkpoint_gives_back_the_pipeline_as_it_was() -> Result {
    let scratch = Scratch::new()?;
    // what a JSON that is read and written carelessly loses: the order, a last digit, a sign
    let args = json!({ "z": 0.1 + 0.2, "a": 1e300, "ü": -0.0, "n": u64::MAX, "s": "\u{0}\n\"" });
    let mut document = pipeline(1)?;
    document.nodes[0].args = args;
    let mut window = scratch.window()?;
    window.set(&document, "as it is", TIME)?;

    let id = window
        .here()
        .ok_or("the window stands on it")?;
    let given = scratch
        .window()?
        .document(id)?;
    assert_eq!(given, document);
    assert_eq!(
        serde_json::to_string(&given)?,
        serde_json::to_string(&document)?
    );
    Ok(())
}

#[test]
fn the_first_checkpoint_begins_main_and_each_one_set_at_its_end_moves_it() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    set(&mut window, ["one"])?;
    assert_eq!(drawn(&mut window)?, ["one main"]);
    let [_, three] = set(&mut window, ["two", "three"])?;
    assert_eq!(
        drawn(&mut window)?,
        [
            "three on two main",
            "two on one",
            "one"
        ]
    );
    assert_eq!(window.here(), Some(three));
    let last = &window.checkpoints()?[0];
    assert_eq!((last.id, last.time.as_str()), (three, TIME));
    Ok(())
}

#[test]
fn going_to_a_checkpoint_gives_its_pipeline_and_writes_nothing() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [one, _] = set(&mut window, ["one", "two"])?;
    let written = std::fs::read(scratch.inside("history.zip"))?;

    assert_eq!(window.go(one)?, window.document(one)?);
    assert_eq!(window.here(), Some(one));
    let list = window.checkpoints()?;
    assert_eq!(window.branch(&list), None);
    assert_eq!(std::fs::read(scratch.inside("history.zip"))?, written);
    Ok(())
}

#[test]
fn a_checkpoint_set_where_no_branch_ends_begins_one_with_a_free_number() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [one, two, _] = set(&mut window, ["one", "two", "three"])?;
    window.begin_branch("branch-1", two)?;
    // no other line is called `main` once the first one is not
    window.rename_branch("main", "first")?;
    window.go(one)?;
    set(&mut window, ["other", "further"])?;
    assert_eq!(
        drawn(&mut window)?,
        [
            "further on other branch-2",
            "other on one",
            "three on two first",
            "two on one branch-1",
            "one"
        ]
    );
    Ok(())
}

#[test]
fn the_next_window_stands_where_a_window_rested_last() -> Result {
    let scratch = Scratch::new()?;
    let mut window = scratch.window()?;
    let [one, two] = set(&mut window, ["one", "two"])?;
    // the pipeline file is as it was, so what is based on it stands where it stood
    window.go(one)?;
    window.set(&pipeline(3)?, "kept", TIME)?;
    assert_eq!(
        scratch
            .window()?
            .here(),
        Some(two)
    );
    window.rest()?;
    assert_eq!(
        scratch
            .window()?
            .here(),
        window.here()
    );
    Ok(())
}
