//! Rows asked of the newest revision: a page of a frame, and cells as text for the clipboard.

use polaroid_work::{Answer, Ask, Cell, Want, Worker};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::{Result, answer, collected, document, frame, rows};

/// Returns a worker that collected the table that the node `rows` is, at revision 7.
fn worker(rows: Value) -> Result<Worker> {
    let mut worker = Worker::new(polaroid_builtins::blocks(), Err("no user".to_owned()));
    collected(
        &mut worker,
        json!({ "nodes": [rows] }),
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
fn rows_are_a_page_of_what_was_collected_at_the_newest_revision_and_carry_it() -> Result {
    let mut worker = worker(rows())?;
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
fn rows_of_a_frame_that_no_collect_of_the_newest_revision_gave_are_refused() -> Result {
    let mut worker = worker(rows())?;
    let page = Ask::Rows {
        frame: frame("top/frame")?,
        from: 0,
        len: 50,
    };
    let why = "'top/frame' has no rows: no collect of the file as it stands gave any";
    assert_eq!(answer(&mut worker, page)?, Answer::Refused(why.to_owned()));
    Ok(())
}

#[test]
fn the_rows_of_a_collect_stay_while_the_next_is_of_the_same_revision() -> Result {
    let mut worker = worker(rows())?;
    let page = Ask::Rows {
        frame: frame("rows/frame")?,
        from: 0,
        len: 50,
    };
    let top =
        json!({ "id": "top", "block": "limit", "inputs": ["rows/frame"], "args": { "n": 2 } });
    let fields = json!({ "nodes": [rows(), top] });
    collected(&mut worker, fields.clone(), &["top/frame"], |_| ())?;
    assert!(matches!(
        answer(&mut worker, page.clone())?,
        Answer::Rows(_)
    ));
    let newer = Ask::Collect {
        revision: 8,
        document: document(fields)?,
        frames: vec![Want {
            frame: frame("top/frame")?,
            without: Vec::new(),
        }],
        facts: Vec::new(),
        writers: Vec::new(),
        is_handed_over: false,
    };
    answer(&mut worker, newer)?;
    assert!(matches!(
        answer(&mut worker, page.clone())?,
        Answer::Refused(_)
    ));

    // a frame that fails takes the place of the rows it gave before
    let mut worker = self::worker(rows())?;
    let gone = collected(&mut worker, json!({ "nodes": [] }), &["rows/frame"], |_| ())?;
    assert!(gone.frames[0].is_err());
    assert!(matches!(answer(&mut worker, page)?, Answer::Refused(_)));
    Ok(())
}

#[test]
fn a_copy_is_the_cells_as_lines_of_tabs_headed_by_their_names_unless_it_is_one_cell() -> Result {
    let mut worker = worker(rows())?;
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

#[test]
fn a_copy_holds_each_value_in_full() -> Result {
    let cells = json!({
        "float": [12345678.9],
        "list": [[1, 2, 3, 4, 5]],
        "struct": [{ "x": 0.1234567890123, "y": "a \"b\"", "z": null }],
    });
    let mut worker = worker(json!({ "id": "rows", "block": "table", "args": { "rows": cells } }))?;
    let full = [
        ("float", "12345678.9"),
        ("list", "[1, 2, 3, 4, 5]"),
        (
            "struct",
            r#"{"x": 0.1234567890123, "y": "a \"b\"", "z": null}"#,
        ),
    ];
    for (column, text) in full {
        let one = copied(&mut worker, 0..1, &[column])?;
        assert_eq!(one, Answer::Copied(text.to_owned()));
    }

    // what JSON has no word for: bytes, alone and in a struct, and a number that is none
    let zeros = format!("b\"{}\"", r"\x00".repeat(100));
    let field = Field::new("x".into(), DataType::Binary);
    let bytes = [0; 100];
    let held = (
        vec![AnyValue::BinaryOwned(
            bytes.to_vec(),
        )],
        vec![field],
    );
    let none = Series::new("".into(), [f64::NAN]);
    let full = [
        (AnyValue::Binary(&bytes), zeros.clone()),
        (
            AnyValue::StructOwned(Box::new(held)),
            format!("{{\"x\": {}}}", Value::from(zeros)),
        ),
        (AnyValue::List(none), "[NaN]".to_owned()),
    ];
    for (value, text) in full {
        let cell = Cell::new(value).ok_or("no null is among them")?;
        assert_eq!(cell.to_string(), text);
    }
    Ok(())
}

#[test]
fn a_cell_with_a_tab_a_line_break_or_a_quote_at_its_start_is_quoted_among_others() -> Result {
    let cells = json!({ "n": [1, 2, 3, 4], "s": ["a\tb", "a\nb", "\"a\" b", "a \"b\""] });
    let mut worker = worker(json!({ "id": "rows", "block": "table", "args": { "rows": cells } }))?;
    let all = copied(&mut worker, 0..4, &["s", "n"])?;
    let lines = "s\tn\n\"a\tb\"\t1\n\"a\nb\"\t2\n\"\"\"a\"\" b\"\t3\na \"b\"\t4";
    assert_eq!(all, Answer::Copied(lines.to_owned()));
    let one = copied(&mut worker, 1..2, &["s"])?;
    assert_eq!(one, Answer::Copied("a\nb".to_owned()));
    Ok(())
}
