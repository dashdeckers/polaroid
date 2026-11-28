//! A key that the schema of a block's args does not list, refused at its place.

use std::path::Path;

use serde_json::json;

use super::read::{fault_at, more};
use super::refused;
use crate::blocks::registry;

#[test]
fn a_key_that_the_schema_does_not_list_is_refused_at_its_place() {
    let registry = registry();
    let column = json!({ "Column": "n" });
    let deep = json!({ "BinaryExpr": {
        "left": column, "op": "Gt", "right": column, "middle": column,
    } });
    let args = json!({ "predicates": [column, deep] });
    let why = "there is no field `middle`";
    assert_eq!(
        refused(&registry, "filter", args),
        fault_at("/predicates/1/BinaryExpr/middle", why)
    );
    let args = json!({ "predicates": [column], "nope": 1 });
    assert_eq!(
        refused(&registry, "filter", args),
        fault_at("/nope", "there is no field `nope`")
    );
}

#[test]
fn a_key_that_the_schema_does_not_list_is_refused_inside_an_entry_of_a_map() {
    let args = json!({ "by": { "low": { "lo": 0, "hi": 3 }, "high": { "lo": 7, "top": 9 } } });
    let why = "there is no field `top`";
    assert_eq!(
        refused(&more(), "bands", args),
        fault_at("/by/high/top", why)
    );
}

#[test]
fn a_key_under_a_serde_alias_is_refused_too() {
    let more = more();
    assert!(
        more.read("limit", &json!({ "n": 3 }), Path::new(""))
            .is_ok()
    );
    let why = "there is no field `count`";
    assert_eq!(
        refused(&more, "limit", json!({ "count": 3 })),
        fault_at("/count", why)
    );
}

#[test]
fn a_schema_that_takes_any_other_key_refuses_none() {
    let args = json!({ "columns": { "n": [1, 2], "anything": [3, 4] } });
    assert!(
        registry()
            .read("rows", &args, Path::new(""))
            .is_ok()
    );
}

#[test]
fn an_unknown_key_is_refused_before_a_value_of_the_wrong_kind_beside_it() {
    let args = json!({ "n": "three", "m": 1 });
    assert_eq!(
        refused(&more(), "limit", args),
        fault_at("/m", "there is no field `m`")
    );
}
