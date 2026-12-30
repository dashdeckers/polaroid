//! The edits a kept frame's rows could go stale behind, and how each makes the frame not current.

use std::collections::HashMap;
use std::path::Path;

use polaroid_core::kernels::kernel;
use polaroid_core::registry::block;
use polaroid_core::{Kernels, Registry};
use polaroid_session::Session;
use polars::prelude::*;
use serde_json::{Value, json};

use crate::core_tests::blocks::Rows;
use crate::preview::place;
use crate::run_tests::blocks::Tally;
use crate::{Result, Widen, checked, checked_with, filter, node, passed, previewed, scan, tally};

#[test]
fn a_node_above_changed_and_changed_back_gives_the_rows_of_each_state() -> Result {
    let scratch = place()?;
    let above = |limit: i64| {
        checked(
            json!({ "nodes": [
                scan("source", "n.csv"),
                filter("top", "source/frame", col("n").gt(lit(limit)))?,
                tally("heavy", "top/frame", "changed back"),
            ], "keep": ["heavy/frame"] }),
            &scratch.0,
        )
    };
    let mut session = Session::default();
    let mut seen = Vec::new();
    for limit in [0, 1, 0, 0] {
        seen.push(previewed(&mut session, &above(limit)?, &["heavy/frame"])?);
    }
    assert_eq!(
        seen,
        [
            [vec![1, 2, 3]],
            [vec![2, 3]],
            [vec![1, 2, 3]],
            [vec![1, 2, 3]]
        ]
    );
    assert_eq!(passed("changed back"), 8);
    Ok(())
}

#[test]
fn a_changed_group_makes_the_frames_below_its_uses_not_current() -> Result {
    let scratch = place()?;
    let grouped = |limit: i64| -> Result<Value> {
        let group = json!({ "nodes": [
            node("rows", "input", json!([]), json!({})),
            filter("keep", "rows/frame", col("n").gt(lit(limit)))?,
            node("written", "output", json!(["keep/frame"]), json!({})),
        ] });
        Ok(json!({
            "nodes": [
                scan("source", "n.csv"),
                node("left", "g", json!(["source/frame"]), json!({})),
                tally("heavy", "left/written", "group"),
            ],
            "keep": ["heavy/frame"],
            "groups": { "g": group },
        }))
    };
    let mut session = Session::default();
    previewed(
        &mut session,
        &checked(grouped(0)?, &scratch.0)?,
        &["heavy/frame"],
    )?;
    let changed = checked(grouped(2)?, &scratch.0)?;
    assert_eq!(previewed(&mut session, &changed, &["heavy/frame"])?, [[3]]);
    assert_eq!(passed("group"), 4);
    Ok(())
}

#[test]
fn a_kernel_that_makes_another_expression_under_its_name_makes_its_readers_not_current() -> Result {
    let scratch = place()?;
    let none = json!({ "type": "object", "properties": {}, "additionalProperties": false });
    let above = |limit: i64| {
        Kernels::new([kernel(
            "t.cut",
            &["column"],
            &none,
            move |inputs, _| {
                let input = inputs
                    .first()
                    .cloned()
                    .unwrap_or_else(|| col("n"));
                Ok(input.gt(lit(limit)))
            },
        )])
    };
    let cut = json!({ "$kernel": "t.cut", "inputs": [{ "Column": "n" }] });
    let fields = json!({ "nodes": [
        scan("source", "n.csv"),
        node("top", "filter", json!(["source/frame"]), json!({ "predicates": [cut] })),
        tally("heavy", "top/frame", "kernel"),
    ], "keep": ["heavy/frame"] });
    let mut session = Session::default();
    for (limit, rows) in [
        (0, vec![1, 2, 3]),
        (1, vec![2, 3]),
    ] {
        let pipeline = checked_with(
            fields.clone(),
            &scratch.0,
            &crate::registry(),
            &above(limit),
        )?;
        assert_eq!(
            previewed(&mut session, &pipeline, &["heavy/frame"])?,
            [rows]
        );
    }
    assert_eq!(passed("kernel"), 5);
    Ok(())
}

#[test]
fn a_block_with_other_columns_under_the_same_name_is_computed_again() -> Result {
    let fields = json!({ "nodes": [
        node("rows", "rows", json!([]), json!({ "columns": { "n": [1, 2] } })),
        node("step", "step", json!(["rows/frame"]), json!({ "name": "renamed block" })),
    ], "keep": ["step/frame"] });
    let tallied = Registry::new([
        block::<Rows, _, _>("rows"),
        block::<Tally, _, _>("step"),
    ]);
    let widened = Registry::new([
        block::<Rows, _, _>("rows"),
        block::<Widen, _, _>("step"),
    ]);
    let mut session = Session::default();
    for (registry, width) in [(tallied, 1), (widened, 2)] {
        let pipeline = checked_with(
            fields.clone(),
            Path::new(""),
            &registry,
            &Kernels::default(),
        )?;
        let (answers, _) =
            session.preview(&pipeline, &[crate::frame("step/frame")?], &HashMap::new());
        let widths = answers
            .into_iter()
            .map(|answer| answer.map(|rows| rows.width()))
            .collect::<std::result::Result<Vec<usize>, _>>()?;
        assert_eq!(widths, [width]);
    }
    Ok(())
}

#[test]
fn a_frame_put_into_keep_above_a_kept_frame_makes_it_computed_again() -> Result {
    let scratch = place()?;
    let kept = |keep: Value| {
        checked(
            json!({ "nodes": [
                scan("source", "n.csv"),
                tally("upper", "source/frame", "kept above, upper"),
                tally("lower", "upper/frame", "kept above, lower"),
            ], "keep": keep }),
            &scratch.0,
        )
    };
    let mut session = Session::default();
    previewed(
        &mut session,
        &kept(json!(["lower/frame"]))?,
        &["lower/frame"],
    )?;
    let both = kept(json!(["upper/frame", "lower/frame"]))?;
    previewed(&mut session, &both, &["lower/frame"])?;
    previewed(&mut session, &both, &["lower/frame"])?;
    assert_eq!(passed("kept above, lower"), 6);
    Ok(())
}

#[test]
fn a_table_whose_columns_are_reordered_above_a_kept_frame_that_takes_the_first_is_computed_again()
-> Result {
    let ordered = |columns: Value| {
        checked(
            json!({ "nodes": [
                node("t", "ordered", json!([]), json!({ "columns": columns })),
                node("first", "first", json!(["t/frame"]), json!({})),
                tally("heavy", "first/frame", "reordered"),
            ], "keep": ["heavy/frame"] }),
            Path::new(""),
        )
    };
    let (ab, ba) = (
        ordered(json!({ "a": [1], "b": [2] }))?,
        ordered(json!({ "b": [2], "a": [1] }))?,
    );
    let mut session = Session::default();
    assert_eq!(previewed(&mut session, &ab, &["heavy/frame"])?, [[1]]);
    assert_eq!(previewed(&mut session, &ba, &["heavy/frame"])?, [[2]]);
    assert_eq!(
        previewed(&mut session, &ba, &["heavy/frame"])?,
        polaroid_run::collect(&ba, &[crate::frame("heavy/frame")?])?
            .iter()
            .map(crate::numbers)
            .collect::<Result<Vec<_>>>()?
    );
    Ok(())
}
