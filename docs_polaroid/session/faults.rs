//! A fault of a preview stays with the frames it belongs to.

use std::collections::HashMap;

use polaroid_core::Pipeline;
use polaroid_session::Session;
use serde_json::{Value, json};

use crate::preview::place;
use crate::run_tests::blocks::seen;
use crate::{Result, checked, frame, node, numbers, passed, scan, tally};

/// Returns a tally `id` called `name` of `input` that panics as the rows pass.
fn broken(
    id: &str,
    input: &str,
    name: &str,
) -> Value {
    node(
        id,
        "tally",
        json!([input]),
        json!({ "name": name, "panics": true }),
    )
}

/// Returns the answers of a preview of `frames` as numbers, or the text of each fault.
fn answered(
    session: &mut Session,
    pipeline: &Pipeline,
    frames: &[&str],
) -> Result<Vec<std::result::Result<Vec<i64>, String>>> {
    let frames = frames
        .iter()
        .map(|name| frame(name))
        .collect::<Result<Vec<_>>>()?;
    let (answers, _) = session.preview(pipeline, &frames, &HashMap::new());
    answers
        .into_iter()
        .map(|answer| {
            Ok(match answer {
                Ok(rows) => Ok(numbers(&rows)?),
                Err(fault) => Err(fault.to_string()),
            })
        })
        .collect()
}

#[test]
fn a_fault_of_one_frame_asked_stays_with_it_and_the_others_get_their_rows() -> Result {
    let scratch = place()?;
    let pipeline = checked(
        json!({ "nodes": [
            scan("source", "n.csv"),
            broken("bad", "source/frame", "stays, bad"),
            tally("good", "source/frame", "stays, good"),
        ] }),
        &scratch.0,
    )?;
    let mut session = Session::default();
    let answers = answered(&mut session, &pipeline, &["bad/frame", "good/frame"])?;
    assert!(
        answers[0]
            .as_ref()
            .is_err_and(|fault| fault.contains("tally broke"))
    );
    assert_eq!(answers[1], Ok(vec![1, 2, 3]));
    Ok(())
}

#[test]
fn a_fault_of_a_kept_frame_lands_on_every_frame_below_it_and_nothing_of_it_is_kept() -> Result {
    let scratch = place()?;
    let pipeline = checked(
        json!({ "nodes": [
            scan("source", "n.csv"),
            broken("heavy", "source/frame", "below, heavy"),
            tally("under", "heavy/frame", "below, under"),
            tally("beside", "source/frame", "below, beside"),
        ], "keep": ["heavy/frame"] }),
        &scratch.0,
    )?;
    let mut session = Session::default();
    let answers = answered(
        &mut session,
        &pipeline,
        &[
            "under/frame",
            "heavy/frame",
            "beside/frame",
        ],
    )?;
    assert!(answers[0].is_err() && answers[1].is_err());
    assert_eq!(answers[2], Ok(vec![1, 2, 3]));
    assert_eq!(session.size(), 0);
    Ok(())
}

#[test]
fn a_kept_frame_collected_before_a_fault_stays_current_and_serves_the_frames_collected_alone()
-> Result {
    let scratch = place()?;
    let pipeline = checked(
        json!({ "nodes": [
            scan("source", "n.csv"),
            tally("heavy", "source/frame", "before, heavy"),
            broken("bad", "heavy/frame", "before, bad"),
            tally("good", "heavy/frame", "before, good"),
        ], "keep": ["heavy/frame"] }),
        &scratch.0,
    )?;
    let mut session = Session::default();
    let answers = answered(&mut session, &pipeline, &["bad/frame", "good/frame"])?;
    assert!(answers[0].is_err());
    assert_eq!(answers[1], Ok(vec![1, 2, 3]));
    answered(&mut session, &pipeline, &["good/frame"])?;
    assert_eq!(passed("before, heavy"), 3);
    Ok(())
}

#[test]
fn frames_are_collected_alone_only_after_a_fault_of_more_than_one() -> Result {
    let scratch = place()?;
    let pipeline = checked(
        json!({ "nodes": [
            scan("source", "n.csv"),
            tally("first", "source/frame", "once, first"),
            tally("second", "source/frame", "once, second"),
            broken("bad", "first/frame", "once, bad"),
        ] }),
        &scratch.0,
    )?;
    let mut session = Session::default();
    answered(&mut session, &pipeline, &["first/frame", "second/frame"])?;
    assert_eq!((passed("once, first"), passed("once, second")), (3, 3));
    answered(&mut session, &pipeline, &["bad/frame"])?;
    assert_eq!(passed("once, first"), 6);
    Ok(())
}

#[test]
fn a_frame_asked_twice_is_answered_twice_and_collected_alone_once_after_a_fault() -> Result {
    let scratch = place()?;
    let pipeline = checked(
        json!({ "nodes": [
            scan("source", "n.csv"),
            broken("bad", "source/frame", "twice, bad"),
            tally("good", "source/frame", "twice, good"),
        ] }),
        &scratch.0,
    )?;
    let mut session = Session::default();
    let planned = seen("twice, good plans").len();
    let asked = [
        "bad/frame",
        "good/frame",
        "good/frame",
    ];
    let answers = answered(&mut session, &pipeline, &asked)?;
    assert_eq!(answers[1], Ok(vec![1, 2, 3]));
    assert_eq!(answers[2], answers[1]);
    assert_eq!(seen("twice, good plans").len(), planned + 2);
    Ok(())
}
