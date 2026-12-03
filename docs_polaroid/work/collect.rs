//! A collect: its frames one by one, what a column holds, its writers, and the node at fault.

use std::fs;

use polaroid_core::{NodeId, Stage};
use polaroid_work::{Answer, Ask, Fact, Holds, Worker};
use polars::prelude::{DataType, col};
use serde_json::{Value, json};

use crate::{Result, Scratch, answer, collected, file, frame, rows};

/// Returns a worker over the built-in blocks, with no file opened and no plugin.
fn worker() -> Worker {
    Worker::new(polaroid_builtins::blocks(), Err("no user".to_owned()))
}

/// Returns a change of a collect that names the writer `save`, the directory handed over or not.
fn saving(is_taken: bool) -> impl FnOnce(&mut Ask) {
    move |ask| {
        if let Ask::Collect {
            writers,
            is_handed_over,
            ..
        } = ask
        {
            *writers = vec!["save".into()];
            *is_handed_over = is_taken;
        }
    }
}

/// Returns the names of the columns and the count of the rows of each frame that came.
fn heads(collected: &crate::Collected) -> Vec<Option<(Vec<String>, usize)>> {
    let head = |head: &polaroid_work::Head| {
        let names = head
            .columns
            .iter_names()
            .map(ToString::to_string)
            .collect();
        (names, head.height)
    };
    collected
        .frames
        .iter()
        .map(|frame| {
            frame
                .as_ref()
                .ok()
                .map(head)
        })
        .collect()
}

#[test]
fn a_collect_answers_frame_by_frame_with_its_rows_counted_or_the_fault_that_came_instead() -> Result
{
    let mut file = file();
    file["nodes"][2] = json!({ "id": "bad", "block": "limit", "inputs": ["rows/frame"],
                               "args": { "n": "many" } });
    let frames = [
        "top/frame",
        "bad/frame",
        "rows/frame",
    ];
    let collected = collected(&mut worker(), file, &frames, |_| ())?;
    let both = || vec!["n".to_owned(), "s".to_owned()];
    assert_eq!(
        heads(&collected),
        [
            Some((both(), 2)),
            None,
            Some((both(), 3))
        ]
    );
    let fault = collected.frames[1]
        .as_ref()
        .err()
        .ok_or("a faulty node gives no rows")?;
    assert_eq!(
        (fault.node.clone(), fault.stage),
        (Some("bad".into()), Stage::Args)
    );
    assert_eq!(collected.written, Ok(()));
    Ok(())
}

#[test]
fn a_frame_comes_without_the_columns_its_want_leaves_out() -> Result {
    let leave = |ask: &mut Ask| {
        if let Ask::Collect { frames, .. } = ask {
            frames[0].without = vec!["s".to_owned()];
        }
    };
    let collected = collected(&mut worker(), file(), &["top/frame", "rows/frame"], leave)?;
    let found = heads(&collected);
    assert_eq!(found[0], Some((vec!["n".to_owned()], 2)));
    assert_eq!(found[1], Some((vec!["n".to_owned(), "s".to_owned()], 3)));
    Ok(())
}

#[test]
fn a_fact_tells_a_column_s_distinct_values_in_order_or_its_least_and_its_most() -> Result {
    let fact = |column: &str, is_range| {
        Ok::<_, Box<dyn std::error::Error>>(Fact {
            frame: frame("rows/frame")?,
            column: column.to_owned(),
            is_range,
        })
    };
    let asked = vec![
        fact("s", false)?,
        fact("n", true)?,
        fact("n", false)?,
        fact("gone", true)?,
    ];
    let ask = asked.clone();
    // no frame is asked: what a form offers needs no card to show its rows
    let collected = collected(&mut worker(), file(), &[], |collect| {
        if let Ask::Collect { facts, .. } = collect {
            *facts = ask;
        }
    })?;
    let told: Vec<(&Fact, &Holds)> = collected
        .facts
        .iter()
        .map(|column| (&column.fact, &column.holds))
        .collect();
    let range = Holds::Range {
        least: json!(1),
        most: json!(3),
    };
    assert_eq!(
        told,
        [
            (
                &asked[0],
                &Holds::Values(vec![
                    json!("a"),
                    json!("b"),
                    json!("c")
                ])
            ),
            (&asked[1], &range),
            (
                &asked[2],
                &Holds::Values(vec![json!(1), json!(2), json!(3)])
            ),
        ]
    );
    Ok(())
}

#[test]
fn a_collect_says_the_bytes_the_kept_frames_hold() -> Result {
    let mut worker = worker();
    assert_eq!(
        collected(&mut worker, file(), &["top/frame"], |_| ())?.size,
        0
    );
    let mut keeping = file();
    keeping["keep"] = json!(["rows/frame"]);
    assert!(collected(&mut worker, keeping, &["top/frame"], |_| ())?.size > 0);
    Ok(())
}

#[test]
fn the_writers_named_write_into_the_output_directory_of_the_file_opened() -> Result {
    let scratch = Scratch::new()?;
    scratch.write("work/pipeline.json", "{}")?;
    let (mut worker, _) = scratch.opened(&[])?;
    let collected = collected(&mut worker, file(), &[], saving(false))?;
    assert_eq!(collected.written, Ok(()));
    let written = fs::read_to_string(scratch.path("work/out/top.csv"))?;
    assert_eq!(written, "n,s\n3,a\n1,b\n");
    Ok(())
}

#[test]
fn a_file_never_saved_collects_its_frames_and_says_why_it_writes_nothing() -> Result {
    let collected = collected(&mut worker(), file(), &["top/frame"], saving(false))?;
    assert!(collected.frames[0].is_ok());
    let fault = collected
        .written
        .err()
        .ok_or("nothing is written")?;
    let why = "the file is not saved yet, so there is no directory to write into";
    assert_eq!((fault.stage, fault.why.as_str()), (Stage::Output, why));
    Ok(())
}

#[test]
fn a_directory_that_holds_other_files_is_written_into_only_once_it_is_handed_over() -> Result {
    let scratch = Scratch::new()?;
    scratch.write("work/pipeline.json", "{}")?;
    scratch.write("work/out/notes.txt", "a person's own")?;
    let (mut worker, _) = scratch.opened(&[])?;
    let refused = collected(&mut worker, file(), &[], saving(false))?
        .written
        .err()
        .ok_or("the directory is not taken")?;
    assert_eq!(refused.stage, Stage::Output);
    assert!(
        refused
            .why
            .contains("a person must hand it over first"),
        "{}",
        refused.why
    );
    assert!(
        !scratch
            .path("work/out/top.csv")
            .exists()
    );
    assert_eq!(
        collected(&mut worker, file(), &[], saving(true))?.written,
        Ok(())
    );
    assert!(
        scratch
            .path("work/out/top.csv")
            .exists()
    );
    assert!(
        scratch
            .path("work/out/notes.txt")
            .exists()
    );
    Ok(())
}

#[test]
fn locate_finds_the_node_that_made_the_newest_collect_fail() -> Result {
    let mut worker = worker();
    assert_eq!(answer(&mut worker, Ask::Locate)?, Answer::Located(None));
    let whole = serde_json::to_value(col("s").strict_cast(DataType::Int64))?;
    let cast: Value = json!({ "id": "cast", "block": "with_columns", "inputs": ["rows/frame"],
                              "args": { "exprs": [whole] } });
    let below = json!({ "id": "below", "block": "limit", "inputs": ["cast/frame"] });
    let file = json!({ "nodes": [rows(), cast, below] });
    let collected = collected(&mut worker, file, &["below/frame"], |_| ())?;
    assert!(collected.frames[0].is_err());
    let Answer::Located(Some(fault)) = answer(&mut worker, Ask::Locate)? else {
        return Err("the node at fault is found".into());
    };
    assert_eq!(fault.node, Some(NodeId::from("cast")));
    Ok(())
}
