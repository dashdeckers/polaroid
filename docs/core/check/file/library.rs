//! A file may not carry Polars' own plugin call, which names a library by its path.

use polaroid_core::kernels::kernel;
use polaroid_core::{Kernels, Refusal, Stage, check};
use polars::prelude::Expr;
use serde::Deserialize;
use serde_json::{Result, Value, json};

use super::refused;
use crate::blocks::registry;
use crate::check::{checked, document, fault_at, faults, node, set};
use crate::kernels::{self, scale};

/// The reason a file that carries Polars' own plugin call is refused.
const WHY: &str = "the file calls a library by its path with `FfiPlugin`, and a file may load none";

/// Returns Polars' own plugin call on `input`, of a library that is not there.
fn plugin(input: Value) -> Value {
    json!({ "Function": {
        "input": [input],
        "function": { "FfiPlugin": {
            "flags": { "check_lengths": true, "flags": "ROW_SEPARABLE | LENGTH_PRESERVING" },
            "lib": "/nowhere/libnothing.so",
            "symbol": "nothing",
            "kwargs": [],
        } },
    } })
}

/// Returns a filter `keep` that reads `a/frame` and keeps the rows for which `predicate` is true.
fn keep(predicate: Value) -> Value {
    let keep = node("keep", "filter", json!(["a/frame"]));
    set(keep, "args", json!({ "predicates": [predicate] }))
}

#[test]
fn a_file_that_names_a_library_by_its_path_is_refused_before_polars_sees_it() -> Result<()> {
    let call = plugin(json!({ "Column": "n" }));
    let pipeline = checked(json!({ "nodes": [node("a", "scan", json!([])), keep(call)] }))?;
    assert_eq!(faults(&pipeline), [WHY]);
    assert_eq!(pipeline.order(), []);
    Ok(())
}

#[test]
fn the_call_is_refused_in_every_place_a_file_can_carry_an_expression() -> Result<()> {
    let call = || plugin(json!({ "Column": "n" }));
    let n = || json!({ "Column": "n" });
    let hole = || json!({ "Alias": [{ "$arg": "x" }, "y"] });
    let gives = |block, x| set(node("u", block, json!([])), "with", json!({ "x": x }));
    let files = [
        // a node's args, at any depth, and its `enabled`
        json!({ "nodes": [keep(call())] }),
        json!({ "nodes": [keep(json!({ "Alias": [call(), "p"] }))] }),
        json!({ "nodes": [set(keep(n()), "enabled", call())] }),
        // what a call gives a function, and the body of a function
        json!({
            "nodes": [keep(json!({ "$expr": "f", "with": { "x": call() } }))],
            "expressions": { "f": hole() },
        }),
        json!({ "nodes": [], "expressions": { "f": plugin(json!({ "$arg": "x" })) } }),
        // a named expression and a named value, used or not
        json!({ "nodes": [], "expressions": { "p": call() } }),
        json!({ "nodes": [], "values": { "v": [call()] } }),
        // a group's node, what a use gives a group, and both in a group used in a group
        json!({ "nodes": [], "groups": { "g": { "nodes": [keep(call())] } } }),
        json!({ "nodes": [gives("g", call())], "groups": { "g": { "nodes": [keep(hole())] } } }),
        json!({ "nodes": [gives("outer", n())], "groups": {
            "outer": { "nodes": [gives("inner", call())] },
            "inner": { "nodes": [set(keep(n()), "enabled", call())] },
        } }),
    ];
    for file in files {
        assert_eq!(faults(&checked(file.clone())?), [WHY], "{file}");
    }
    Ok(())
}

#[test]
fn the_ui_may_carry_the_call_since_the_core_never_reads_it() -> Result<()> {
    let call = plugin(json!({ "Column": "n" }));
    let ui = set(node("a", "scan", json!([])), "ui", call.clone());
    assert_eq!(
        refused(json!({ "nodes": [ui], "ui": call }))?,
        Vec::<String>::new()
    );
    Ok(())
}

#[test]
fn a_kernel_call_cannot_carry_the_call_in_and_what_it_makes_is_not_refused() -> Result<()> {
    let carried = scale(plugin(json!({ "Column": "n" })), json!(2));
    let pipeline = kernels::checked(json!({ "nodes": [kernels::keep("k", carried)] }))?;
    assert_eq!(faults(&pipeline), [WHY]);
    let makes = |_: &[Expr], _: &Value| {
        Expr::deserialize(plugin(json!({ "Column": "n" }))).map_err(|e| Refusal::of(e.to_string()))
    };
    let none = json!({ "type": "object", "properties": {}, "additionalProperties": false });
    let table = Kernels::new([kernel(
        "t.library",
        &none,
        makes,
    )]);
    let call = json!({ "$kernel": "t.library" });
    let file = document(json!({ "nodes": [node("a", "scan", json!([])), keep(call)] }))?;
    let pipeline = check(&file, &registry(), &table);
    let found = fault_at(&pipeline, "keep").map(|(stage, _, why)| (stage, why.contains("dlopen")));
    assert_eq!(found, Some((Stage::Columns, true)));
    Ok(())
}
