//! Kept frames: collected level by level before the rest, each once, and kept until the run ends.

mod failed;
mod given;

use std::collections::HashMap;

use polaroid_core::{NodeId, Pipeline};
use polaroid_run::{Mode, Output, collect, run_with};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::blocks::seen;
use crate::{Result, checked_file, frame, node, numbers, place, rows, text};

/// Runs the writers `ids` of `pipeline` into `output`, and returns the kept frames of each level.
fn levels(
    pipeline: &Pipeline,
    ids: &[&str],
    output: &Output,
    mode: Mode,
) -> std::result::Result<Vec<Vec<String>>, polaroid_core::Fault> {
    let writers: Vec<NodeId> = ids
        .iter()
        .map(|&id| id.into())
        .collect();
    let mut levels = Vec::new();
    run_with(
        pipeline,
        &[],
        &writers,
        output,
        mode,
        &HashMap::new(),
        |level, _, _, _| {
            levels.push(
                level
                    .iter()
                    .map(ToString::to_string)
                    .collect(),
            );
        },
    )?;
    Ok(levels)
}

/// Returns a node `id` of `block` that reads the frame `input`, with `args`.
fn on(
    id: &str,
    block: &str,
    input: &str,
    args: Value,
) -> Value {
    node(id, block, json!([input]), args)
}

/// Returns a `tally` called `name` that reads `input`.
fn tally(
    id: &str,
    input: &str,
    name: &str,
) -> Value {
    on(id, "tally", input, json!({ "name": name }))
}

/// Returns a `write_csv` of `input` into `path`.
fn csv(
    id: &str,
    input: &str,
    path: &str,
) -> Value {
    on(id, "write_csv", input, json!({ "path": path }))
}

/// Returns the lines of the file `name` in `output`, sorted.
fn sorted(
    output: &Output,
    name: &str,
) -> Vec<String> {
    let mut lines: Vec<String> = text(
        &output
            .directory()
            .join(name),
    )
    .unwrap_or_default()
    .lines()
    .map(str::to_owned)
    .collect();
    lines.sort();
    lines
}

/// Returns the sum of the rows `name` saw pass.
fn passed(name: &str) -> usize {
    seen(name)
        .iter()
        .sum()
}

#[test]
fn a_heavy_step_that_two_shared_parts_read_runs_once_when_kept_and_writes_the_same_rows() -> Result
{
    let numbers: Vec<i64> = (1..=1000).collect();
    let (high, low) = (
        serde_json::to_value(col("n").gt(10))?,
        serde_json::to_value(col("n").lt(900))?,
    );
    let shape = |name: &str, keep: Value| {
        checked_file(json!({ "nodes": [
            rows("rows", &numbers),
            tally("heavy", "rows/frame", name),
            on("high", "filter", "heavy/frame", json!({ "predicates": [high] })),
            on("low", "filter", "heavy/frame", json!({ "predicates": [low] })),
            on("h1", "save_csv", "high/frame", json!({ "path": "h1.csv" })),
            csv("h2", "high/frame", "h2.csv"),
            on("l1", "save_csv", "low/frame", json!({ "path": "l1.csv" })),
            csv("l2", "low/frame", "l2.csv"),
        ], "keep": keep }))
    };
    let writers = ["h1", "h2", "l1", "l2"];
    let (_kept_scratch, with) = place()?;
    let ran = levels(
        &shape("nested kept", json!(["heavy/frame"]))?,
        &writers,
        &with,
        Mode::Swap,
    )?;
    assert_eq!(ran, [["heavy/frame"]]);
    assert_eq!(passed("nested kept"), 1000);
    let (_plain_scratch, without) = place()?;
    levels(
        &shape("nested plain", json!([]))?,
        &writers,
        &without,
        Mode::Swap,
    )?;
    assert_eq!(passed("nested plain"), 2000);
    for name in [
        "h1.csv", "h2.csv", "l1.csv", "l2.csv",
    ] {
        assert_eq!(sorted(&with, name), sorted(&without, name), "{name}");
    }
    Ok(())
}

#[test]
fn three_kept_frames_in_a_chain_are_collected_in_three_levels_each_once() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = checked_file(json!({ "nodes": [
        rows("rows", &[1, 2, 3]),
        tally("a", "rows/frame", "chain a"),
        tally("b", "a/frame", "chain b"),
        tally("c", "b/frame", "chain c"),
        csv("write", "c/frame", "c.csv"),
    ], "keep": ["a/frame", "b/frame", "c/frame"] }))?;
    let ran = levels(&pipeline, &["write"], &output, Mode::Swap)?;
    assert_eq!(
        ran,
        [
            ["a/frame"],
            ["b/frame"],
            ["c/frame"]
        ]
    );
    let passes: Vec<usize> = [
        "chain a", "chain b", "chain c",
    ]
    .map(passed)
    .into();
    assert_eq!(passes, [3, 3, 3]);
    assert_eq!(sorted(&output, "c.csv"), ["1", "2", "3", "n"]);
    Ok(())
}

#[test]
fn two_kept_frames_in_one_level_are_collected_together() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = checked_file(json!({ "nodes": [
        rows("rows", &[1, 2]),
        tally("a", "rows/frame", "side a"),
        tally("b", "rows/frame", "side b"),
        csv("wa", "a/frame", "a.csv"),
        csv("wb", "b/frame", "b.csv"),
    ], "keep": ["a/frame", "b/frame"] }))?;
    let ran = levels(&pipeline, &["wa", "wb"], &output, Mode::Swap)?;
    assert_eq!(ran, [["a/frame", "b/frame"]]);
    Ok(())
}

#[test]
fn a_kept_frame_above_no_writer_is_not_collected() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = checked_file(json!({ "nodes": [
        rows("rows", &[1, 2]),
        tally("aside", "rows/frame", "kept aside"),
        csv("write", "rows/frame", "rows.csv"),
    ], "keep": ["aside/frame"] }))?;
    let ran = levels(&pipeline, &["write"], &output, Mode::Swap)?;
    assert_eq!(ran, Vec::<Vec<String>>::new());
    assert_eq!(passed("kept aside"), 0);
    Ok(())
}

#[test]
fn a_kept_frame_that_a_writer_reads_directly_is_written_from_its_rows() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = checked_file(json!({ "nodes": [
        rows("rows", &[1, 2]),
        tally("a", "rows/frame", "read directly"),
        csv("write", "a/frame", "a.csv"),
        on("save", "save_csv", "a/frame", json!({ "path": "saved.csv" })),
    ], "keep": ["a/frame"] }))?;
    let ran = levels(&pipeline, &["write", "save"], &output, Mode::Swap)?;
    assert_eq!(ran, [["a/frame"]]);
    assert_eq!(passed("read directly"), 2);
    assert_eq!(sorted(&output, "a.csv"), ["1", "2", "n"]);
    assert_eq!(sorted(&output, "saved.csv"), ["1", "2", "n"]);
    Ok(())
}

#[test]
fn an_unseeded_sample_above_a_kept_frame_is_one_draw_for_its_readers() -> Result {
    let (_scratch, output) = place()?;
    let numbers: Vec<i64> = (1..=1000).collect();
    let half = int_range(lit(0), len(), 1, IDX_DTYPE)
        .shuffle(None)
        .lt(len() / lit(2));
    let pipeline = checked_file(json!({ "nodes": [
        rows("rows", &numbers),
        on("draw", "filter", "rows/frame", json!({ "predicates": [serde_json::to_value(half)?] })),
        tally("one", "draw/frame", "one draw, first"),
        tally("two", "draw/frame", "one draw, second"),
        csv("w1", "one/frame", "one.csv"),
        csv("w2", "two/frame", "two.csv"),
    ], "keep": ["draw/frame"] }))?;
    levels(&pipeline, &["w1", "w2"], &output, Mode::Swap)?;
    assert_eq!(sorted(&output, "one.csv").len(), 501);
    assert_eq!(sorted(&output, "one.csv"), sorted(&output, "two.csv"));
    Ok(())
}

#[test]
fn a_filter_below_a_kept_frame_is_not_pushed_above_it() -> Result {
    let numbers: Vec<i64> = (1..=100).collect();
    let few = serde_json::to_value(col("m").lt_eq(10))?;
    let shape = |name: &str, keep: Value| {
        checked_file(json!({ "nodes": [
            node("rows", "rows", json!([]), json!({ "columns": { "m": numbers, "n": numbers } })),
            tally("heavy", "rows/frame", name),
            on("few", "filter", "heavy/frame", json!({ "predicates": [few] })),
            csv("write", "few/frame", "few.csv"),
        ], "keep": keep }))
    };
    let (_kept_scratch, with) = place()?;
    levels(
        &shape("pushed, kept", json!(["heavy/frame"]))?,
        &["write"],
        &with,
        Mode::Swap,
    )?;
    let (_plain_scratch, without) = place()?;
    levels(
        &shape("pushed, plain", json!([]))?,
        &["write"],
        &without,
        Mode::Swap,
    )?;
    assert_eq!((passed("pushed, kept"), passed("pushed, plain")), (100, 10));
    assert_eq!(sorted(&with, "few.csv"), sorted(&without, "few.csv"));
    Ok(())
}

#[test]
fn collect_computes_a_kept_frame_above_two_frames_asked_once() -> Result {
    let (high, low) = (
        serde_json::to_value(col("n").gt(1))?,
        serde_json::to_value(col("n").lt(3))?,
    );
    let pipeline = checked_file(json!({ "nodes": [
        rows("rows", &[1, 2, 3]),
        tally("a", "rows/frame", "collect kept"),
        on("high", "filter", "a/frame", json!({ "predicates": [high] })),
        on("low", "filter", "a/frame", json!({ "predicates": [low] })),
    ], "keep": ["a/frame"] }))?;
    let rows = collect(
        &pipeline,
        &[
            frame("high/frame")?,
            frame("low/frame")?,
        ],
    )?;
    assert_eq!(passed("collect kept"), 3);
    assert_eq!(
        rows.iter()
            .map(numbers)
            .collect::<Result<Vec<Vec<i64>>>>()?,
        [[2, 3], [1, 2]]
    );
    Ok(())
}

/// Returns the numbers of each frame of `rows`, sorted.
fn drawn(rows: &[DataFrame]) -> Result<Vec<Vec<i64>>> {
    rows.iter()
        .map(|rows| {
            let mut numbers = numbers(rows)?;
            numbers.sort_unstable();
            Ok(numbers)
        })
        .collect()
}

/// Returns 1 to 1000, `draw`, an unseeded half of them, and `nodes` below, with `keep`.
fn draw(
    nodes: Vec<Value>,
    keep: Value,
) -> Result<Pipeline> {
    let half = int_range(lit(0), len(), 1, IDX_DTYPE)
        .shuffle(None)
        .lt(len() / lit(2));
    let numbers: Vec<i64> = (1..=1000).collect();
    let mut all = vec![
        rows("rows", &numbers),
        on(
            "draw",
            "filter",
            "rows/frame",
            json!({ "predicates": [serde_json::to_value(half)?] }),
        ),
    ];
    all.extend(nodes);
    checked_file(json!({ "nodes": all, "keep": keep }))
}

#[test]
fn kept_frames_in_one_level_can_see_two_draws_of_a_part_above_them_that_is_not_kept() -> Result {
    let odd = serde_json::to_value((col("n") % lit(2)).eq(lit(1)))?;
    let pipeline = draw(
        vec![on(
            "split",
            "split",
            "draw/frame",
            json!({ "predicate": odd }),
        )],
        json!(["split/kept", "split/dropped"]),
    )?;
    let both = [
        frame("split/kept")?,
        frame("split/dropped")?,
    ];
    let totals = (0..5)
        .map(|_| {
            Ok(drawn(&collect(&pipeline, &both)?)?
                .iter()
                .map(Vec::len)
                .sum())
        })
        .collect::<Result<Vec<usize>>>()?;
    assert!(
        totals
            .iter()
            .any(|total| *total != 500),
        "{totals:?}"
    );
    Ok(())
}

#[test]
fn kept_frames_in_two_levels_compute_a_part_above_them_that_is_not_kept_twice() -> Result {
    let pipeline = draw(
        vec![
            tally("first", "draw/frame", "two levels, first"),
            tally("side", "rows/frame", "two levels, side"),
            node(
                "second",
                "join",
                json!(["draw/frame", "side/frame"]),
                json!({ "on": "n" }),
            ),
        ],
        json!([
            "first/frame",
            "side/frame",
            "second/frame"
        ]),
    )?;
    let rows = collect(
        &pipeline,
        &[
            frame("first/frame")?,
            frame("second/frame")?,
        ],
    )?;
    let [first, second] = drawn(&rows)?
        .try_into()
        .map_err(|_| "two frames")?;
    assert_eq!((first.len(), second.len()), (500, 500));
    assert_ne!(first, second);
    Ok(())
}
