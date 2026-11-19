//! Calls of methods: each node is what Polars builds and reads back, and one method reads it.

use polaroid_builtins::{Method, Methods};
use polars::prelude::*;
use serde_json::{Value, json};

use super::{json_of, label, method};
use crate::Result;

/// Returns the node of `method` on a column `receiver`, each input a column of its name.
pub(super) fn filled(method: &Method) -> Value {
    let mut node = method.call(json!({ "Column": "receiver" }));
    for input in method
        .inputs
        .iter()
        .filter(|input| !input.is_optional)
    {
        let column = json!({ "Column": input.name });
        if let Some(slot) = node.pointer_mut(input.at.as_str()) {
            match input.is_variadic {
                true => *slot = json!([column]),
                false if slot.is_null() => *slot = column,
                false => {}
            }
        }
    }
    node
}

#[test]
fn every_method_makes_a_node_that_polars_reads_back_unchanged_and_no_other_method_reads() {
    let methods = Methods::default();
    let mut problems = Vec::new();
    for method in methods.all() {
        let node = filled(method);
        let back = serde_json::from_value::<Expr>(node.clone())
            .map_err(|e| e.to_string())
            .and_then(|expr| serde_json::to_value(expr).map_err(|e| e.to_string()));
        match back {
            Ok(back) if back == node => {}
            Ok(back) => problems.push(format!("{}: Polars gives back {back}", label(method))),
            Err(e) => problems.push(format!("{}: {e}", label(method))),
        }
        let readers: Vec<String> = methods
            .all()
            .filter(|other| other.reads(&node))
            .map(label)
            .collect();
        if readers != [label(method)] {
            problems.push(format!("{}: read by {readers:?}", label(method)));
        }
    }
    assert_eq!(problems, Vec::<String>::new());
}

#[test]
fn a_node_taken_apart_at_its_methods_pointers_and_put_back_together_is_the_same_node() {
    for method in Methods::default().all() {
        let node = filled(method);
        let receiver = method
            .receiver
            .as_ref()
            .and_then(|at| node.pointer(at.as_str()))
            .cloned()
            .unwrap_or_default();
        let mut again = method.call(receiver);
        for arg in method
            .inputs
            .iter()
            .chain(&method.options)
            .filter(|arg| !arg.is_optional)
        {
            let value = node
                .pointer(arg.at.as_str())
                .cloned();
            if let (Some(slot), Some(value)) = (again.pointer_mut(arg.at.as_str()), value) {
                *slot = value;
            }
        }
        assert_eq!(again, node, "{}", label(method));
    }
}

#[test]
fn a_call_is_the_node_polars_builds() -> Result {
    let methods = Methods::default();
    let pattern = col("receiver")
        .str()
        .contains(col("pattern"), true);
    assert_eq!(
        filled(method(&methods, "str", "contains")?),
        json_of(pattern)?
    );
    let cast = col("receiver").strict_cast(DataType::String);
    assert_eq!(filled(method(&methods, "", "cast")?), json_of(cast)?);
    let add = col("receiver") + col("other");
    assert_eq!(filled(method(&methods, "", "add")?), json_of(add)?);
    let coalesced = method(&methods, "", "coalesce")?;
    assert_eq!(filled(coalesced), json_of(coalesce(&[col("exprs")]))?);
    let clip_min = method(&methods, "", "clip_min")?;
    assert!(clip_min.reads(&json_of(col("a").clip_min(lit(0)))?));
    assert!(!clip_min.reads(&json_of(col("a").clip_max(lit(0)))?));
    assert!(
        clip_min
            .options
            .is_empty()
    );
    let contains = filled(method(&methods, "list", "contains")?);
    let built = col("receiver")
        .list()
        .contains(col("item"), true);
    assert_eq!(contains, json_of(built)?);
    let concat = method(&methods, "", "concat_list")?;
    assert_eq!(concat.receiver, None);
    assert_eq!(filled(concat), json_of(concat_list([col("exprs")])?)?);
    let sample_n = method(&methods, "list", "sample_n")?;
    let by_count = json_of(
        col("a")
            .list()
            .sample_n(lit(2), false, None, None),
    )?;
    let by_fraction = json_of(
        col("a")
            .list()
            .sample_fraction(lit(0.5), false, None, None),
    )?;
    assert!(sample_n.reads(&by_count) && !sample_n.reads(&by_fraction));
    let get = method(&methods, "list", "get")?;
    let names: Vec<&str> = get
        .options
        .iter()
        .map(|option| option.name.as_str())
        .collect();
    assert_eq!(names, ["null_on_oob"]);
    Ok(())
}

#[test]
fn an_input_that_may_be_left_out_is_read_given_or_not() -> Result {
    let methods = Methods::default();
    let replace = method(&methods, "", "replace_strict")?;
    let bare = col("a").replace_strict(lit(1), lit(2), None, None::<DataType>);
    let given = col("a").replace_strict(lit(1), lit(2), Some(lit(0)), None::<DataType>);
    assert!(replace.reads(&json_of(bare)?) && replace.reads(&json_of(given)?));
    let default = replace
        .inputs
        .last()
        .ok_or("no inputs")?;
    assert!(default.is_optional);
    assert_eq!(default.at.as_str(), "/Function/input/3");
    let inputs = json!([{ "Column": "receiver" }, { "Column": "old" }, { "Column": "new" }]);
    assert_eq!(filled(replace)["Function"]["input"], inputs);
    Ok(())
}
