//! Measured, not pinned: a preview over many files, and one after an edit below a heavy kept step.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use polaroid_core::Pipeline;
use polaroid_session::Session;
use polars::prelude::*;
use serde_json::json;

use crate::core_tests::blocks::Scratch;
use crate::{Result, checked, filter, frame, put, scan};

/// Returns the shortest of five times `work` takes.
fn fastest(mut work: impl FnMut()) -> Duration {
    (0..5)
        .map(|_| {
            let started = Instant::now();
            work();
            started.elapsed()
        })
        .min()
        .unwrap_or_default()
}

#[test]
fn a_preview_with_nothing_changed_over_five_hundred_files_and_a_glob_over_them_is_measured()
-> Result {
    let scratch = Scratch::new();
    let parts = scratch
        .0
        .join("parts");
    fs::create_dir(&parts)?;
    for file in 0..500 {
        put(
            &parts.join(format!("{file:03}.csv")),
            &format!("n\n{file}\n"),
            1,
        )?;
    }
    let mut times = Vec::new();
    for source in ["parts", "parts/*.csv"] {
        let pipeline = checked(
            json!({ "nodes": [
                scan("source", source),
                filter("heavy", "source/frame", col("n").gt_eq(lit(0)))?,
            ], "keep": ["heavy/frame"] }),
            &scratch.0,
        )?;
        let mut session = Session::default();
        let asked = [frame("heavy/frame")?];
        session.preview(&pipeline, &asked, &HashMap::new());
        times.push(fastest(|| {
            let (rows, _) = session.preview(&pipeline, &asked, &HashMap::new());
            assert!(
                rows.iter()
                    .all(|rows| rows
                        .as_ref()
                        .is_ok_and(|rows| rows.height() == 500))
            );
        }));
    }
    eprintln!("a preview with nothing changed over 500 files: a directory, a glob {times:?}");
    Ok(())
}

/// Returns a scan of `n.csv`, a heavy step kept, and `few`, its rows below `below`.
fn heavy(
    below: i64,
    directory: &Path,
) -> Result<Pipeline> {
    let heavy = (1..=12)
        .map(|round| {
            (col("n") * lit(7919 * round) % lit(100_003))
                .rank(RankOptions::default(), None)
                .gt_eq(lit(0))
        })
        .reduce(Expr::and)
        .unwrap_or_else(|| lit(true));
    checked(
        json!({ "nodes": [
            scan("source", "n.csv"),
            filter("heavy", "source/frame", heavy)?,
            filter("few", "heavy/frame", col("n").lt(lit(below)))?,
        ], "keep": ["heavy/frame"] }),
        directory,
    )
}

#[test]
fn a_preview_after_an_edit_below_a_heavy_kept_step_over_100000_rows_is_measured() -> Result {
    let scratch = Scratch::new();
    let numbers: String = (0..100_000)
        .map(|n| format!("{n}\n"))
        .collect();
    put(
        &scratch
            .0
            .join("n.csv"),
        &format!("n\n{numbers}"),
        1,
    )?;
    let few = [frame("few/frame")?];
    let mut session = Session::default();
    session.preview(&heavy(50_000, &scratch.0)?, &few, &HashMap::new());
    let edited = heavy(10, &scratch.0)?;
    let started = Instant::now();
    let (answers, _) = session.preview(&edited, &few, &HashMap::new());
    let with = started.elapsed();
    let started = Instant::now();
    let without = polaroid_run::collect(&edited, &few)?;
    let alone = started.elapsed();
    let answers: Vec<DataFrame> = answers
        .into_iter()
        .collect::<std::result::Result<_, _>>()?;
    assert_eq!(answers, without);
    assert_eq!(
        answers
            .iter()
            .map(DataFrame::height)
            .sum::<usize>(),
        10
    );
    eprintln!(
        "a preview after an edit below a heavy kept step: {with:?} with the session, \
         {alone:?} without"
    );
    Ok(())
}
