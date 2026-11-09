//! The order of precedence: a node has the first of its faults, whatever step finds it.

use serde_json::{Result, json};

use super::{checked, faults, node, set};

#[test]
fn a_node_has_the_first_of_its_faults_by_the_order_of_precedence() -> Result<()> {
    let many = json!(["gone/frame", "gone/frame"]);
    let pipeline = checked(json!({ "nodes": [
        // unfolding comes before the node alone
        node("both", "nothing", json!(["x/y/frame"])),
        // the node alone comes before the graph: its block, its args, then its target
        node("x", "nothing", json!(["y/frame"])),
        node("y", "filter", json!(["x/frame"])),
        set(node("bad", "filter", many.clone()), "args", json!({ "predicates": [] })),
        set(node("up", "save_csv", many), "args", json!({ "path": "../x" })),
        // in the graph, a loop comes first, then too many wires
        node("p", "filter", json!(["q/frame", "q/frame"])),
        node("q", "filter", json!(["p/frame"])),
        node("many", "filter", json!(["gone/frame", "gone/frame"])),
        // then what reads a faulty node, and last what planning finds
        node("after", "filter", json!(["bad/frame"])),
        set(node("one", "rows", json!([])), "args", json!({ "columns": { "n": [1] } })),
        set(node("twice", "join", json!(["one/frame", "one/frame"])), "args", json!({ "on": "x" })),
        node("late", "filter", json!(["twice/frame"])),
    ] }))?;
    assert_eq!(
        faults(&pipeline),
        [
            "both: reads 'x/y/frame', and there is no node 'x/y'",
            "bad, at /predicates: a filter needs a predicate",
            "up: the target `../x` has a `..`, and must be a relative path in the output directory",
            "many: `filter` takes 1 input, and 2 are given",
            "after: reads 'bad/frame', which is faulty",
            "twice, at /on: the left frame has no column `x`",
            "late: reads 'twice/frame', which was refused",
            "x: no block or group is called `nothing`",
            "y: `y` is on a loop",
            "p: `p` is on a loop",
            "q: `q` is on a loop",
        ]
    );
    Ok(())
}
