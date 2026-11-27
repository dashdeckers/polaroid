//! What a kept frame's rows could go stale behind, and how each makes the frame not current.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

use polaroid_core::kernels::kernel;
use polaroid_core::registry::block;
use polaroid_core::{Kernels, Registry};
use polaroid_session::Session;
use polars::prelude::*;
use serde_json::{Value, json};

use crate::core_tests::blocks::{Rows, Scratch};
use crate::preview::{chain, place};
use crate::run_tests::blocks::Tally;
use crate::{
    Result,
    Widen,
    checked,
    checked_with,
    filter,
    modified,
    node,
    passed,
    previewed,
    put,
    scan,
    tally,
    touch,
};

#[test]
fn a_changed_file_makes_every_frame_below_it_not_current() -> Result {
    let scratch = place()?;
    let pipeline = chain("changed file", 9, &scratch.0)?;
    let mut session = Session::default();
    previewed(&mut session, &pipeline, &["few/frame"])?;
    put(
        &scratch
            .0
            .join("n.csv"),
        "n\n1\n2\n3\n4\n",
        2,
    )?;
    assert_eq!(
        previewed(&mut session, &pipeline, &["few/frame"])?,
        [[1, 2, 3, 4]]
    );
    assert_eq!(passed("changed file"), 7);
    Ok(())
}

#[test]
fn a_file_replaced_by_one_of_the_same_size_is_not_current() -> Result {
    let scratch = place()?;
    let pipeline = chain("replaced", 9, &scratch.0)?;
    let mut session = Session::default();
    previewed(&mut session, &pipeline, &["few/frame"])?;
    let new = scratch
        .0
        .join("new.csv");
    put(&new, "n\n4\n5\n6\n", 2)?;
    fs::rename(
        &new,
        scratch
            .0
            .join("n.csv"),
    )?;
    assert_eq!(
        previewed(&mut session, &pipeline, &["few/frame"])?,
        [[4, 5, 6]]
    );
    Ok(())
}

#[test]
fn a_file_touched_without_a_change_is_computed_again() -> Result {
    let scratch = place()?;
    let pipeline = chain("touched", 9, &scratch.0)?;
    let mut session = Session::default();
    previewed(&mut session, &pipeline, &["few/frame"])?;
    touch(
        &scratch
            .0
            .join("n.csv"),
        2,
    )?;
    assert_eq!(
        previewed(&mut session, &pipeline, &["few/frame"])?,
        [[1, 2, 3]]
    );
    assert_eq!(passed("touched"), 6);
    Ok(())
}

#[test]
fn a_file_modified_within_two_seconds_is_never_current() -> Result {
    let scratch = place()?;
    let path = scratch
        .0
        .join("n.csv");
    fs::write(&path, "n\n1\n2\n3\n")?;
    let pipeline = chain("just written", 9, &scratch.0)?;
    let mut session = Session::default();
    previewed(&mut session, &pipeline, &["few/frame"])?;
    assert_eq!(session.size(), 0);
    previewed(&mut session, &pipeline, &["few/frame"])?;
    assert_eq!(passed("just written"), 6);
    touch(&path, 1)?;
    previewed(&mut session, &pipeline, &["few/frame"])?;
    previewed(&mut session, &pipeline, &["few/frame"])?;
    assert_eq!(passed("just written"), 9);
    Ok(())
}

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
fn of_two_sources_one_changed_computes_again_only_what_reads_it() -> Result {
    let scratch = place()?;
    put(
        &scratch
            .0
            .join("m.csv"),
        "n\n2\n3\n4\n",
        1,
    )?;
    let pipeline = checked(
        json!({ "nodes": [
            scan("one", "n.csv"),
            scan("two", "m.csv"),
            tally("a", "one/frame", "two sources, one"),
            tally("b", "two/frame", "two sources, two"),
            node("both", "join", json!(["a/frame", "b/frame"]), json!({ "on": "n" })),
        ], "keep": ["a/frame", "b/frame"] }),
        &scratch.0,
    )?;
    let mut session = Session::default();
    let mut joined = || -> Result<Vec<Vec<i64>>> {
        let mut rows = previewed(&mut session, &pipeline, &["both/frame"])?;
        rows.iter_mut()
            .for_each(|rows| rows.sort_unstable());
        Ok(rows)
    };
    assert_eq!(joined()?, [[2, 3]]);
    put(
        &scratch
            .0
            .join("m.csv"),
        "n\n1\n2\n",
        2,
    )?;
    assert_eq!(joined()?, [[1, 2]]);
    assert_eq!(
        (passed("two sources, one"), passed("two sources, two")),
        (3, 5)
    );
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
fn the_same_file_read_from_another_pipeline_directory_is_not_current() -> Result {
    let (here, there) = (place()?, Scratch::new());
    put(
        &there
            .0
            .join("n.csv"),
        "n\n7\n8\n9\n",
        1,
    )?;
    let mut session = Session::default();
    let first = chain("moved", 9, &here.0)?;
    previewed(&mut session, &first, &["few/frame"])?;
    let moved = chain("moved", 9, &there.0)?;
    assert_eq!(previewed(&mut session, &moved, &["few/frame"])?, [[7, 8]]);
    Ok(())
}

#[test]
fn a_glob_source_is_current_until_a_file_it_matches_comes_or_goes() -> Result {
    let scratch = Scratch::new();
    let parts = scratch
        .0
        .join("parts");
    fs::create_dir(&parts)?;
    put(&parts.join("a.csv"), "n\n1\n", 1)?;
    let pipeline = checked(
        json!({ "nodes": [
            scan("source", "parts/*.csv"),
            tally("heavy", "source/frame", "glob"),
        ], "keep": ["heavy/frame"] }),
        &scratch.0,
    )?;
    let mut session = Session::default();
    let mut sorted = || -> Result<Vec<i64>> {
        let mut rows = previewed(&mut session, &pipeline, &["heavy/frame"])?.concat();
        rows.sort_unstable();
        Ok(rows)
    };
    assert_eq!(sorted()?, [1]);
    put(&parts.join("notes.txt"), "", 1)?;
    assert_eq!(sorted()?, [1]);
    assert_eq!(passed("glob"), 1);
    put(&parts.join("b.csv"), "n\n2\n", 1)?;
    assert_eq!(sorted()?, [1, 2]);
    fs::remove_file(parts.join("b.csv"))?;
    assert_eq!(sorted()?, [1]);
    assert_eq!(passed("glob"), 4);
    Ok(())
}

#[test]
fn a_file_added_below_a_directory_source_makes_its_readers_not_current() -> Result {
    let scratch = Scratch::new();
    let data = scratch
        .0
        .join("data");
    fs::create_dir_all(data.join("sub"))?;
    put(&data.join("a.csv"), "n\n1\n", 1)?;
    let pipeline = checked(
        json!({ "nodes": [
            scan("source", "data"),
            tally("heavy", "source/frame", "directory"),
        ], "keep": ["heavy/frame"] }),
        &scratch.0,
    )?;
    let mut session = Session::default();
    assert_eq!(previewed(&mut session, &pipeline, &["heavy/frame"])?, [[1]]);
    put(&data.join("sub/b.csv"), "n\n2\n", 1)?;
    let mut rows = previewed(&mut session, &pipeline, &["heavy/frame"])?.concat();
    rows.sort_unstable();
    assert_eq!(rows, [1, 2]);
    Ok(())
}

#[test]
fn a_file_modified_in_the_future_is_current_like_any_other() -> Result {
    let scratch = place()?;
    modified(
        &scratch
            .0
            .join("n.csv"),
        SystemTime::now() + std::time::Duration::from_secs(3600),
    )?;
    let pipeline = chain("future", 9, &scratch.0)?;
    let mut session = Session::default();
    for _ in 0..3 {
        previewed(&mut session, &pipeline, &["few/frame"])?;
    }
    assert_eq!(passed("future"), 3);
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

#[cfg(unix)]
#[test]
fn a_file_renamed_over_by_one_of_the_same_size_and_modified_time_is_not_current() -> Result {
    let scratch = place()?;
    let pipeline = chain("renamed over", 9, &scratch.0)?;
    let mut session = Session::default();
    previewed(&mut session, &pipeline, &["few/frame"])?;
    let new = scratch
        .0
        .join("new.csv");
    put(&new, "n\n4\n5\n6\n", 1)?;
    fs::rename(
        &new,
        scratch
            .0
            .join("n.csv"),
    )?;
    assert_eq!(
        previewed(&mut session, &pipeline, &["few/frame"])?,
        [[4, 5, 6]]
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_link_retargeted_to_a_file_or_directory_of_the_same_sizes_and_times_is_not_current() -> Result {
    use std::os::unix::fs::symlink;
    let scratch = Scratch::new();
    for (version, text) in [
        ("v1", "n\n1\n"),
        ("v2", "n\n2\n"),
    ] {
        fs::create_dir(
            scratch
                .0
                .join(version),
        )?;
        put(
            &scratch
                .0
                .join(version)
                .join("n.csv"),
            text,
            1,
        )?;
    }
    let pipeline = |source: &str| {
        checked(
            json!({ "nodes": [
                scan("source", source),
                tally("heavy", "source/frame", "retargeted"),
            ], "keep": ["heavy/frame"] }),
            &scratch.0,
        )
    };
    let (file, directory) = (
        scratch
            .0
            .join("n.csv"),
        scratch
            .0
            .join("data"),
    );
    symlink(
        scratch
            .0
            .join("v1/n.csv"),
        &file,
    )?;
    symlink(scratch.0.join("v1"), &directory)?;
    let mut session = Session::default();
    for (source, link) in [
        ("n.csv", &file),
        ("data", &directory),
    ] {
        let pipeline = pipeline(source)?;
        assert_eq!(previewed(&mut session, &pipeline, &["heavy/frame"])?, [[1]]);
        fs::remove_file(link)?;
        let target = match source {
            "n.csv" => scratch
                .0
                .join("v2/n.csv"),
            _ => scratch.0.join("v2"),
        };
        symlink(target, link)?;
        assert_eq!(previewed(&mut session, &pipeline, &["heavy/frame"])?, [[2]]);
    }
    Ok(())
}
