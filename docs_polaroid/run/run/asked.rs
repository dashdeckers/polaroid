//! The nodes and frames asked: writers that write once, frames as often as asked, without disk.

use std::fs::File;

use polaroid_run::{Mode, collect, run};
use serde_json::json;

use crate::{
    Result,
    checked,
    checked_file,
    files,
    frame,
    kept,
    node,
    numbers,
    place,
    rows,
    text,
    wrote,
};

#[test]
fn a_writer_that_writes_nothing_here_or_is_asked_twice_is_a_fault_of_that_node() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = checked(json!([
        rows("rows", &[1]),
        node(
            "save",
            "save_csv",
            json!(["rows/frame"]),
            json!({ "path": "rows.csv" })
        ),
        node(
            "bad",
            "save_csv",
            json!(["rows/frame"]),
            json!({ "path": "/rows.csv" })
        ),
    ]))?;
    let cases = [
        (
            &["rows"][..],
            "rows",
            "writes nothing: its block does not write",
        ),
        (&["gone"], "gone", "writes nothing: there is no such node"),
        (&["bad"], "bad", "writes nothing: it is faulty"),
        (&["save", "save"], "save", "is asked to write twice"),
    ];
    for (writers, id, why) in cases {
        let fault = wrote(&pipeline, writers, &output, Mode::Swap);
        assert_eq!(
            fault.map(|fault| (fault.node, fault.why)),
            Some((Some(id.into()), why.to_owned()))
        );
    }
    assert!(
        !output
            .directory()
            .join("rows.csv")
            .exists()
    );
    Ok(())
}

#[test]
fn a_frame_asked_twice_comes_back_twice() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = checked(json!([rows("rows", &[1, 2])]))?;
    let asked = [
        frame("rows/frame")?,
        frame("rows/frame")?,
    ];
    let frames = run(&pipeline, &asked, &[], &output, Mode::Swap)?;
    let got: Vec<Vec<i64>> = frames
        .iter()
        .map(numbers)
        .collect::<Result<_>>()?;
    assert_eq!(got, [vec![1, 2], vec![1, 2]]);
    Ok(())
}

#[test]
fn a_writer_inside_a_use_of_a_group_writes_its_file() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = checked_file(json!({
        "nodes": [
            rows("rows", &[1, 2]),
            node("use", "export", json!(["rows/frame"]), json!({})),
        ],
        "groups": { "export": { "nodes": [
            node("rows", "input", json!([]), json!({})),
            node("save", "save_csv", json!(["rows/frame"]), json!({ "path": "group.csv" })),
        ] } },
    }))?;
    assert_eq!(wrote(&pipeline, &["use/save"], &output, Mode::Swap), None);
    assert_eq!(
        text(
            &output
                .directory()
                .join("group.csv")
        ),
        Some("n\n1\n2\n".to_owned())
    );
    Ok(())
}

#[test]
fn collecting_frames_makes_nothing_on_disk_and_works_while_a_run_holds_the_lock() -> Result {
    let (scratch, output) = place()?;
    let lock = File::create(
        output
            .directory()
            .join(".polaroid_run/lock"),
    )?;
    lock.try_lock()?;
    let before = files(&scratch.0)?;
    let pipeline = checked(json!([rows("rows", &[2, 1])]))?;
    let frames = collect(
        &pipeline,
        &[
            frame("rows/frame")?,
            frame("rows/frame")?,
        ],
    )?;
    let got: Vec<Vec<i64>> = frames
        .iter()
        .map(numbers)
        .collect::<Result<_>>()?;
    assert_eq!(got, [vec![2, 1], vec![2, 1]]);
    assert_eq!(files(&scratch.0)?, before);
    assert_eq!(kept(&output)?, ["lock"]);
    Ok(())
}
