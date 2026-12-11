//! Python's defaults of the options: what a node gets for what it leaves out, and what the
//! schema shows.

use std::path::Path;

use polaroid_builtins::{Filled, Join, Python};
use polars::prelude::*;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::filled::filled;
use super::{Result, registry};

/// Returns `given` read as `Filled<T>`, written as JSON.
pub(super) fn filled_as_json<T: Python>(given: Value) -> Result<Value> {
    let filled: Filled<T> = serde_json::from_value(given)?;
    Ok(serde_json::to_value(filled.0)?)
}

/// Returns true when `{}` reads as `T::python()`, compared as JSON.
fn empty_is_python<T: Python>() -> Result<bool> {
    Ok(filled_as_json::<T>(json!({}))? == serde_json::to_value(T::python())?)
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
    assert!(empty_is_python::<ParquetOptions>()?);
    assert!(empty_is_python::<HiveOptions>()?);
    assert!(empty_is_python::<CsvParseOptions>()?);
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
            .read("join", &join, Path::new(""))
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
fn check_extension_of_csv_is_on_as_python_says_and_the_schema_shows_it() -> Result {
    let options: CsvWriterOptions = filled(json!({}))?;
    assert!(options.check_extension);
    let shown = shown::<CsvWriterOptions>()?;
    assert_eq!(shown.get("check_extension"), Some(&json!(true)));
    Ok(())
}

/// Returns the default the schema of `Filled<T>` shows for each field, refusing a field with none.
fn shown<T: Python + JsonSchema>() -> Result<Map<String, Value>> {
    let schema = SchemaSettings::draft2020_12()
        .into_generator()
        .into_root_schema_for::<Filled<T>>();
    let properties = schema
        .get("properties")
        .and_then(Value::as_object)
        .ok_or("no fields")?;
    let shown = properties
        .iter()
        .map(|(key, field)| {
            Some((
                key.clone(),
                field
                    .get("default")?
                    .clone(),
            ))
        })
        .collect::<Option<Map<String, Value>>>();
    Ok(shown.ok_or("a field shows no default")?)
}

/// Returns true when the defaults the schema of `Filled<T>` shows, read as a node's, are Python's.
fn shown_is_python<T: Python + JsonSchema>() -> Result<bool> {
    let read = filled_as_json::<T>(Value::Object(shown::<T>()?))?;
    Ok(read == serde_json::to_value(T::python())?)
}

#[test]
fn the_schema_shows_the_default_a_node_gets_for_every_options_type_used() -> Result {
    assert!(shown_is_python::<JoinArgs>()?);
    assert!(shown_is_python::<AsOfOptions>()?);
    assert!(shown_is_python::<UnionArgs>()?);
    assert!(shown_is_python::<HConcatOptions>()?);
    assert!(shown_is_python::<SortMultipleOptions>()?);
    assert!(shown_is_python::<DistinctOptionsDSL>()?);
    assert!(shown_is_python::<ParquetWriteOptions>()?);
    assert!(shown_is_python::<CsvWriterOptions>()?);
    assert!(shown_is_python::<ParquetOptions>()?);
    assert!(shown_is_python::<HiveOptions>()?);
    assert!(shown_is_python::<CsvParseOptions>()?);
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
