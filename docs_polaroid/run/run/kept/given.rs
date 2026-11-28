//! Kept rows given by a caller: read in place of their plans, with nothing above them computed.

use std::collections::HashMap;

use polaroid_core::{FrameId, NodeId, Pipeline};
use polaroid_run::{Mode, collect_with, run_with};
use polars::prelude::*;
use serde_json::json;

use super::{csv, on, sorted, tally};
use crate::blocks::seen;
use crate::{Result, checked_file, frame, numbers, place, rows};

/// Returns rows, a heavy step noted as `name` and kept, and a filter of it written to `few.csv`.
fn heavy(name: &str) -> Result<Pipeline> {
    let few = serde_json::to_value(col("n").lt(3))?;
    checked_file(json!({ "nodes": [
        rows("rows", &[1, 2, 3]),
        tally("heavy", "rows/frame", name),
        on("few", "filter", "heavy/frame", json!({ "predicates": [few] })),
        csv("write", "few/frame", "few.csv"),
    ], "keep": ["heavy/frame"] }))
}

/// Returns the rows the tally `name` saw pass and the calls of its `plan`.
fn noted(name: &str) -> (Vec<usize>, Vec<usize>) {
    (seen(name), seen(&format!("{name} plans")))
}

/// Returns the numbers of each frame of `rows`.
fn each(rows: &[DataFrame]) -> Result<Vec<Vec<i64>>> {
    rows.iter()
        .map(numbers)
        .collect()
}

#[test]
fn a_collect_given_kept_rows_computes_and_plans_nothing_above_them() -> Result {
    let pipeline = heavy("given, collected")?;
    let few = [frame("few/frame")?];
    let mut kept = HashMap::new();
    let (first, _) = collect_with(
        &pipeline,
        &few,
        &HashMap::new(),
        &HashMap::new(),
        |frames, rows, _, _| {
            kept.extend(
                frames
                    .iter()
                    .cloned()
                    .zip(rows.iter().cloned()),
            );
        },
    )?;
    let before = noted("given, collected");
    let (again, _) = collect_with(&pipeline, &few, &HashMap::new(), &kept, |_, _, _, _| ())?;
    assert_eq!(noted("given, collected"), before);
    assert_eq!(each(&again)?, each(&first)?);
    assert_eq!(each(&again)?, [[1, 2]]);
    Ok(())
}

#[test]
fn a_run_given_kept_rows_writes_what_it_writes_without_them_and_computes_nothing_above() -> Result {
    let pipeline = heavy("given, run")?;
    let writers = [NodeId::from("write")];
    let (_first_scratch, first) = place()?;
    let mut kept = HashMap::new();
    run_with(
        &pipeline,
        &[],
        &writers,
        &first,
        Mode::Swap,
        &HashMap::new(),
        |frames, rows, _, _| {
            kept.extend(
                frames
                    .iter()
                    .cloned()
                    .zip(rows.iter().cloned()),
            );
        },
    )?;
    let before = noted("given, run");
    let (_again_scratch, again) = place()?;
    run_with(
        &pipeline,
        &[],
        &writers,
        &again,
        Mode::Swap,
        &kept,
        |_, _, _, _| (),
    )?;
    assert_eq!(noted("given, run"), before);
    assert_eq!(sorted(&again, "few.csv"), sorted(&first, "few.csv"));
    assert_eq!(sorted(&again, "few.csv"), ["1", "2", "n"]);
    Ok(())
}

#[test]
fn each_is_called_only_for_the_levels_collected() -> Result {
    let pipeline = checked_file(json!({ "nodes": [
        rows("rows", &[1, 2, 3]),
        tally("a", "rows/frame", "given chain a"),
        tally("b", "a/frame", "given chain b"),
        tally("c", "b/frame", "given chain c"),
        tally("d", "c/frame", "given chain d"),
    ], "keep": ["a/frame", "b/frame", "c/frame"] }))?;
    let kept = HashMap::from([(frame("b/frame")?, df!("n" => [7_i64, 8])?)]);
    let before = noted("given chain a");
    let mut levels: Vec<Vec<FrameId>> = Vec::new();
    let (rows, _) = collect_with(
        &pipeline,
        &[frame("d/frame")?],
        &HashMap::new(),
        &kept,
        |frames, _, _, _| levels.push(frames.to_vec()),
    )?;
    assert_eq!(levels, [[frame("c/frame")?]]);
    assert_eq!(each(&rows)?, [[7, 8]]);
    assert_eq!(noted("given chain a"), before);
    Ok(())
}
