//! Characters: a text of one ASCII character in a file, where Polars keeps a byte.

use std::path::Path;

use polaroid_builtins::{Filled, Python};
use polaroid_core::Pointer;
use polaroid_core::schema::field;
use polars::prelude::*;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::filled::{fault_at, filled};
use super::{Result, registry};

#[test]
fn a_character_is_written_as_a_text_of_one_ascii_character_and_read_as_polars_byte() -> Result {
    let characters = json!({ "separator": ";", "quote_char": "'" });
    let options: CsvWriterOptions = filled(json!({ "serialize_options": characters }))?;
    let read = &options.serialize_options;
    assert_eq!((read.separator, read.quote_char), (b';', b'\''));
    Ok(())
}

#[test]
fn a_character_written_as_a_number_or_as_any_other_text_is_refused() {
    let refused = |separator: Value| {
        let options = json!({ "serialize_options": { "separator": separator } });
        registry()
            .read(
                "write_csv",
                &json!({ "path": "cars.csv", "options": options }),
                Path::new(""),
            )
            .err()
    };
    let why = |given: &str| {
        let example = "write one ASCII character as text, such as \";\" or \"\\t\"";
        fault_at(
            "/options/serialize_options/separator",
            &format!("{example}, not {given}"),
        )
    };
    assert_eq!(refused(json!(59)), why("59"));
    assert_eq!(refused(json!("é")), why("\"é\""));
    assert_eq!(refused(json!(";;")), why("\";;\""));
    assert_eq!(refused(json!("")), why("\"\""));
    assert_eq!(refused(json!(null)), why("null"));
}

#[test]
fn a_number_at_a_character_of_scan_csv_is_refused_also_in_a_comments_single() {
    let refused = |options: Value| {
        registry()
            .read(
                "scan_csv",
                &json!({ "path": "eu.csv", "options": options }),
                Path::new(""),
            )
            .err()
    };
    let why = |place: &str, given: &str| {
        let example = "write one ASCII character as text, such as \";\" or \"\\t\"";
        fault_at(
            &format!("/options{place}"),
            &format!("{example}, not {given}"),
        )
    };
    let single = json!({ "comment_prefix": { "Single": 35 } });
    assert_eq!(refused(json!({ "separator": 59 })), why("/separator", "59"));
    assert_eq!(refused(single), why("/comment_prefix/Single", "35"));
}

#[test]
fn the_schema_shows_a_text_of_one_ascii_character_where_a_character_is_written() {
    let registry = registry();
    let at = |pointer: &str| {
        registry
            .schema("write_csv")
            .and_then(|schema| field(registry.defs(), schema, &Pointer::from(pointer)))
    };
    let polars = |field: &str| {
        registry
            .defs()
            .pointer(&format!("/SerializeOptions/properties/{field}"))
    };
    // a text with Polars' description of the field, and Polars' own schema everywhere else, each
    // with its default
    let text = |field: &str, default: &str| {
        let description = polars(field).and_then(|own| own.get("description"));
        json!({
            "type": "string",
            "pattern": r"^([\x00-\x7F]|\\[tnr])$",
            "description": description,
            "default": default,
        })
    };
    assert_eq!(
        at("/options/serialize_options/separator"),
        Some(&text("separator", ","))
    );
    assert_eq!(
        at("/options/serialize_options/quote_char"),
        Some(&text("quote_char", "\""))
    );
    let mut null = polars("null")
        .cloned()
        .unwrap_or_default();
    null["default"] = json!("");
    assert_eq!(at("/options/serialize_options/null"), Some(&null));
}

#[test]
fn a_tab_and_the_ends_of_a_line_are_written_as_their_escapes() -> Result {
    let read = |text: &str| -> Result<u8> {
        let options: CsvParseOptions = filled(json!({ "separator": text }))?;
        Ok(options.separator)
    };
    for (escape, byte) in [
        (r"\t", b'\t'),
        (r"\n", b'\n'),
        (r"\r", b'\r'),
    ] {
        assert_eq!(read(escape)?, byte);
        // the character itself is read too, and a backslash alone is one
        assert_eq!(read(&char::from(byte).to_string())?, byte);
    }
    assert_eq!(read(r"\")?, b'\\');
    let registry = registry();
    let shown = registry
        .schema("scan_csv")
        .and_then(|schema| field(registry.defs(), schema, &Pointer::from("/options/eol_char")))
        .and_then(|found| found.get("default"));
    assert_eq!(shown, Some(&json!(r"\n")));
    Ok(())
}

#[test]
fn a_character_where_polars_reads_null_may_be_null_and_the_schema_shows_it() -> Result {
    let options: CsvParseOptions = filled(json!({ "quote_char": null }))?;
    assert_eq!(options.quote_char, None);
    let registry = registry();
    let at = |pointer: &str| {
        registry
            .schema("scan_csv")
            .and_then(|schema| field(registry.defs(), schema, &Pointer::from(pointer)))
            .and_then(|found| found.get("type"))
    };
    assert_eq!(at("/options/quote_char"), Some(&json!(["string", "null"])));
    assert_eq!(at("/options/separator"), Some(&json!("string")));
    assert_eq!(at("/options/comment_prefix/Single"), Some(&json!("string")));
    Ok(())
}

/// Options whose character is named at a place they do not have.
#[derive(Default, Serialize, Deserialize, JsonSchema)]
struct Misspelt {
    separator: u8,
}

impl Python for Misspelt {
    fn characters() -> &'static [&'static str] {
        &["/seperator"]
    }
}

/// Returns each place `T` names as a character where its schema shows no one-character text.
fn unshown<T: Python + JsonSchema>() -> Vec<&'static str> {
    let schema = SchemaSettings::draft2020_12()
        .into_generator()
        .into_root_schema_for::<Filled<T>>();
    let schema = schema.as_value();
    let text = json!(r"^([\x00-\x7F]|\\[tnr])$");
    T::characters()
        .iter()
        .filter(|place| {
            field(&schema["$defs"], schema, &Pointer::from(**place))
                .and_then(|found| found.get("pattern"))
                != Some(&text)
        })
        .copied()
        .collect()
}

#[test]
fn every_place_an_options_type_names_as_a_character_is_a_text_in_its_schema() {
    let none = Vec::<&str>::new();
    assert_eq!(unshown::<CsvWriterOptions>(), none);
    assert_eq!(unshown::<ParquetWriteOptions>(), none);
    assert_eq!(unshown::<JoinArgs>(), none);
    assert_eq!(unshown::<AsOfOptions>(), none);
    assert_eq!(unshown::<UnionArgs>(), none);
    assert_eq!(unshown::<HConcatOptions>(), none);
    assert_eq!(unshown::<SortMultipleOptions>(), none);
    assert_eq!(unshown::<DistinctOptionsDSL>(), none);
    assert_eq!(unshown::<CsvParseOptions>(), none);
    assert_eq!(unshown::<ParquetOptions>(), none);
    assert_eq!(unshown::<HiveOptions>(), none);
    // a place misspelt in `characters` is found here, since the schema cannot say so itself
    assert_eq!(unshown::<Misspelt>(), ["/seperator"]);
}

/// Options with a type that names itself through `anyOf`, at whose place no character is.
#[derive(Default, Serialize, Deserialize, JsonSchema)]
struct Looped {
    x: Option<Again>,
}

/// A type that is a number or itself again, which serde reads by trying each.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
enum Again {
    Leaf(u8),
    More(Box<Again>),
}

impl Python for Looped {
    fn characters() -> &'static [&'static str] {
        &["/x/missing"]
    }
}

#[test]
fn a_place_below_a_type_that_names_itself_is_looked_for_once_and_not_found() {
    assert_eq!(unshown::<Looped>(), ["/x/missing"]);
}

/// Returns the places of `T`'s characters where Polars reads `null`, tried on Python's defaults.
fn read_as_null<T: Python>() -> Result<Vec<&'static str>> {
    let python = serde_json::to_value(T::python())?;
    Ok(T::characters()
        .iter()
        .filter(|place| {
            let mut tried = python.clone();
            tried
                .pointer_mut(place)
                .map(|found| *found = Value::Null)
                .is_some()
                && serde_json::from_value::<T>(tried).is_ok()
        })
        .copied()
        .collect())
}

#[test]
fn the_declared_nulls_are_where_polars_reads_null_for_every_options_type() -> Result {
    assert_eq!(
        read_as_null::<CsvWriterOptions>()?,
        CsvWriterOptions::nulls()
    );
    assert_eq!(
        read_as_null::<ParquetWriteOptions>()?,
        ParquetWriteOptions::nulls()
    );
    assert_eq!(read_as_null::<JoinArgs>()?, JoinArgs::nulls());
    assert_eq!(read_as_null::<AsOfOptions>()?, AsOfOptions::nulls());
    assert_eq!(read_as_null::<UnionArgs>()?, UnionArgs::nulls());
    assert_eq!(read_as_null::<HConcatOptions>()?, HConcatOptions::nulls());
    assert_eq!(
        read_as_null::<SortMultipleOptions>()?,
        SortMultipleOptions::nulls()
    );
    assert_eq!(
        read_as_null::<DistinctOptionsDSL>()?,
        DistinctOptionsDSL::nulls()
    );
    assert_eq!(read_as_null::<CsvParseOptions>()?, CsvParseOptions::nulls());
    assert_eq!(read_as_null::<ParquetOptions>()?, ParquetOptions::nulls());
    assert_eq!(read_as_null::<HiveOptions>()?, HiveOptions::nulls());
    assert_eq!(CsvParseOptions::nulls(), ["/quote_char"]);
    Ok(())
}
