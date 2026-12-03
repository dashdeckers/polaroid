//! Rows asked of the newest collect: a page of a frame, and cells as text for the clipboard.

use polaroid_work::{Answer, Ask, Worker};
use polars::prelude::*;
use serde_json::json;

use crate::{Result, answer, collected, frame, rows};

/// Returns a worker that collected the table `rows` at revision 7.
fn worker() -> Result<Worker> {
    let mut worker = Worker::new(polaroid_builtins::blocks(), Err("no user".to_owned()));
    collected(
        &mut worker,
        json!({ "nodes": [rows()] }),
        &["rows/frame"],
        |_| (),
    )?;
    Ok(worker)
}

/// Returns what `worker` answers a copy of `rows` of `columns` of the table.
fn copied(
    worker: &mut Worker,
    rows: std::ops::Range<usize>,
    columns: &[&str],
) -> Result<Answer> {
    let copy = Ask::Copy {
        frame: frame("rows/frame")?,
        rows,
        columns: columns
            .iter()
            .map(|name| (*name).to_owned())
            .collect(),
    };
    answer(worker, copy)
}

#[test]
fn rows_are_a_page_of_the_newest_collect_and_carry_its_revision() -> Result {
    let mut worker = worker()?;
    let page = Ask::Rows {
        frame: frame("rows/frame")?,
        from: 1,
        len: 50,
    };
    let Answer::Rows(page) = answer(&mut worker, page)? else {
        return Err("a page of rows is answered".into());
    };
    assert_eq!((page.revision, page.from), (7, 1));
    assert!(
        page.rows
            .equals(&df!("n" => [1i64, 2], "s" => ["b", "c"])?)
    );
    Ok(())
}

#[test]
fn rows_of_a_frame_the_newest_collect_gave_none_of_are_refused() -> Result {
    let mut worker = worker()?;
    let page = Ask::Rows {
        frame: frame("top/frame")?,
        from: 0,
        len: 50,
    };
    let why = "'top/frame' has no rows: the newest collect gave none of it";
    assert_eq!(answer(&mut worker, page)?, Answer::Refused(why.to_owned()));
    Ok(())
}

#[test]
fn a_copy_is_the_cells_as_lines_of_tabs_headed_by_their_names_unless_it_is_one_cell() -> Result {
    let mut worker = worker()?;
    let both = copied(&mut worker, 1..3, &["s", "n"])?;
    assert_eq!(both, Answer::Copied("s\tn\nb\t1\nc\t2".to_owned()));
    let one = copied(&mut worker, 0..1, &["s"])?;
    assert_eq!(one, Answer::Copied("a".to_owned()));
    assert!(matches!(
        copied(&mut worker, 0..1, &["gone"])?,
        Answer::Refused(_)
    ));
    Ok(())
}
