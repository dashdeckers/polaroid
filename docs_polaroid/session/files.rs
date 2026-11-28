//! The files a kept frame's rows could go stale behind, and how each makes the frame not current.

use std::fs;
use std::time::SystemTime;

use polaroid_session::Session;
use serde_json::json;

use crate::core_tests::blocks::Scratch;
use crate::preview::{chain, place};
use crate::{Result, checked, modified, node, passed, previewed, put, scan, tally, touch};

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
fn a_directory_source_is_current_until_a_file_is_added_below_it() -> Result {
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
    assert_eq!(previewed(&mut session, &pipeline, &["heavy/frame"])?, [[1]]);
    assert_eq!(passed("directory"), 1);
    put(&data.join("sub/b.csv"), "n\n2\n", 1)?;
    let mut rows = previewed(&mut session, &pipeline, &["heavy/frame"])?.concat();
    rows.sort_unstable();
    assert_eq!(rows, [1, 2]);
    Ok(())
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test dates a file an hour from now"
)]
fn a_file_modified_in_the_future_is_never_current() -> Result {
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
    assert_eq!(passed("future"), 9);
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
