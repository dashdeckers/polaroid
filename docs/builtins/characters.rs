//! Characters: a text of one ASCII character in a file, where Polars keeps a byte.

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
            )
            .err()
    };
    let why = |given: &str| {
        let such = "write one ASCII character as text, such as \";\"";
        fault_at(
            "/options",
            &format!("`/serialize_options/separator`: {such}, not {given}"),
        )
    };
    assert_eq!(refused(json!(59)), why("59"));
    assert_eq!(refused(json!("é")), why("\"é\""));
    assert_eq!(refused(json!(";;")), why("\";;\""));
    assert_eq!(refused(json!("")), why("\"\""));
}

#[test]
fn the_schema_shows_a_text_of_one_ascii_character_where_a_character_is_written() {
    let registry = registry();
    let at = |pointer: &str| {
        registry
            .schema("write_csv")
            .and_then(|schema| field(registry.defs(), schema, &Pointer::from(pointer)))
    };
    let text = json!({ "type": "string", "pattern": "^[\\x00-\\x7F]$" });
    assert_eq!(at("/options/serialize_options/separator"), Some(&text));
    assert_eq!(at("/options/serialize_options/quote_char"), Some(&text));
    // everywhere else the schema is Polars' own
    let own = registry
        .defs()
        .pointer("/SerializeOptions/properties/null");
    assert_eq!(at("/options/serialize_options/null"), own);
}

/// Options with a character that may be null, as the quote of a CSV file that Polars reads.
#[derive(Default, Serialize, Deserialize, JsonSchema)]
struct Quoted {
    quote: Option<u8>,
}

impl Python for Quoted {
    fn characters() -> &'static [&'static str] {
        &["/quote"]
    }
}

#[test]
fn a_character_that_may_be_null_takes_null_and_its_schema_says_so() -> Result {
    assert_eq!(filled::<Quoted>(json!({ "quote": null }))?.quote, None);
    assert_eq!(
        filled::<Quoted>(json!({ "quote": "'" }))?.quote,
        Some(b'\'')
    );
    let schema = SchemaSettings::draft2020_12()
        .into_generator()
        .into_root_schema_for::<Filled<Quoted>>();
    let text = json!({ "type": ["string", "null"], "pattern": "^[\\x00-\\x7F]$" });
    assert_eq!(schema.pointer("/properties/quote"), Some(&text));
    Ok(())
}
