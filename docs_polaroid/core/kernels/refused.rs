//! Each way a kernel's call is refused: a fault of the node's args, at the place of the call.

use polaroid_core::Stage;
use serde_json::{Result, json};

use super::{checked, keep, scale};
use crate::check::fault_at;

#[test]
fn a_call_of_a_function_that_no_plugin_has_says_whether_the_plugin_is_there() -> Result<()> {
    for (kernel, why) in [
        ("t.nope", "the plugin `t` has no function `nope`"),
        ("gone.sum", "no plugin `gone` with functions is found"),
    ] {
        let call = json!({ "$kernel": kernel, "inputs": [{ "Column": "n" }] });
        let pipeline = checked(json!({ "nodes": [keep("k", call)] }))?;
        let said = fault_at(&pipeline, "k").map(|(_, _, why)| why);
        assert_eq!(said.as_deref(), Some(why));
    }
    Ok(())
}

#[test]
fn each_way_a_kernel_call_is_refused_with_its_reason_at_its_place() -> Result<()> {
    let n = || json!({ "Column": "n" });
    let call = |kernel: &str| json!({ "$kernel": kernel, "inputs": [n()] });
    let at = json!({ "$kernel": "t.sum", "at": "/x" });
    let half = format!("{at} holds `$kernel`, and is no reference");
    let lenght =
        json!({ "$kernel": "t.scale", "inputs": [n()], "kwargs": { "factor": 2, "lenght": 4 } });
    let calls = [
        (
            json!({ "$kernel": "t.nope" }),
            "the plugin `t` has no function `nope`",
        ),
        (
            call("off.sum"),
            "`off.sum`: the plugin `off` is found and not loaded",
        ),
        (
            scale(json!(5), json!(2)),
            "`t.scale`: `column` is the number 5, where an expression is taken",
        ),
        (
            call("t.scale"),
            "`t.scale` takes `factor`, which is not given",
        ),
        (lenght, "`t.scale` takes no `lenght`"),
        (
            json!({ "$kernel": "t.scale", "inputs": [n()], "kwargs": 5 }),
            "`t.scale`: `kwargs` is the number 5, where an object is taken",
        ),
        (
            scale(n(), json!("two")),
            "`t.scale`: `factor` is the text \"two\", where a number is taken",
        ),
        (
            scale(n(), json!({ "$expr": "n" })),
            "`t.scale`: `n` is no number, which `factor` takes",
        ),
        (
            scale(n(), json!({ "$value": "gone" })),
            "`t.scale`: no value is called 'gone'",
        ),
        (
            scale(n(), json!({ "$arg": "x" })),
            "`t.scale`: `$x` is not given",
        ),
        (
            json!({ "$kernel": "t.picky", "kwargs": { "factor": 2 } }),
            "`t.picky`: `/factor`: is too big",
        ),
        (call("t.boom"), "`t.boom` panicked: boom"),
        (
            json!({ "Literal": call("t.sum") }),
            "`t.sum` is an expression, and a literal takes a value",
        ),
        (at, half.as_str()),
    ];
    for (call, why) in calls {
        let pipeline = checked(json!({
            "nodes": [keep("k", call)],
            "expressions": { "n": { "Column": "n" } },
        }))?;
        let at = Some("/predicates/0/BinaryExpr/left".to_owned());
        assert_eq!(
            fault_at(&pipeline, "k"),
            Some((Stage::Args, at, why.to_owned()))
        );
    }
    Ok(())
}

#[test]
fn each_input_of_a_kernel_is_given_and_none_more() -> Result<()> {
    let n = || json!({ "Column": "n" });
    let missing = "`t.sum` takes `column`, which is not given";
    let calls = [
        (json!({ "$kernel": "t.sum" }), missing),
        (json!({ "$kernel": "t.sum", "inputs": [] }), missing),
        (json!({ "$kernel": "t.sum", "inputs": [null] }), missing),
        (
            json!({ "$kernel": "t.sum", "inputs": [n(), n()] }),
            "`t.sum` takes 1 input, and 2 are given",
        ),
    ];
    for (call, why) in calls {
        let pipeline = checked(json!({ "nodes": [keep("k", call)] }))?;
        let at = Some("/predicates/0/BinaryExpr/left".to_owned());
        assert_eq!(
            fault_at(&pipeline, "k"),
            Some((Stage::Args, at, why.to_owned()))
        );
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
