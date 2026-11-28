//! A kernel whose result is not of the type its field says: a fault of the run naming the kernel.

use polaroid_core::{Fault, NodeId, Stage};
use polaroid_library::{Plugin, kernels};
use polaroid_run::{Mode, Output, run};
use serde_json::json;

use super::{checked, node};
use crate::{LYING, Result, Scratch};

/// Returns the fault of a run that writes `key` halved by `lying.halves` with the sink `sink`.
fn halved(sink: &str) -> Result<Option<Fault>> {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/lying", LYING)?;
    scratch.write("plant.json", "{}")?;
    let found = scratch.find();
    let loads: Vec<_> = found
        .plugins
        .iter()
        .map(Plugin::load)
        .collect();
    let half = json!({ "$kernel": "lying.halves", "inputs": [{ "Column": "key" }], "kwargs": {} });
    let pipeline = checked(
        &kernels(&found, &loads),
        json!({ "nodes": [
            { "id": "rows", "block": "frame" },
            node("w", "select", "rows", json!({ "exprs": [half] })),
            node("save", sink, "w", json!({ "path": "half" })),
        ] }),
    )?;
    let faults: Vec<String> = pipeline
        .faults()
        .map(ToString::to_string)
        .collect();
    assert_eq!(faults, Vec::<String>::new());
    let output = Output::open(&scratch.path("out"), &scratch.path("plant.json"))?;
    let writers = [NodeId::from("save")];
    Ok(run(&pipeline, &[], &writers, &output, Mode::Swap).err())
}

#[test]
fn a_kernel_whose_result_is_not_of_its_fields_type_is_a_fault_naming_it_into_any_sink() -> Result {
    let why = "the plugin failed with message: halves returned f64 where its field says i64";
    for sink in ["write_csv", "write_parquet"] {
        let fault = halved(sink)?.ok_or("the run fails")?;
        assert_eq!((fault.stage, fault.node), (Stage::Run, None), "{sink}");
        assert!(
            fault
                .why
                .contains(why),
            "{sink}: {}",
            fault.why
        );
    }
    Ok(())
}
