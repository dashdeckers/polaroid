//! A call of a method is the node Polars' Rust call builds, its arguments at their names.

use polaroid_builtins::Methods;
use polars::prelude::*;
use serde_json::json;

use super::calls::{filled, put};
use super::{json_of, method};
use crate::Result;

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
    let names = [
        "year",
        "month",
        "day",
        "hour",
        "minute",
        "second",
        "microsecond",
        "ambiguous",
    ];
    let [
        year,
        month,
        day,
        hour,
        minute,
        second,
        microsecond,
        ambiguous,
    ] = names.map(col);
    let replaced = col("receiver")
        .dt()
        .replace(
            year,
            month,
            day,
            hour,
            minute,
            second,
            microsecond,
            ambiguous,
        );
    let replace = method(&methods, "dt", "replace")?;
    let mut node = filled(replace);
    for input in &replace.inputs {
        put(&mut node, &input.at, json!({ "Column": input.name }));
    }
    assert_eq!(node, json_of(replaced)?);
    let kurtosis = method(&methods, "", "kurtosis")?;
    let mut node = filled(kurtosis);
    for option in &kurtosis.options {
        put(&mut node, &option.at, json!(option.name == "bias"));
    }
    assert_eq!(node, json_of(col("receiver").kurtosis(false, true))?);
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
