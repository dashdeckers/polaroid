//! Reading args into a block: a value that does not read, `valid`, and a block that is not there.

use std::collections::BTreeMap;

use polaroid_core::registry::block;
use polaroid_core::{Block, Fault, Input, Refusal, Registry, Stage};
use polars::prelude::LazyFrame;
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer};
use serde_json::json;

use super::refused;
use crate::blocks::registry;

/// Keeps the first `n` rows; `count` is another name of `n`.
#[derive(Deserialize, JsonSchema)]
struct Limit {
    #[serde(alias = "count")]
    n: u32,
}

/// Has weights under keys that are read as numbers, which serde's path cannot name.
#[derive(Deserialize, JsonSchema)]
struct Weights {
    by: BTreeMap<Key, Vec<u8>>,
}

/// Keeps the rows whose `n` lies in one of its bands, each named.
#[derive(Deserialize, JsonSchema)]
struct Bands {
    by: BTreeMap<String, Band>,
}

/// The numbers from `lo` to `hi`.
#[derive(Deserialize, JsonSchema)]
struct Band {
    lo: i64,
    hi: i64,
}

/// A number, kept as the bits of a float.
#[derive(PartialEq, Eq, PartialOrd, Ord, JsonSchema)]
struct Key(u64);

impl Block for Limit {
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

impl Block for Weights {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn valid(&self) -> Result<(), Refusal> {
        match self.by.is_empty() {
            true => Err(Refusal::at("/by", "there are no weights")),
            false => Ok(()),
        }
    }

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame])
    }
}

impl Block for Bands {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let n = || polars::prelude::col("n");
        let inside = self
            .by
            .values()
            .map(|band| {
                n().gt_eq(polars::prelude::lit(band.lo))
                    .and(n().lt_eq(polars::prelude::lit(band.hi)))
            })
            .reduce(|one, other| one.or(other));
        Ok([match inside {
            Some(inside) => input
                .frame
                .filter(inside),
            None => input.frame,
        }])
    }
}

impl<'de> Deserialize<'de> for Key {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Key, D::Error> {
        f64::deserialize(deserializer).map(|key| Key(key.to_bits()))
    }
}

/// Returns a registry of `limit`, `bands` and `weights`.
pub fn more() -> Registry {
    Registry::new([
        block::<Limit, _, _>("limit"),
        block::<Bands, _, _>("bands"),
        block::<Weights, _, _>("weights"),
    ])
}

/// Returns a fault at stage `Args` about the arg at `at`.
pub fn fault_at(
    at: &str,
    why: &str,
) -> Option<Fault> {
    Some(Fault {
        at: Some(at.into()),
        ..Fault::new(Stage::Args, why)
    })
}

#[test]
fn a_value_that_does_not_read_is_refused_at_its_field_with_serdes_reason() {
    let why = "invalid type: string \"three\", expected u32";
    assert_eq!(
        refused(&more(), "limit", json!({ "n": "three" })),
        fault_at("/n", why)
    );
}

#[test]
fn a_field_that_is_left_out_or_null_needs_a_value_and_is_refused_at_its_own_place() {
    let half = json!({ "BinaryExpr": { "left": { "Column": "n" }, "op": "Gt" } });
    let right = "/predicates/0/BinaryExpr/right";
    for (predicate, at, why) in [
        (half, right, "`right` needs a value"),
        (json!(null), "/predicates/0", "`predicates` needs a value"),
    ] {
        let args = json!({ "predicates": [predicate] });
        assert_eq!(refused(&registry(), "filter", args), fault_at(at, why));
    }
    let fault = refused(&more(), "limit", json!({}));
    assert_eq!(fault, fault_at("/n", "`n` needs a value"));
}

#[test]
fn the_pointer_goes_as_far_as_serde_names_each_key_and_the_args_have_it() {
    let args = json!({ "by": { "1": [0, 0], "1.5": [0, 300] } });
    let fault = refused(&more(), "weights", args).and_then(|fault| fault.at);
    assert_eq!(fault, Some("/by".into()));
    let args = json!({ "predicates": ["Column"] });
    let fault = refused(&registry(), "filter", args).and_then(|fault| fault.at);
    assert_eq!(fault, Some("/predicates/0".into()));
}

#[test]
fn a_refusal_of_valid_is_a_fault_at_stage_args_at_its_arg() {
    let args = json!({ "predicates": [] });
    let why = "a filter needs a predicate";
    assert_eq!(
        refused(&registry(), "filter", args),
        fault_at("/predicates", why)
    );
}

#[test]
fn a_block_that_is_not_registered_is_refused() {
    let fault = refused(&registry(), "nothing", json!({}));
    assert_eq!(
        fault,
        Some(Fault::new(Stage::Args, "no block is called `nothing`"))
    );
}
