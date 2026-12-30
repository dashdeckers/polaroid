//! `Filled`: a Polars options type given in part, the rest Python's defaults.

use std::path::Path;

use polaroid_builtins::{Filled, Python};
use polaroid_core::schema::field;
use polaroid_core::{Fault, Pointer, Stage};
use polars::prelude::*;
use schemars::generate::SchemaSettings;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{Result, registry};

/// Returns the fault of reading `options` as the args of a join, if there is one.
fn refused(options: Value) -> Option<Fault> {
    let args = json!({ "left_on": [], "right_on": [], "options": options });
    registry()
        .read("join", &args, Path::new(""))
        .err()
}

/// Returns `given` read as `Filled<T>`, and the options in it.
pub(super) fn filled<T: Python>(given: Value) -> serde_json::Result<T> {
    serde_json::from_value::<Filled<T>>(given).map(|filled| filled.0)
}

/// Returns a fault at stage `Args` about the arg at `at`.
pub(super) fn fault_at(
    at: &str,
    why: &str,
) -> Option<Fault> {
    Some(Fault {
        at: Some(at.into()),
        ..Fault::new(Stage::Args, why)
    })
}

#[test]
fn a_field_the_file_leaves_out_is_pythons_default() -> Result {
    let args: JoinArgs = filled(json!({ "how": "Left" }))?;
    assert_eq!(args, JoinArgs::new(JoinType::Left));
    Ok(())
}

#[test]
fn a_field_the_file_gives_reaches_the_value() -> Result {
    let args = json!({ "how": "Left", "build_side": "ForceRight" });
    let args: JoinArgs = filled(args)?;
    assert_eq!(args.build_side, Some(JoinBuildSide::ForceRight));
    let options = json!({ "descending": [true], "nulls_last": [true] });
    let descending = SortMultipleOptions::default()
        .with_order_descending(true)
        .with_nulls_last(true);
    assert_eq!(filled::<SortMultipleOptions>(options)?, descending);
    Ok(())
}

#[test]
fn an_object_given_in_part_is_filled_at_its_own_depth() -> Result {
    let options = json!({ "statistics": { "distinct_count": true } });
    let options: ParquetWriteOptions = filled(options)?;
    let statistics = StatisticsOptions {
        distinct_count: true,
        ..StatisticsOptions::default()
    };
    assert_eq!(options.statistics, statistics);
    Ok(())
}

#[test]
fn a_variant_given_in_place_of_another_replaces_it_whole() -> Result {
    // the default is `{ "Zstd": null }`: `{}` lays no key and keeps it, `Gzip` replaces it
    let gzip: ParquetWriteOptions = filled(json!({ "compression": { "Gzip": null } }))?;
    assert_eq!(gzip.compression, ParquetCompression::Gzip(None));
    let empty: ParquetWriteOptions = filled(json!({ "compression": {} }))?;
    assert_eq!(empty.compression, ParquetCompression::Zstd(None));
    Ok(())
}

#[test]
fn an_empty_object_chooses_no_variant() {
    let read = filled::<JoinArgs>(json!({ "how": {} }));
    let why = read
        .err()
        .map(|error| error.to_string());
    let refused = "`/how`: invalid value: map, expected map with a single key";
    assert_eq!(why.as_deref(), Some(refused));
}

#[test]
fn a_list_given_replaces_the_default_list_whole() -> Result {
    let options: SortMultipleOptions = filled(json!({ "descending": [true, false] }))?;
    assert_eq!(options.descending, [true, false]);
    Ok(())
}

#[test]
fn null_is_a_value_that_replaces_the_default_and_not_a_way_to_ask_for_it() {
    let options = json!({ "serialize_options": { "null": null } });
    let why = "`/serialize_options/null`: invalid type: null, expected a string";
    let read = filled::<CsvWriterOptions>(options).map_err(|error| error.to_string());
    assert_eq!(read, Err(why.to_owned()));
}

/// Options with a part that is off by default and a choice of shapes, for the tests below.
#[derive(Default, Serialize, Deserialize)]
struct Outer {
    inner: Option<Inner>,
    shape: Shape,
}

impl Python for Outer {}

/// The part of `Outer` that is off by default.
#[derive(Serialize, Deserialize)]
struct Inner {
    on: bool,
    size: u8,
}

/// A choice whose default has no fields, and whose other variant has two.
#[derive(Default, Serialize, Deserialize)]
enum Shape {
    #[default]
    Dot,
    Square {
        side: u8,
        filled: bool,
    },
}

#[test]
fn a_part_that_is_null_by_default_is_given_whole() {
    let read = filled::<Outer>(json!({ "inner": { "on": true } }));
    let why = read
        .err()
        .map(|error| error.to_string());
    assert_eq!(why.as_deref(), Some("`/inner`: missing field `size`"));
}

#[test]
fn a_variant_with_no_default_of_pythons_is_given_whole_with_all_its_fields() {
    let read = filled::<Outer>(json!({ "shape": { "Square": { "side": 2 } } }));
    let why = read
        .err()
        .map(|error| error.to_string());
    assert_eq!(
        why.as_deref(),
        Some("`/shape/Square`: missing field `filled`")
    );
}

#[test]
fn a_key_the_options_do_not_list_is_refused_at_its_place_at_any_depth() {
    let why = "there is no field `nope`";
    let options = json!({ "how": "Left", "nope": 1 });
    assert_eq!(refused(options), fault_at("/options/nope", why));
    let options = json!({ "how": { "AsOf": { "nope": 1 } } });
    assert_eq!(refused(options), fault_at("/options/how/AsOf/nope", why));
}

#[test]
fn a_value_of_the_wrong_kind_is_refused_with_serdes_reason_at_its_place_inside_the_options() {
    let why = "invalid type: string \"yes\", expected a boolean";
    assert_eq!(
        refused(json!({ "nulls_equal": "yes" })),
        fault_at("/options/nulls_equal", why)
    );
    // options of the wrong kind as a whole have no place inside to name
    let why = "invalid type: integer `5`, expected struct JoinArgs";
    assert_eq!(refused(json!(5)), fault_at("/options", why));
}

#[test]
fn the_schema_is_polars_own_with_pythons_defaults_and_no_field_required() -> Result {
    let registry = registry();
    let filled = registry
        .schema("join")
        .and_then(|schema| field(registry.defs(), schema, &Pointer::from("/options")))
        .ok_or("no schema")?;
    let generator = SchemaSettings::draft2020_12().into_generator();
    let own = generator
        .into_root_schema_for::<JoinArgs>()
        .to_value();
    let mut properties = filled["properties"].clone();
    for field in properties
        .as_object_mut()
        .into_iter()
        .flat_map(|fields| fields.values_mut())
        .filter_map(Value::as_object_mut)
    {
        field.remove("default");
    }
    assert_eq!(properties, own["properties"]);
    assert_eq!(filled["properties"]["how"]["default"], "Inner");
    assert!(own["required"].is_array());
    assert!(
        filled
            .get("required")
            .is_none()
    );
    Ok(())
}

#[test]
fn an_object_inside_the_options_shows_its_own_defaults_too_and_requires_none_of_its_fields()
-> Result {
    let registry = registry();
    let inner = |block: &str, at: &str| {
        registry
            .schema(block)
            .and_then(|schema| field(registry.defs(), schema, &Pointer::from(at)))
            .ok_or("no schema")
    };
    let csv = inner("write_csv", "/options/serialize_options")?;
    let parquet = inner("write_parquet", "/options/statistics")?;
    assert_eq!((csv.get("required"), parquet.get("required")), (None, None));
    assert_eq!(csv["properties"]["separator"]["default"], ",");
    assert_eq!(csv["properties"]["quote_style"]["default"], "Necessary");
    assert_eq!(parquet["properties"]["distinct_count"]["default"], false);
    Ok(())
}
