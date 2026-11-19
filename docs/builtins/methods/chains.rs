//! A chain of calls read back to its root, a new call at Python's defaults, and references in one.

use polaroid_builtins::{Method, Methods};
use polars::prelude::*;
use serde_json::{Value, json};

use super::{json_of, method};
use crate::Result;

/// Returns the value of the argument `name` of `method` in `node`.
fn argument<'a>(
    method: &Method,
    node: &'a Value,
    name: &str,
) -> Option<&'a Value> {
    let arg = method
        .inputs
        .iter()
        .chain(&method.options)
        .find(|arg| arg.name == name)?;
    node.pointer(arg.at.as_str())
}

#[test]
fn a_chain_reads_from_its_last_call_back_to_its_root() -> Result {
    let chain = json_of(
        col("names")
            .list()
            .drop_nulls()
            .list()
            .sort(SortOptions::default())
            .list()
            .contains(lit("x"), true)
            .not()
            .alias("found"),
    )?;
    let methods = Methods::default();
    let mut names = Vec::new();
    let mut node = &chain;
    while let Some(method) = methods.read(node) {
        names.push(method.name.as_str());
        let Some(receiver) = method
            .receiver
            .as_ref()
            .and_then(|at| node.pointer(at.as_str()))
        else {
            break;
        };
        node = receiver;
    }
    assert_eq!(
        names,
        [
            "alias",
            "not_",
            "contains",
            "sort",
            "drop_nulls",
            "col"
        ]
    );
    assert_eq!(*node, json!({ "Column": "names" }));
    let contains = method(&methods, "list", "contains")?;
    let found = chain
        .pointer("/Alias/0/Function/input/0")
        .ok_or("no call of contains")?;
    assert_eq!(argument(contains, found, "item"), Some(&json_of(lit("x"))?));
    assert_eq!(argument(contains, found, "nulls_equal"), Some(&json!(true)));
    Ok(())
}

/// Returns the column `x` of 3, 3, 3 and 6 through a new call of `name` in no namespace, as floats.
fn new_call(name: &str) -> Result<Vec<Option<f64>>> {
    let node = method(&Methods::default(), "", name)?.call(json!({ "Column": "x" }));
    let expr: Expr = serde_json::from_value(node)?;
    let rows = df!("x" => [3.0, 3.0, 3.0, 6.0])?
        .lazy()
        .select([expr.cast(DataType::Float64)])
        .collect()?;
    Ok(rows
        .column("x")?
        .f64()?
        .iter()
        .collect())
}

#[test]
fn a_new_call_starts_from_pythons_defaults() -> Result {
    assert_eq!(
        new_call("rank")?,
        [
            Some(2.0),
            Some(2.0),
            Some(2.0),
            Some(4.0)
        ]
    );
    assert_eq!(
        new_call("rolling_mean")?,
        [
            None,
            None,
            Some(3.0),
            Some(4.0)
        ]
    );
    let methods = Methods::default();
    let column = json!({ "Column": "x" });
    let called = |name: &str| -> Result<Expr> {
        let node = method(&methods, "list", name)?.call(column.clone());
        Ok(serde_json::from_value(node)?)
    };
    let rows = df!("x" => [Series::new("".into(), [1.0, 2.0, 3.0])])?
        .lazy()
        .select([
            called("std")?.alias("std"),
            called("shift")?.alias("shift"),
        ])
        .collect()?;
    assert_eq!(
        rows.column("std")?
            .f64()?
            .get(0),
        Some(1.0)
    );
    let shifted = rows
        .column("shift")?
        .list()?
        .get_as_series(0)
        .ok_or("no row")?;
    let shifted: Vec<Option<f64>> = shifted
        .f64()?
        .iter()
        .collect();
    assert_eq!(shifted, [None, Some(1.0), Some(2.0)]);
    Ok(())
}

#[test]
fn a_reference_is_no_method_and_may_stand_wherever_a_receiver_or_an_argument_does() -> Result {
    let methods = Methods::default();
    let hole = json!({ "$arg": "x" });
    assert_eq!(methods.read(&hole), None);
    let contains = method(&methods, "list", "contains")?;
    let mut node = contains.call(hole);
    let item = contains
        .inputs
        .first()
        .ok_or("no input")?;
    if let Some(slot) = node.pointer_mut(item.at.as_str()) {
        *slot = json!({ "$expr": "limit" });
    }
    let flag = contains
        .options
        .first()
        .ok_or("no option")?;
    if let Some(slot) = node.pointer_mut(flag.at.as_str()) {
        *slot = json!({ "$value": "flag" });
    }
    assert_eq!(methods.read(&node), Some(contains));
    Ok(())
}
