//! Several frames in one call: each block's `plan` once, and a refusal reaches its readers.

use serde_json::{Value, json};

use super::{Result, collected, rows};
use crate::blocks::calls;
use crate::check::{checked, node, set};

/// Returns a node `id` of `Counts` called `name` that reads `input`, and does as `then` says.
fn counts(
    id: &str,
    input: &str,
    name: &str,
    then: &str,
) -> Value {
    let counts = node(id, "counts", json!([input]));
    set(counts, "args", json!({ "name": name, "then": then }))
}

#[test]
fn a_node_above_several_frames_asked_at_once_is_planned_once() -> Result {
    let join = node("join", "join", json!(["a/left", "b/left"]));
    let pipeline = checked(json!({ "nodes": [
        rows("rows"),
        counts("top", "rows/frame", "top of a diamond", ""),
        counts("a", "top/left", "left of a diamond", ""),
        counts("b", "top/right", "right of a diamond", ""),
        set(join, "args", json!({ "on": "n" })),
    ] }))?;
    let asked = [
        "join/frame",
        "top/left",
        "top/right",
        "a/right",
    ];
    assert_eq!(collected(&pipeline, &asked), vec![Ok(vec![1, 2, 3]); 4]);
    // one call by `check` with no rows, and one by `plans` with all three
    for name in [
        "top of a diamond",
        "left of a diamond",
        "right of a diamond",
    ] {
        assert_eq!(calls(name), [0, 3], "{name}");
    }
    Ok(())
}

#[test]
fn a_refusal_or_a_panic_of_plan_is_the_fault_of_each_frame_that_reads_it() -> Result {
    let pipeline = checked(json!({ "nodes": [
        rows("rows"),
        counts("refuses", "rows/frame", "refuses when asked", "refuse"),
        counts("panics", "rows/frame", "panics when asked", "panic"),
        node("after", "filter", json!(["refuses/left"])),
    ] }))?;
    let asked = [
        "after/frame",
        "panics/left",
        "rows/frame",
    ];
    assert_eq!(
        collected(&pipeline, &asked),
        [
            Err("refuses: refused at the second call".to_owned()),
            Err("panics: panicked at the second call".to_owned()),
            Ok(vec![1, 2, 3]),
        ]
    );
    Ok(())
}
