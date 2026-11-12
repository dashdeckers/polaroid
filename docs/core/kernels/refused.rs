//! Each way a kernel's call is refused: a fault of the node's args, at the place of the call.

use polaroid_core::Stage;
use serde_json::{Result, json};

use super::{checked, keep, scale};
use crate::check::fault_at;

#[test]
fn each_way_a_kernel_call_is_refused_with_its_reason_at_its_place() -> Result<()> {
    let n = || json!({ "Column": "n" });
    let call = |kernel: &str| json!({ "$kernel": kernel, "inputs": [n()] });
    let at = json!({ "$kernel": "t.sum", "at": "/x" });
    let calls = [
        (
            json!({ "$kernel": "t.nope" }),
            "no kernel is called 't.nope'".to_owned(),
        ),
        (
            call("off.sum"),
            "`off.sum`: the plugin `off` is found and not loaded".to_owned(),
        ),
        (
            scale(json!(5), json!(2)),
            "`t.scale`: input 1 is the number 5, where an expression is taken".to_owned(),
        ),
        (
            call("t.scale"),
            "`t.scale` takes `factor`, which is not given".to_owned(),
        ),
        (
            json!({ "$kernel": "t.scale", "inputs": [n()], "kwargs": { "factor": 2, "lenght": 4 } }),
            "`t.scale` takes no `lenght`".to_owned(),
        ),
        (
            scale(n(), json!("two")),
            "`t.scale`: `factor` is the text \"two\", where a number is taken".to_owned(),
        ),
        (
            scale(n(), json!({ "$expr": "n" })),
            "`t.scale`: `n` is no number, which `factor` takes".to_owned(),
        ),
        (
            scale(n(), json!({ "$value": "gone" })),
            "`t.scale`: no value is called 'gone'".to_owned(),
        ),
        (
            scale(n(), json!({ "$arg": "x" })),
            "`t.scale`: `$x` is not given".to_owned(),
        ),
        (
            json!({ "$kernel": "t.picky", "kwargs": { "factor": 2 } }),
            "`t.picky`: `/factor`: is too big".to_owned(),
        ),
        (call("t.boom"), "`t.boom` panicked: boom".to_owned()),
        (
            json!({ "Literal": call("t.sum") }),
            "`t.sum` is an expression, and a literal takes a value".to_owned(),
        ),
        (
            at.clone(),
            format!("{at} holds `$kernel`, and is no reference"),
        ),
    ];
    for (call, why) in calls {
        let pipeline = checked(json!({
            "nodes": [keep("k", call)],
            "expressions": { "n": { "Column": "n" } },
        }))?;
        let at = Some("/predicates/0/BinaryExpr/left".to_owned());
        assert_eq!(fault_at(&pipeline, "k"), Some((Stage::Args, at, why)));
    }
    Ok(())
}

#[test]
fn a_call_whose_expression_cannot_be_written_as_json_is_refused() -> Result<()> {
    let opaque = json!({ "$kernel": "t.opaque", "inputs": [{ "Column": "n" }] });
    let pipeline = checked(json!({ "nodes": [keep("k", opaque)] }))?;
    let why = fault_at(&pipeline, "k")
        .map(|(_, _, why)| why)
        .unwrap_or_default();
    let written = "`t.opaque`: its expression cannot be written as JSON: ";
    assert!(why.starts_with(written), "{why}");
    Ok(())
}
