//! The registry: blocks by name, their ports, and the two ports of groups in every registry.

mod erase;
mod mistakes;
mod read;
mod schema;
mod unknown;

use std::path::Path;

use polaroid_core::registry::{Erased, block, sink};
use polaroid_core::{Fault, Registry, Stage};
use polars::prelude::*;
use serde_json::{Value, json};

use crate::blocks::{Filter, SaveCsv, Split, input, three};

/// Returns the fault of reading `args` into the block `name`, if there is one.
fn refused(
    registry: &Registry,
    name: &str,
    args: Value,
) -> Option<Fault> {
    registry
        .read(name, &args, Path::new(""))
        .err()
}

/// Reads `args` into the block `name`, plans it over `inputs`, and collects each output.
fn planned(
    registry: &Registry,
    name: &str,
    args: Value,
    inputs: &[&DataFrame],
) -> Result<Vec<DataFrame>, Fault> {
    let inputs = inputs
        .iter()
        .map(|rows| input(rows))
        .collect();
    let plans = registry
        .read(name, &args, Path::new(""))?
        .plan(inputs)?;
    plans
        .into_iter()
        .map(|plan| {
            plan.collect()
                .map_err(|e| Fault::new(Stage::Run, e.to_string()))
        })
        .collect()
}

#[test]
fn a_block_is_registered_by_its_type_under_a_name() {
    let registry = Registry::new([
        block::<Filter, _, _>("filter"),
        block::<Split, _, _>("split"),
        sink::<SaveCsv, _>("save_csv"),
    ]);
    let names: Vec<&str> = registry
        .names()
        .collect();
    assert_eq!(
        names,
        [
            "input", "output", "filter", "split", "save_csv"
        ]
    );
    let split: (&[&str], &[&str]) = (&["frame"], &["kept", "dropped"]);
    assert_eq!(registry.ports("split"), Some(split));
    assert_eq!(registry.ports("nothing"), None);
}

#[test]
fn input_and_output_are_in_every_registry_and_hand_one_frame_on() -> PolarsResult<()> {
    let registry = Registry::new([]);
    let names: Vec<&str> = registry
        .names()
        .collect();
    assert_eq!(names, ["input", "output"]);
    let port: (&[&str], &[&str]) = (&["frame"], &["frame"]);
    assert_eq!(registry.ports("input"), Some(port));
    assert_eq!(registry.ports("output"), Some(port));
    let rows = df!("n" => [1i64, 2])?;
    assert_eq!(
        planned(&registry, "input", json!({}), &[&rows]),
        Ok(vec![rows])
    );
    Ok(())
}

#[test]
fn a_port_lists_no_fields_so_no_key_of_its_args_is_refused() {
    let registry = Registry::new([]);
    let port = &registry.defs()["GroupPort"];
    assert_eq!(port.get("properties"), None);
    for args in [json!({}), json!({ "n": 1 })] {
        assert!(
            registry
                .read("input", &args, Path::new(""))
                .is_ok()
        );
    }
}

#[test]
fn a_sink_registered_with_block_only_plans_and_never_writes() -> PolarsResult<()> {
    let registry = Registry::new([block::<SaveCsv, _, _>(
        "save_csv",
    )]);
    let args = json!({ "path": "rows.csv" });
    let target = registry
        .read("save_csv", &args, Path::new(""))
        .map(|read| {
            read.target()
                .is_none()
        });
    assert_eq!(target, Ok(true));
    let rows = three()?;
    assert_eq!(
        planned(&registry, "save_csv", args, &[&rows]),
        Ok(vec![rows])
    );
    Ok(())
}

#[test]
fn a_registry_and_a_block_read_from_it_can_be_shared_between_threads() {
    fn shared<T: Send + Sync>() {}
    shared::<Registry>();
    shared::<Erased>();
}
