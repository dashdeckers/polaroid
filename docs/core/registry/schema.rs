//! The schemas of the registry: one for each block's args, all pointing into one `$defs`.

use std::collections::BTreeMap;
use std::path::Path;

use polaroid_core::registry::block;
use polaroid_core::schema::expr_defs;
use polaroid_core::{Block, Input, Refusal, Registry};
use polars::prelude::LazyFrame;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::mistakes::stops;
use crate::blocks::registry;

/// Has the name of Polars' expression; keeps the first `n` rows.
#[derive(Deserialize, JsonSchema)]
struct Expr {
    n: u32,
}

/// Takes any other key into a map.
#[derive(Deserialize, JsonSchema)]
struct Flat {
    #[serde(flatten)]
    _rest: BTreeMap<String, Value>,
}

/// Takes one of two shapes, flattened into its args.
#[derive(Deserialize, JsonSchema)]
struct FlatEnum {
    #[serde(flatten)]
    _how: How,
}

/// The count of bins, or their width.
#[derive(Deserialize, JsonSchema)]
enum How {
    Count { _count: u32 },
    Width { _width: f64 },
}

impl Block for Flat {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame])
    }
}

impl Block for FlatEnum {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame])
    }
}

impl Block for Expr {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input
            .frame
            .limit(self.n)])
    }
}

#[test]
fn the_schema_of_a_blocks_args_is_found_by_its_name_with_its_doc_comment_as_help() {
    let registry = registry();
    assert_eq!(
        registry.schema("split"),
        Some(&json!({ "$ref": "#/$defs/Split" }))
    );
    let split = &registry.defs()["Split"];
    let help = "Splits the rows by a predicate into those kept and those dropped.";
    assert_eq!(split["description"], help);
    assert_eq!(split["required"], json!(["predicate"]));
    assert_eq!(registry.schema("nothing"), None);
}

#[test]
fn an_expression_in_args_points_at_polars_own_schema_of_an_expression() {
    let registry = registry();
    let predicate = &registry.defs()["Split"]["properties"]["predicate"];
    assert_eq!(predicate, &json!({ "$ref": "#/$defs/Expr" }));
    assert_eq!(registry.defs()["Expr"], expr_defs()["Expr"]);
}

#[test]
fn the_schemas_share_one_defs_in_which_polars_expression_keeps_its_own_names() {
    let registry = Registry::new([block::<Expr, _, _>("same")]);
    let polars = expr_defs()
        .as_object()
        .into_iter()
        .flatten();
    for (name, def) in polars {
        assert_eq!(&registry.defs()[name], def, "{name}");
    }
    assert_eq!(
        registry.schema("same"),
        Some(&json!({ "$ref": "#/$defs/Expr2" }))
    );
    assert_eq!(
        registry.defs()["Expr2"]["properties"]["n"]["type"],
        "integer"
    );
}

#[test]
fn a_type_whose_name_is_taken_is_read_through_its_own_schema() {
    let registry = Registry::new([block::<Expr, _, _>("same")]);
    assert!(
        registry
            .read("same", &json!({ "n": 1 }), Path::new(""))
            .is_ok()
    );
    let why = registry
        .read("same", &json!({ "n": 1, "m": 2 }), Path::new(""))
        .err()
        .map(|fault| fault.why);
    assert_eq!(why.as_deref(), Some("there is no field `m`"));
}

#[test]
fn the_schema_of_a_port_is_an_object_with_no_fields_and_its_doc_comment_as_help() {
    let registry = Registry::new([]);
    assert_eq!(registry.schema("input"), registry.schema("output"));
    let port = &registry.defs()["GroupPort"];
    assert_eq!(port["type"], "object");
    assert_eq!(
        port["description"],
        "Hands its frame on, into a group or out of it."
    );
}

#[test]
fn args_whose_schema_flattens_a_map_or_an_enum_are_a_mistake() {
    let why = "block `x`: it flattens a map or an enum";
    assert_eq!(stops(|| [block::<Flat, _, _>("x")]), why);
    assert_eq!(stops(|| [block::<FlatEnum, _, _>("x")]), why);
}
