//! `Filled`: a Polars options type given in part, the rest Polars' own defaults.

use polaroid_builtins::Filled;
use polaroid_core::registry::block;
use polaroid_core::schema::field;
use polaroid_core::{Block, Fault, Input, Pointer, Refusal, Registry, Stage};
use polars::prelude::*;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::Deserialize;
use serde_json::{Value, json};

use super::Result;

/// Joins its frame with itself on `n`, by Polars' options of a join, given in part.
#[derive(Deserialize, JsonSchema)]
struct Joins {
    args: Filled<JoinArgs>,
}

impl Block for Joins {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> std::result::Result<[LazyFrame; 1], Refusal> {
        let on = [col("n")];
        let joined = input
            .frame
            .clone()
            .join(input.frame, on.clone(), on, self.args.0.clone());
        Ok([joined])
    }
}

/// Returns a registry with `joins`.
fn joins() -> Registry {
    Registry::new([block::<Joins, _, _>("joins")])
}

/// Returns the fault of reading `args` into `joins`, if there is one.
fn refused(args: Value) -> Option<Fault> {
    joins()
        .read("joins", &args)
        .err()
}

/// Returns a fault at stage `Args` about the arg at `at`.
fn fault_at(
    at: &str,
    why: &str,
) -> Option<Fault> {
    Some(Fault {
        at: Some(at.into()),
        ..Fault::new(Stage::Args, why)
    })
}

#[test]
fn a_field_the_file_leaves_out_is_polars_own_default() -> Result {
    let args: Filled<JoinArgs> = serde_json::from_value(json!({ "how": "Left" }))?;
    assert_eq!(args.0, JoinArgs::new(JoinType::Left));
    let options: Filled<SortMultipleOptions> = serde_json::from_value(json!({}))?;
    assert_eq!(options.0, SortMultipleOptions::default());
    Ok(())
}

#[test]
fn a_field_the_file_gives_reaches_the_value() -> Result {
    let args = json!({ "how": "Left", "build_side": "ForceRight" });
    let args: Filled<JoinArgs> = serde_json::from_value(args)?;
    assert_eq!(args.0.build_side, Some(JoinBuildSide::ForceRight));
    let options = json!({ "descending": [true], "nulls_last": [true] });
    let options: Filled<SortMultipleOptions> = serde_json::from_value(options)?;
    let descending = SortMultipleOptions::default()
        .with_order_descending(true)
        .with_nulls_last(true);
    assert_eq!(options.0, descending);
    Ok(())
}

#[test]
fn an_object_given_in_part_is_filled_at_its_own_depth() -> Result {
    let options = json!({ "statistics": { "distinct_count": true } });
    let options: Filled<ParquetWriteOptions> = serde_json::from_value(options)?;
    let statistics = StatisticsOptions {
        distinct_count: true,
        ..StatisticsOptions::default()
    };
    assert_eq!(options.0.statistics, statistics);
    Ok(())
}

#[test]
fn a_variant_given_in_place_of_another_replaces_it_whole() -> Result {
    // the default is `{ "Zstd": null }`, and a second key would make no variant
    let options = json!({ "compression": { "Gzip": null } });
    let options: Filled<ParquetWriteOptions> = serde_json::from_value(options)?;
    assert_eq!(
        options
            .0
            .compression,
        ParquetCompression::Gzip(None)
    );
    Ok(())
}

#[test]
fn a_variant_the_default_is_not_is_given_whole_with_all_its_fields() {
    let args = json!({ "args": { "how": { "AsOf": { "strategy": "Backward" } } } });
    let fault = refused(args).map(|fault| fault.why);
    assert_eq!(
        fault.as_deref(),
        Some("`how.AsOf`: missing field `allow_eq`")
    );
}

#[test]
fn a_key_the_options_do_not_list_is_refused_at_its_place_at_any_depth() {
    let args = json!({ "args": { "how": "Left", "nope": 1 } });
    let why = "there is no field `nope`";
    assert_eq!(refused(args), fault_at("/args/nope", why));
    let args = json!({ "args": { "how": { "AsOf": { "nope": 1 } } } });
    assert_eq!(refused(args), fault_at("/args/how/AsOf/nope", why));
}

#[test]
fn a_value_of_the_wrong_kind_is_refused_at_the_options_with_serdes_reason() {
    let args = json!({ "args": { "nulls_equal": "yes" } });
    let why = "`nulls_equal`: invalid type: string \"yes\", expected a boolean";
    assert_eq!(refused(args), fault_at("/args", why));
}

#[test]
fn the_schema_is_polars_own_with_no_field_required() -> Result {
    let registry = joins();
    let filled = registry
        .schema("joins")
        .and_then(|schema| field(registry.defs(), schema, &Pointer::from("/args")))
        .ok_or("no schema")?;
    let generator = SchemaSettings::draft2020_12().into_generator();
    let own = generator
        .into_root_schema_for::<JoinArgs>()
        .to_value();
    assert_eq!(filled["properties"], own["properties"]);
    assert!(own["required"].is_array());
    assert!(
        filled
            .get("required")
            .is_none()
    );
    Ok(())
}
