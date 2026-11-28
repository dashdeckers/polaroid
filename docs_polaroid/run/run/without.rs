//! A frame asked with named columns left out: Polars never computes them, the rest are checked.

use std::collections::HashMap;

use polaroid_core::{FrameId, Pipeline, Stage};
use polaroid_run::collect_with;
use polars::prelude::{DataFrame, PlSmallStr};
use serde_json::{Value, json};

use crate::{Result, checked, frame, node};

/// Returns the rows `m` and `n`, 1 to 3, and `step`, a `block` of them with `args`.
fn two(
    block: &str,
    args: Value,
) -> Result<Pipeline> {
    checked(json!([
        node(
            "rows",
            "rows",
            json!([]),
            json!({ "columns": { "m": [1, 2, 3], "n": [1, 2, 3] } })
        ),
        node("step", block, json!(["rows/frame"]), args),
    ]))
}

/// Collects `frames` from `kept` with `names` left out of `frames[0]`, and the kept levels.
fn without(
    pipeline: &Pipeline,
    frames: &[FrameId],
    names: &[&str],
    kept: &HashMap<FrameId, DataFrame>,
) -> std::result::Result<(Vec<DataFrame>, Vec<DataFrame>), polaroid_core::Fault> {
    let names: Vec<PlSmallStr> = names
        .iter()
        .map(|&name| name.into())
        .collect();
    let without = frames
        .first()
        .map(|first| (first.clone(), names))
        .into_iter()
        .collect();
    let mut levels = Vec::new();
    let (rows, _) = collect_with(pipeline, frames, &without, kept, |_, rows, _, _| {
        levels.extend_from_slice(rows);
    })?;
    Ok((rows, levels))
}

/// Returns the names of the columns of each of `rows`.
fn names(rows: &[DataFrame]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|rows| {
            rows.get_column_names()
                .iter()
                .map(ToString::to_string)
                .collect()
        })
        .collect()
}

#[test]
fn a_frame_asked_without_a_column_is_collected_without_it_and_never_computes_it() -> Result {
    let pipeline = two(
        "tally",
        json!({ "name": "without, broken", "panics": true }),
    )?;
    let step = [frame("step/frame")?];
    let (rows, _) = without(&pipeline, &step, &["n"], &HashMap::new())?;
    assert_eq!(names(&rows), [["m"]]);
    assert!(without(&pipeline, &step, &[], &HashMap::new()).is_err());
    Ok(())
}

#[test]
fn a_column_left_out_that_the_frame_lacks_is_ignored() -> Result {
    let pipeline = two("tally", json!({ "name": "without, lacks" }))?;
    let (rows, _) = without(
        &pipeline,
        &[frame("step/frame")?],
        &["plot", "n", "n"],
        &HashMap::new(),
    )?;
    assert_eq!(names(&rows), [["m"]]);
    let (rows, _) = without(
        &pipeline,
        &[frame("step/frame")?],
        &["plot"],
        &HashMap::new(),
    )?;
    assert_eq!(names(&rows), [["m", "n"]]);
    Ok(())
}

#[test]
fn the_columns_of_a_frame_asked_without_some_are_checked_against_the_rest() -> Result {
    let pipeline = two("lies", json!({}))?;
    let step = [frame("step/frame")?];
    let fault = without(&pipeline, &step, &["m"], &HashMap::new())
        .err()
        .ok_or("the lie was not seen")?;
    assert_eq!(fault.stage, Stage::Columns);
    assert!(
        fault
            .why
            .contains("the run gave the columns n: str, and the check found n: i64"),
        "{}",
        fault.why
    );
    let (rows, _) = without(&pipeline, &step, &["n"], &HashMap::new())?;
    assert_eq!(names(&rows), [["m"]]);
    Ok(())
}

#[test]
fn kept_frames_are_collected_whole_whatever_is_left_out_below() -> Result {
    let pipeline = crate::checked_file(json!({ "nodes": [
        node("rows", "rows", json!([]), json!({ "columns": { "m": [1, 2, 3], "n": [1, 2, 3] } })),
        node("kept", "tally", json!(["rows/frame"]), json!({ "name": "without, kept" })),
        node("below", "tally", json!(["kept/frame"]), json!({ "name": "without, below" })),
    ], "keep": ["kept/frame"] }))?;
    let (rows, levels) = without(&pipeline, &[frame("below/frame")?], &["n"], &HashMap::new())?;
    assert_eq!(
        (names(&rows), names(&levels)),
        (
            vec![vec!["m".to_owned()]],
            vec![vec![
                "m".to_owned(),
                "n".to_owned()
            ]]
        )
    );
    let (rows, levels) = without(&pipeline, &[frame("kept/frame")?], &["n"], &HashMap::new())?;
    assert_eq!(
        (names(&rows), names(&levels)),
        (
            vec![vec!["m".to_owned()]],
            vec![vec![
                "m".to_owned(),
                "n".to_owned()
            ]]
        )
    );
    Ok(())
}

#[test]
fn a_frame_asked_without_a_column_fails_with_another_frame_of_the_same_collect_that_needs_it()
-> Result {
    let pipeline = checked(json!([
        node(
            "rows",
            "rows",
            json!([]),
            json!({ "columns": { "m": [1, 2, 3], "n": [1, 2, 3] } })
        ),
        node(
            "step",
            "tally",
            json!(["rows/frame"]),
            json!({ "name": "beside", "panics": true })
        ),
        node(
            "below",
            "tally",
            json!(["step/frame"]),
            json!({ "name": "beside, below" })
        ),
    ]))?;
    let step = frame("step/frame")?;
    assert!(
        without(
            &pipeline,
            &[
                step.clone(),
                frame("below/frame")?
            ],
            &["n"],
            &HashMap::new()
        )
        .is_err()
    );
    let (rows, _) = without(&pipeline, &[step], &["n"], &HashMap::new())?;
    assert_eq!(names(&rows), [["m"]]);
    Ok(())
}
