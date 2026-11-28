//! A file may not carry Polars' own plugin call, which names a library by its path.

use std::path::Path;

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

/// The library that the plugin calls of these tests name, which is not there.
const LIBRARY: &str = "/nowhere/libnothing.so";

/// Returns a table whose one kernel, `t.library`, makes Polars' own plugin call on the column `n`.
fn library() -> Kernels {
    let makes = |_: &[Expr], _: &Value| {
        Expr::deserialize(plugin(json!({ "Column": "n" }))).map_err(|e| Refusal::of(e.to_string()))
    };
    let none = json!({ "type": "object", "properties": {}, "additionalProperties": false });
    Kernels::new([kernel(
        "t.library",
        &none,
        makes,
    )])
}

/// Returns Polars' own plugin call on `input`, of a library that is not there.
fn plugin(input: Value) -> Value {
    json!({ "Function": {
        "input": [input],
        "function": { "FfiPlugin": {
            "flags": { "check_lengths": true, "flags": "ROW_SEPARABLE | LENGTH_PRESERVING" },
            "lib": LIBRARY,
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
fn the_call_is_refused_in_a_default_of_a_group_used_or_not() -> Result<()> {
    let group = json!({ "defaults": { "x": plugin(json!({ "Column": "n" })) }, "nodes": [] });
    assert_eq!(
        refused(json!({ "nodes": [], "groups": { "g": group } }))?,
        [WHY]
    );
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
    let call = json!({ "$kernel": "t.library" });
    let file = document(json!({ "nodes": [node("a", "scan", json!([])), keep(call)] }))?;
    let pipeline = check(&file, &registry(), &library(), Path::new(""));
    let found = fault_at(&pipeline, "keep").map(|(stage, _, why)| (stage, why.contains(LIBRARY)));
    assert_eq!(found, Some((Stage::Columns, true)));
    Ok(())
}

#[test]
fn a_value_that_holds_a_kernel_call_gives_only_the_call_of_the_table_whole_or_in_parts()
-> Result<()> {
    let function = |function: Value| json!({ "Function": { "input": [{ "Column": "n" }], "function": function } });
    let checked = |predicate: Value| -> Result<_> {
        let file = json!({
            "nodes": [node("a", "scan", json!([])), keep(predicate)],
            "values": { "v": { "$kernel": "t.library" } },
        });
        Ok(check(
            &document(file)?,
            &registry(),
            &library(),
            Path::new(""),
        ))
    };
    let at = |at: &str| json!({ "$value": "v", "at": at });
    let whole = checked(function(at("/Function/function")))?;
    let found = fault_at(&whole, "keep").map(|(stage, _, why)| (stage, why.contains(LIBRARY)));
    assert_eq!(found, Some((Stage::Columns, true)));
    let mut parts = at("/Function/function/FfiPlugin");
    parts["part"] = json!("values");
    let parts = checked(function(parts))?;
    let found = fault_at(&parts, "keep").map(|(stage, _, why)| (stage, why.contains(LIBRARY)));
    assert_eq!(found, Some((Stage::Args, false)));
    let rebuilt = function(json!({ "FfiPlugin": at("/Function/function/FfiPlugin") }));
    assert_eq!(faults(&checked(rebuilt)?), [WHY]);
    Ok(())
}
