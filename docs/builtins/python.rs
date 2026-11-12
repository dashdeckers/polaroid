//! Python's defaults of the options, and a table of them beside Rust's own for an upgrade.

use polaroid_builtins::{Filled, Join, Python};
use polars::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use super::filled::filled;
use super::{Result, registry};

/// Returns `given` read as `Filled<T>`, written as JSON.
pub(super) fn written<T: Python>(given: Value) -> Result<Value> {
    let filled: Filled<T> = serde_json::from_value(given)?;
    Ok(serde_json::to_value(filled.0)?)
}

/// Returns true when `{}` reads as `T::python()`, compared as JSON.
fn empty_is_python<T: Python>() -> Result<bool> {
    Ok(written::<T>(json!({}))? == serde_json::to_value(T::python())?)
}

#[test]
fn nothing_given_is_pythons_default_for_every_options_type_used() -> Result {
    assert!(empty_is_python::<JoinArgs>()?);
    assert!(empty_is_python::<AsOfOptions>()?);
    assert!(empty_is_python::<UnionArgs>()?);
    assert!(empty_is_python::<HConcatOptions>()?);
    assert!(empty_is_python::<SortMultipleOptions>()?);
    assert!(empty_is_python::<DistinctOptionsDSL>()?);
    assert!(empty_is_python::<ParquetWriteOptions>()?);
    assert!(empty_is_python::<CsvWriterOptions>()?);
    Ok(())
}

/// Args that take as-of options as every built-in block takes its options, for the test below.
#[derive(Deserialize)]
struct AsOfArgs {
    #[serde(default)]
    options: Filled<AsOfOptions>,
}

#[test]
fn a_node_may_leave_out_the_whole_options_and_gets_pythons_defaults() -> Result {
    let join = json!({ "left_on": [], "right_on": [] });
    assert_eq!(
        registry()
            .read("join", &join)
            .err(),
        None
    );
    let join: Join = serde_json::from_value(join)?;
    assert_eq!(join.options.0, JoinArgs::python());
    let asof: AsOfArgs = serde_json::from_value(json!({}))?;
    assert_eq!(asof.options.0, AsOfOptions::python());
    Ok(())
}

#[test]
fn check_extension_of_csv_is_on_as_python_says() -> Result {
    let options: CsvWriterOptions = filled(json!({}))?;
    assert!(options.check_extension);
    Ok(())
}

#[test]
fn an_asof_join_given_in_part_is_filled_with_pythons_asof_defaults() -> Result {
    let forward = json!({ "how": { "AsOf": { "strategy": "Forward" } } });
    let args: JoinArgs = filled(forward)?;
    let python = AsOfOptions {
        strategy: AsofStrategy::Forward,
        ..AsOfOptions::python()
    };
    assert_eq!(args.how, JoinType::AsOf(Box::new(python)));
    Ok(())
}

#[test]
fn a_variant_given_over_its_default_replaces_only_the_fields_it_gives() -> Result {
    let args: JoinArgs = filled(json!({ "how": { "AsOf": { "allow_eq": false } } }))?;
    let JoinType::AsOf(options) = args.how else {
        return Err("no as-of join".into());
    };
    assert!(!options.allow_eq);
    assert!(options.check_sortedness);
    Ok(())
}
