//! Columns: each node planned over empty frames, and the faults that spread to what reads it.

mod incomplete;

use polaroid_core::Stage;
use serde_json::{Result, Value, json};

use super::{checked, fault, fault_at, graph, node, set};
use crate::blocks::calls;

/// Returns a node `id` that joins `inputs` on the column `on`.
fn join(
    id: &str,
    inputs: Value,
    on: &str,
) -> Value {
    set(node(id, "join", inputs), "args", json!({ "on": on }))
}

/// Returns a node `id` that keeps the rows of `input` where the column `column` is true.
fn keep(
    id: &str,
    input: &str,
    column: &str,
) -> Value {
    let predicates = json!({ "predicates": [{ "Column": column }] });
    set(node(id, "filter", json!([input])), "args", predicates)
}

/// Returns a node `rows` that makes the rows 1 to 3 in `n`.
fn rows() -> Value {
    let rows = node("rows", "rows", json!([]));
    set(rows, "args", json!({ "columns": { "n": [1, 2, 3] } }))
}

/// Returns the nodes of a file: `rows`, then `nodes`.
fn file(nodes: Value) -> Value {
    let mut all = vec![rows()];
    all.extend(
        nodes
            .as_array()
            .cloned()
            .unwrap_or_default(),
    );
    json!({ "nodes": all })
}

#[test]
fn a_check_reads_no_rows_of_its_inputs() -> Result<()> {
    let counts = node("counts", "counts", json!(["rows/frame"]));
    let counts = set(counts, "args", json!({ "name": "a check reads no rows" }));
    let pipeline = checked(file(json!([counts])))?;
    assert_eq!(fault(&pipeline, "counts"), None);
    // `plan` was called once, on an input of no rows
    assert_eq!(calls("a check reads no rows"), [0]);
    Ok(())
}

#[test]
fn a_refusal_of_plan_is_a_fault_at_stage_plan_at_its_arg() -> Result<()> {
    let both = join("both", json!(["rows/frame", "rows/frame"]), "x");
    let pipeline = checked(file(json!([both])))?;
    let why = "the left frame has no column `x`".to_owned();
    assert_eq!(
        fault_at(&pipeline, "both"),
        Some((Stage::Plan, Some("/on".to_owned()), why))
    );
    Ok(())
}

#[test]
fn a_frame_whose_columns_polars_cannot_tell_is_a_fault_at_stage_columns() -> Result<()> {
    let pipeline = checked(file(json!([
        keep("gone", "rows/frame", "x"),
        keep("number", "rows/frame", "n")
    ])))?;
    let (stage, why) = fault_at(&pipeline, "gone")
        .map(|(stage, _, why)| (stage, why))
        .unzip();
    assert_eq!(stage, Some(Stage::Columns));
    let missing = "Polars cannot tell its columns: not found: unable to find column \"x\"";
    assert!(why.is_some_and(|why| why.starts_with(missing)));
    let (_, why) = fault(&pipeline, "number").unzip();
    let boolean = "Polars cannot tell its columns: filter predicate must be of type `Boolean`";
    assert!(why.is_some_and(|why| why.starts_with(boolean)));
    Ok(())
}

#[test]
fn a_fault_of_the_columns_is_at_the_expression_that_reads_a_column_the_frame_lacks() -> Result<()> {
    let column = |name: &str| json!({ "Column": name });
    let equal =
        |name| json!({ "BinaryExpr": { "left": column("n"), "op": "Eq", "right": column(name) } });
    let gone = set(
        keep("gone", "rows/frame", "n"),
        "args",
        json!({ "predicates": [equal("n"), equal("x")] }),
    );
    let pipeline = checked(file(json!([gone])))?;
    let at = fault_at(&pipeline, "gone").and_then(|(_, at, _)| at);
    assert_eq!(at.as_deref(), Some("/predicates/1/BinaryExpr/right"));
    Ok(())
}

#[test]
fn a_panic_in_plan_is_a_fault_at_stage_panic() -> Result<()> {
    let panics = node("panics", "panics", json!(["rows/frame"]));
    let panics = set(panics, "args", json!({ "during": "plan" }));
    let pipeline = checked(file(json!([panics])))?;
    assert_eq!(
        fault(&pipeline, "panics"),
        Some((Stage::Panic, "plan broke".to_owned()))
    );
    Ok(())
}

#[test]
fn a_node_that_reads_a_faulty_node_is_faulty_and_names_the_first_such_read() -> Result<()> {
    let pipeline = checked(file(json!([
        node("gone", "nothing", json!([])),
        set(
            node("bad", "filter", json!(["rows/frame"])),
            "args",
            json!({ "predicates": [] })
        ),
        join("both", json!(["bad/frame", "gone/frame"]), "n"),
        keep("after", "both/frame", "n"),
        keep("lost", "rows/frame", "x"),
        node("later", "filter", json!(["lost/frame"])),
    ])))?;
    assert_eq!(
        fault(&pipeline, "both"),
        graph("reads 'bad/frame', which is faulty")
    );
    assert_eq!(
        fault(&pipeline, "after"),
        graph("reads 'both/frame', which is faulty")
    );
    assert_eq!(
        fault(&pipeline, "later"),
        graph("reads 'lost/frame', which is faulty")
    );
    Ok(())
}

#[test]
fn a_long_chain_is_checked_one_step_at_a_time() -> Result<()> {
    let chain: Vec<Value> = (1..5000)
        .map(|n| {
            node(
                &format!("f{n}"),
                "filter",
                json!([format!("f{}/frame", n - 1)]),
            )
        })
        .collect();
    let mut nodes = vec![set(
        node("f0", "rows", json!([])),
        "args",
        json!({ "columns": { "n": [1, 2, 3] } }),
    )];
    nodes.extend(chain);
    let pipeline = checked(json!({ "nodes": nodes }))?;
    assert_eq!(
        pipeline
            .faults()
            .count(),
        0
    );
    Ok(())
}
