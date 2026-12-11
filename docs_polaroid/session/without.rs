//! A preview with named columns left out of its answers, and of what it keeps.

use std::collections::HashMap;

use polaroid_core::Pipeline;
use polaroid_session::Session;
use polars::prelude::{DataFrame, PlSmallStr};
use serde_json::json;

use crate::{Result, checked, frame, node, passed};

/// Returns the rows `m` and `n`, a tally `kept` kept as `name`, and `step` below it, which panics.
fn two(name: &str) -> Result<Pipeline> {
    let columns = json!({ "columns": { "m": [1, 2, 3], "n": [1, 2, 3] } });
    let step = json!({ "name": "left out", "panics": true });
    checked(
        json!({ "nodes": [
            node("rows", "rows", json!([]), columns),
            node("kept", "tally", json!(["rows/frame"]), json!({ "name": name })),
            node("step", "tally", json!(["kept/frame"]), step),
            node("below", "tally", json!(["step/frame"]), json!({ "name": "left out, below" })),
        ], "keep": ["kept/frame"] }),
        std::path::Path::new(""),
    )
}

/// Returns the names of the columns of each answer of a preview of `frames`, with `n` left out of
/// each frame of `without`.
fn previewed(
    session: &mut Session,
    pipeline: &Pipeline,
    frames: &[&str],
    without: &[&str],
) -> Result<Vec<std::result::Result<Vec<String>, String>>> {
    let n: Vec<PlSmallStr> = vec!["n".into()];
    let left = without
        .iter()
        .map(|name| Ok((frame(name)?, n.clone())))
        .collect::<Result<HashMap<_, _>>>()?;
    let frames = frames
        .iter()
        .map(|name| frame(name))
        .collect::<Result<Vec<_>>>()?;
    let (answers, _) = session.preview(pipeline, &frames, &left);
    Ok(answers
        .into_iter()
        .map(|answer| {
            answer
                .map(|rows: DataFrame| {
                    rows.get_column_names()
                        .iter()
                        .map(ToString::to_string)
                        .collect()
                })
                .map_err(|fault| fault.to_string())
        })
        .collect())
}

#[test]
fn a_preview_leaves_a_column_out_and_keeps_no_kept_frame_that_is_asked_less_it() -> Result {
    let pipeline = two("left out, whole")?;
    let mut session = Session::default();
    let both = ["step/frame", "kept/frame"];
    let answers = previewed(&mut session, &pipeline, &both, &both)?;
    assert_eq!(
        answers,
        [
            Ok(vec!["m".to_owned()]),
            Ok(vec!["m".to_owned()])
        ]
    );
    let answers = previewed(&mut session, &pipeline, &["kept/frame"], &["kept/frame"])?;
    assert_eq!(answers, [Ok(vec!["m".to_owned()])]);
    assert!(
        session
            .kept()
            .is_empty()
    );
    let answers = previewed(&mut session, &pipeline, &["kept/frame"], &[])?;
    assert_eq!(
        answers,
        [Ok(vec![
            "m".to_owned(),
            "n".to_owned()
        ])]
    );
    assert_eq!(passed("left out, whole"), 3);
    // kept whole now, it answers less the column and nothing is computed
    let answers = previewed(&mut session, &pipeline, &["kept/frame"], &["kept/frame"])?;
    assert_eq!(answers, [Ok(vec!["m".to_owned()])]);
    assert_eq!(passed("left out, whole"), 3);
    Ok(())
}

#[test]
fn a_frame_left_out_of_its_column_gets_its_rows_where_a_frame_beside_it_that_needs_it_fails()
-> Result {
    let pipeline = two("left out, beside")?;
    let mut session = Session::default();
    let answers = previewed(
        &mut session,
        &pipeline,
        &["step/frame", "below/frame"],
        &["step/frame"],
    )?;
    assert_eq!(answers[0], Ok(vec!["m".to_owned()]));
    assert!(
        answers[1]
            .as_ref()
            .is_err_and(|fault| fault.contains("tally broke"))
    );
    Ok(())
}
