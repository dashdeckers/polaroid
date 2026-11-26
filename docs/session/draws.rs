//! What a kept frame promises of a draw above it: one draw to its readers, none shared with others.

use polaroid_core::Pipeline;
use polaroid_session::Session;
use polars::prelude::*;
use serde_json::json;

use crate::{Result, checked, filter, node, previewed};

/// Returns 1, 2 and 3 drawn anew at each plan, split, each part kept, with readers of `train`.
fn split() -> Result<Pipeline> {
    let predicate = serde_json::to_value((col("n") % lit(100)).gt(lit(1)))?;
    checked(
        json!({ "nodes": [
            node("rows", "rows", json!([]), json!({ "columns": { "n": [1, 2, 3] } })),
            node("drawn", "drawn", json!(["rows/frame"]), json!({})),
            node("split", "split", json!(["drawn/frame"]), json!({ "predicate": predicate })),
            filter("train", "split/kept", col("n").gt(lit(0)))?,
            filter("test", "split/dropped", col("n").gt(lit(0)))?,
            filter("small", "train/frame", (col("n") % lit(100)).lt(lit(3)))?,
            filter("large", "train/frame", (col("n") % lit(100)).gt(lit(2)))?,
        ], "keep": ["train/frame", "test/frame"] }),
        std::path::Path::new(""),
    )
}

/// Returns the draws the numbers of `frames` come from, each once.
fn draws(frames: &[Vec<i64>]) -> Vec<i64> {
    let mut draws: Vec<i64> = frames
        .concat()
        .iter()
        .map(|n| n / 100)
        .collect();
    draws.sort_unstable();
    draws.dedup();
    draws
}

#[test]
fn two_kept_frames_below_one_draw_asked_in_two_previews_are_promised_no_common_draw() -> Result {
    let pipeline = split()?;
    let mut session = Session::default();
    previewed(&mut session, &pipeline, &["train/frame"])?;
    let both = previewed(&mut session, &pipeline, &["train/frame", "test/frame"])?;
    assert_eq!(draws(&both).len(), 2);
    Ok(())
}

#[test]
fn the_readers_of_a_kept_frame_see_one_draw_while_it_is_current() -> Result {
    let pipeline = split()?;
    let mut session = Session::default();
    let small = previewed(&mut session, &pipeline, &["small/frame"])?;
    let large = previewed(&mut session, &pipeline, &["large/frame"])?;
    let train = previewed(&mut session, &pipeline, &["train/frame"])?;
    assert_eq!(draws(&[small, large].concat()), draws(&train));
    assert_eq!(draws(&train).len(), 1);
    Ok(())
}
