//! More than one window on a pipeline file, each with a place of its own.

use std::collections::BTreeSet;
use std::thread;

use crate::{Result, Scratch, TIME, drawn, pipeline, set};

#[test]
fn each_window_has_a_place_of_its_own_and_changes_the_one_history() -> Result {
    let scratch = Scratch::new()?;
    let mut one = scratch.window()?;
    let [first, _] = set(&mut one, ["first", "second"])?;
    let mut other = scratch.window()?;
    other.go(first)?;
    set(&mut other, ["other"])?;
    set(&mut one, ["third"])?;
    assert_eq!(
        drawn(&mut other)?,
        [
            "third on second main",
            "other on first branch-1",
            "second on first",
            "first"
        ]
    );
    Ok(())
}

#[test]
fn a_window_that_was_left_behind_begins_a_branch() -> Result {
    let scratch = Scratch::new()?;
    let mut one = scratch.window()?;
    set(&mut one, ["first"])?;
    let mut other = scratch.window()?;
    set(&mut one, ["second"])?;
    set(&mut other, ["other"])?;
    assert_eq!(
        drawn(&mut one)?,
        [
            "other on first branch-1",
            "second on first main",
            "first"
        ]
    );
    Ok(())
}

#[test]
fn a_branch_that_another_window_moved_on_is_not_deleted() -> Result {
    let scratch = Scratch::new()?;
    let mut one = scratch.window()?;
    let [first, second] = set(&mut one, ["first", "second"])?;
    let mut other = scratch.window()?;
    one.go(first)?;
    set(&mut other, ["third"])?;
    assert!(
        one.delete_branch("main", second)
            .is_err()
    );
    assert_eq!(
        drawn(&mut one)?,
        [
            "third on second main",
            "second on first",
            "first"
        ]
    );
    Ok(())
}

#[test]
fn a_window_whose_checkpoint_another_deleted_stands_on_the_nearest_one_that_is_left() -> Result {
    let scratch = Scratch::new()?;
    let mut one = scratch.window()?;
    let [first, second, third] = set(&mut one, ["first", "second", "third"])?;
    let mut other = scratch.window()?;
    one.delete(third)?;
    one.delete(second)?;
    set(&mut other, ["other"])?;
    assert_eq!(drawn(&mut one)?, ["other on first main", "first"]);
    // with none left it begins anew
    one.delete(first)?;
    let [last] = <[_; 1]>::try_from(one.checkpoints()?).map_err(|_| "one is left")?;
    one.delete(last.id)?;
    assert_eq!(
        (
            other
                .checkpoints()?
                .len(),
            other.here()
        ),
        (0, None)
    );
    Ok(())
}

#[test]
fn the_checkpoints_that_many_windows_set_at_once_are_all_kept() -> Result {
    let scratch = Scratch::new()?;
    let windows: Vec<_> = (0..4_u64)
        .map(|nth| {
            let mut window = scratch.window()?;
            let documents = (0..10)
                .map(|rows| pipeline(100 * nth + rows))
                .collect::<Result<Vec<_>>>()?;
            Ok(thread::spawn(move || {
                for document in documents {
                    let _ = window.set(&document, "at once", TIME);
                }
            }))
        })
        .collect::<Result<_>>()?;
    for window in windows {
        window
            .join()
            .map_err(|_| "a window panicked")?;
    }
    let mut history = scratch.window()?;
    let kept: Vec<_> = history
        .checkpoints()?
        .iter()
        .map(|checkpoint| history.document(checkpoint.id))
        .collect::<std::result::Result<_, _>>()?;
    let kept: BTreeSet<String> = kept
        .iter()
        .map(|document| {
            document.nodes[0]
                .args
                .to_string()
        })
        .collect();
    assert_eq!(kept.len(), 40);
    Ok(())
}
