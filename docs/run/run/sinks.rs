//! A sink's rows: written as Polars streams them, with the shared work above them done once.

use polaroid_run::Mode;
use serde_json::json;

use crate::blocks::seen;
use crate::{Result, checked, node, place, rows, text, wrote};

#[test]
fn a_lie_into_a_csv_sink_is_written_as_it_is_and_no_fault_is_given() -> Result {
    let (_scratch, output) = place()?;
    let pipeline = checked(json!([
        rows("rows", &[3, 5]),
        node(
            "lies",
            "lies",
            json!(["rows/frame"]),
            json!({ "halves": true })
        ),
        node(
            "save",
            "save_csv",
            json!(["lies/frame"]),
            json!({ "path": "lies.csv" })
        ),
    ]))?;
    assert_eq!(wrote(&pipeline, &["save"], &output, Mode::Swap), None);
    let target = output
        .directory()
        .join("lies.csv");
    assert_eq!(text(&target).as_deref(), Some("n\n1.5\n2.5\n"));
    Ok(())
}

#[test]
fn two_sinks_and_a_write_of_one_step_run_that_step_once() -> Result {
    let (_scratch, output) = place()?;
    let numbers: Vec<i64> = (1..=1000).collect();
    let pipeline = checked(json!([
        rows("rows", &numbers),
        node(
            "tally",
            "tally",
            json!(["rows/frame"]),
            json!({ "name": "two sinks and a write" })
        ),
        node(
            "a",
            "save_csv",
            json!(["tally/frame"]),
            json!({ "path": "a.csv" })
        ),
        node(
            "b",
            "save_csv",
            json!(["tally/frame"]),
            json!({ "path": "b.csv" })
        ),
        node(
            "w",
            "write_csv",
            json!(["tally/frame"]),
            json!({ "path": "w.csv" })
        ),
    ]))?;
    assert_eq!(
        wrote(&pipeline, &["a", "b", "w"], &output, Mode::Swap),
        None
    );
    assert_eq!(
        seen("two sinks and a write")
            .iter()
            .sum::<usize>(),
        1000
    );
    let file = |name: &str| {
        text(
            &output
                .directory()
                .join(name),
        )
    };
    assert_eq!(file("a.csv"), file("w.csv"));
    assert_eq!(file("b.csv"), file("w.csv"));
    Ok(())
}
