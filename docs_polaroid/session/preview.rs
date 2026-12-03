//! A preview: the frames asked, from the kept rows that are current, and the rest collected.

use std::collections::HashMap;
use std::path::Path;

use polaroid_core::Pipeline;
use polaroid_session::Session;
use polars::prelude::*;
use serde_json::json;

use crate::core_tests::blocks::Scratch;
use crate::run_tests::blocks::seen;
use crate::{Result, checked, filter, frame, node, passed, previewed, put, scan, tally};

/// Returns a new directory with the file `n.csv` of the numbers 1, 2 and 3.
pub fn place() -> Result<Scratch> {
    let scratch = Scratch::new();
    put(
        &scratch
            .0
            .join("n.csv"),
        "n\n1\n2\n3\n",
        1,
    )?;
    Ok(scratch)
}

/// Returns a scan of `n.csv`, a kept tally `heavy` named `name`, and `few`, its rows under `below`.
pub fn chain(
    name: &str,
    below: i64,
    directory: &Path,
) -> Result<Pipeline> {
    checked(
        json!({ "nodes": [
            scan("source", "n.csv"),
            tally("heavy", "source/frame", name),
            filter("few", "heavy/frame", col("n").lt(lit(below)))?,
        ], "keep": ["heavy/frame"] }),
        directory,
    )
}

#[test]
fn a_second_preview_with_no_edit_computes_nothing_above_its_kept_frames() -> Result {
    let scratch = place()?;
    let pipeline = chain("no edit", 3, &scratch.0)?;
    let mut session = Session::default();
    assert_eq!(
        previewed(&mut session, &pipeline, &["few/frame"])?,
        [[1, 2]]
    );
    let planned = seen("no edit plans");
    assert_eq!(
        previewed(&mut session, &pipeline, &["few/frame"])?,
        [[1, 2]]
    );
    assert_eq!(passed("no edit"), 3);
    assert_eq!(seen("no edit plans"), planned);
    Ok(())
}

#[test]
fn an_edit_below_a_kept_frame_computes_only_below_it() -> Result {
    let scratch = place()?;
    let below = |limit: i64| {
        checked(
            json!({ "nodes": [
                scan("source", "n.csv"),
                tally("heavy", "source/frame", "edit below, above"),
                filter("few", "heavy/frame", col("n").lt(lit(limit)))?,
                tally("after", "few/frame", "edit below, below"),
            ], "keep": ["heavy/frame"] }),
            &scratch.0,
        )
    };
    let mut session = Session::default();
    assert_eq!(
        previewed(&mut session, &below(3)?, &["after/frame"])?,
        [[1, 2]]
    );
    assert_eq!(
        previewed(&mut session, &below(2)?, &["after/frame"])?,
        [[1]]
    );
    assert_eq!(passed("edit below, above"), 3);
    assert_eq!(passed("edit below, below"), 3);
    Ok(())
}

#[test]
fn an_edit_above_a_kept_frame_computes_it_again() -> Result {
    let scratch = place()?;
    let above = |limit: i64| {
        checked(
            json!({ "nodes": [
                scan("source", "n.csv"),
                filter("top", "source/frame", col("n").gt(lit(limit)))?,
                tally("heavy", "top/frame", "edit above"),
            ], "keep": ["heavy/frame"] }),
            &scratch.0,
        )
    };
    let mut session = Session::default();
    assert_eq!(
        previewed(&mut session, &above(0)?, &["heavy/frame"])?,
        [[1, 2, 3]]
    );
    assert_eq!(
        previewed(&mut session, &above(1)?, &["heavy/frame"])?,
        [[2, 3]]
    );
    assert_eq!(passed("edit above"), 5);
    Ok(())
}

#[test]
fn a_frame_both_kept_and_asked_is_answered_from_its_rows_with_no_collect() -> Result {
    let scratch = place()?;
    let pipeline = chain("kept and asked", 3, &scratch.0)?;
    let mut session = Session::default();
    let (first, _) = session.preview(&pipeline, &[frame("heavy/frame")?], &HashMap::new());
    let planned = seen("kept and asked plans");
    let (again, unshared) = session.preview(&pipeline, &[frame("heavy/frame")?], &HashMap::new());
    assert_eq!(seen("kept and asked plans"), planned);
    assert_eq!(passed("kept and asked"), 3);
    assert!(!unshared);
    assert_eq!(again, first);
    Ok(())
}

#[test]
fn only_the_frames_the_file_keeps_are_kept() -> Result {
    let scratch = place()?;
    let pipeline = chain("only kept", 3, &scratch.0)?;
    let mut session = Session::default();
    let (answers, _) = session.preview(
        &pipeline,
        &[
            frame("few/frame")?,
            frame("heavy/frame")?,
        ],
        &HashMap::new(),
    );
    let heavy = answers
        .last()
        .cloned()
        .transpose()?
        .map(|rows| rows.estimated_size());
    assert_eq!(Some(session.size()), heavy);
    Ok(())
}

#[test]
fn a_frame_taken_out_of_keep_is_dropped_and_computed_again_when_put_back() -> Result {
    let scratch = place()?;
    let pipeline = chain("out of keep", 3, &scratch.0)?;
    let mut fields = json!({ "nodes": [
        scan("source", "n.csv"),
        tally("heavy", "source/frame", "out of keep"),
        filter("few", "heavy/frame", col("n").lt(lit(3)))?,
    ] });
    let unkept = checked(fields.clone(), &scratch.0)?;
    fields["keep"] = json!(["heavy/frame"]);
    let back = checked(fields, &scratch.0)?;
    let mut session = Session::default();
    previewed(&mut session, &pipeline, &["few/frame"])?;
    previewed(&mut session, &unkept, &["few/frame"])?;
    assert_eq!(session.size(), 0);
    previewed(&mut session, &back, &["few/frame"])?;
    previewed(&mut session, &back, &["few/frame"])?;
    assert_eq!(passed("out of keep"), 9);
    Ok(())
}

#[test]
fn a_preview_gives_what_collect_gives_with_the_same_kept_frames() -> Result {
    let scratch = place()?;
    let mut session = Session::default();
    for below in [3, 2, 4] {
        let pipeline = chain("as collect", below, &scratch.0)?;
        let asked = [
            frame("few/frame")?,
            frame("heavy/frame")?,
        ];
        let (answers, _) = session.preview(&pipeline, &asked, &HashMap::new());
        let answers: Vec<DataFrame> = answers
            .into_iter()
            .collect::<std::result::Result<_, _>>()?;
        assert_eq!(answers, polaroid_run::collect(&pipeline, &asked)?);
    }
    Ok(())
}

#[test]
fn a_kept_frame_keeps_one_draw_until_something_above_it_changes() -> Result {
    let numbers: Vec<i64> = (1..=100).collect();
    let half = int_range(lit(0), len(), 1, IDX_DTYPE)
        .shuffle(None)
        .lt(len() / lit(2));
    let drawn = |predicate: Expr| {
        crate::checked(
            json!({ "nodes": [
                node("rows", "rows", json!([]), json!({ "columns": { "n": numbers } })),
                filter("draw", "rows/frame", predicate)?,
                tally("after", "draw/frame", "one draw"),
            ], "keep": ["draw/frame"] }),
            Path::new(""),
        )
    };
    let mut session = Session::default();
    let first = previewed(&mut session, &drawn(half.clone())?, &["after/frame"])?;
    assert_eq!(
        previewed(&mut session, &drawn(half.clone())?, &["after/frame"])?,
        first
    );
    let changed = drawn(half.and(col("n").gt(lit(0))))?;
    assert_ne!(previewed(&mut session, &changed, &["after/frame"])?, first);
    Ok(())
}

#[test]
fn a_failed_preview_keeps_the_kept_frames_of_the_levels_that_passed() -> Result {
    let scratch = place()?;
    let broken = |panics: bool| {
        let after = json!({ "name": "failed, after", "panics": panics });
        checked(
            json!({ "nodes": [
                scan("source", "n.csv"),
                tally("heavy", "source/frame", "failed, kept"),
                node("after", "tally", json!(["heavy/frame"]), after),
            ], "keep": ["heavy/frame"] }),
            &scratch.0,
        )
    };
    let mut session = Session::default();
    let (answers, _) = session.preview(&broken(true)?, &[frame("after/frame")?], &HashMap::new());
    assert!(
        answers
            .iter()
            .all(std::result::Result::is_err)
    );
    assert!(session.size() > 0);
    assert_eq!(
        previewed(&mut session, &broken(false)?, &["after/frame"])?,
        [[1, 2, 3]]
    );
    assert_eq!(passed("failed, kept"), 3);
    Ok(())
}

#[test]
fn a_frame_without_columns_is_answered_with_its_fault_and_stops_no_other() -> Result {
    let scratch = place()?;
    let pipeline = chain("no columns", 3, &scratch.0)?;
    let mut session = Session::default();
    let (answers, _) = session.preview(
        &pipeline,
        &[
            frame("nope/frame")?,
            frame("few/frame")?,
        ],
        &HashMap::new(),
    );
    let said: Vec<std::result::Result<usize, String>> = answers
        .into_iter()
        .map(|answer| {
            answer
                .map(|rows| rows.height())
                .map_err(|fault| fault.why)
        })
        .collect();
    assert_eq!(
        said,
        [
            Err("there is no node 'nope'".to_owned()),
            Ok(2)
        ]
    );
    Ok(())
}

#[test]
fn kept_gives_the_rows_of_each_kept_frame_as_the_newest_preview_left_them() -> Result {
    let scratch = place()?;
    let pipeline = chain("given", 3, &scratch.0)?;
    let mut session = Session::default();
    assert!(
        session
            .kept()
            .is_empty()
    );
    previewed(&mut session, &pipeline, &["few/frame"])?;
    let kept = session.kept();
    let heights: Vec<usize> = kept
        .get(&frame("heavy/frame")?)
        .into_iter()
        .map(DataFrame::height)
        .collect();
    assert_eq!((kept.len(), heights), (1, vec![3]));
    Ok(())
}

#[test]
fn clear_drops_every_kept_frame() -> Result {
    let scratch = place()?;
    let pipeline = chain("cleared", 3, &scratch.0)?;
    let mut session = Session::default();
    previewed(&mut session, &pipeline, &["few/frame"])?;
    session.clear();
    assert_eq!(session.size(), 0);
    previewed(&mut session, &pipeline, &["few/frame"])?;
    assert_eq!(passed("cleared"), 6);
    Ok(())
}

#[test]
fn size_is_the_sum_of_what_polars_estimates() -> Result {
    let scratch = place()?;
    let pipeline = checked(
        json!({ "nodes": [
            scan("source", "n.csv"),
            tally("a", "source/frame", "size a"),
            filter("b", "a/frame", col("n").lt(lit(3)))?,
        ], "keep": ["a/frame", "b/frame"] }),
        &scratch.0,
    )?;
    let mut session = Session::default();
    let (answers, _) = session.preview(
        &pipeline,
        &[
            frame("a/frame")?,
            frame("b/frame")?,
        ],
        &HashMap::new(),
    );
    let estimated = answers
        .into_iter()
        .map(|answer| answer.map(|rows| rows.estimated_size()))
        .sum::<std::result::Result<usize, _>>()?;
    assert_eq!(session.size(), estimated);
    Ok(())
}

#[test]
fn a_preview_that_polars_ran_without_sharing_says_so_and_an_ordinary_one_does_not() -> Result {
    let numbers: Vec<i64> = (1..=10).collect();
    let half = serde_json::to_value(
        int_range(lit(0), len(), 1, IDX_DTYPE)
            .shuffle(Some(1))
            .cast(DataType::Float64)
            .lt(lit(0.5) * len().cast(DataType::Float64)),
    )?;
    let mut again = filter("again", "split/kept", col("n").gt(lit(0)))?;
    again["enabled"] = json!(false);
    let pipeline = crate::checked(
        json!({ "nodes": [
            node("rows", "rows", json!([]), json!({ "columns": { "n": numbers } })),
            node("split", "split", json!(["rows/frame"]), json!({ "predicate": half })),
            again,
        ] }),
        Path::new(""),
    )?;
    let (dropped, kept) = (frame("split/dropped")?, frame("split/kept")?);
    let mut session = Session::default();
    let (_, unshared) = session.preview(
        &pipeline,
        &[
            dropped,
            kept.clone(),
            frame("again/frame")?,
        ],
        &HashMap::new(),
    );
    assert!(unshared);
    let (_, unshared) = session.preview(&pipeline, &[kept], &HashMap::new());
    assert!(!unshared);
    Ok(())
}
