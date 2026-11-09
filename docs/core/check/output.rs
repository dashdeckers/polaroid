//! The output folder: named by the file inside its own folder, and `out` when it names none.

use std::path::Path;

use serde_json::{Result, Value, json};

use super::file::refused;
use super::targets::{file, save, scan};
use super::{args_fault, checked, document, fault, faults, node, set};

/// The rule that ends the fault of a wrong output folder.
const RULE: &str = "and must be a relative path in the pipeline's folder";

/// Returns a file of no nodes that names the output folder `output`.
fn named(output: &str) -> Value {
    json!({ "nodes": [], "output": output })
}

#[test]
fn the_output_folder_is_out_unless_the_file_names_one_and_out_is_not_written() -> Result<()> {
    let plain = document(json!({ "nodes": [] }))?;
    assert_eq!(plain.output, Path::new("out"));
    assert_eq!(serde_json::to_value(&plain)?.get("output"), None);
    let results = serde_json::to_value(document(named("results"))?)?;
    assert_eq!(results.get("output"), Some(&json!("results")));
    Ok(())
}

#[test]
fn a_file_can_name_another_folder_inside_its_own_also_several_names_deep() -> Result<()> {
    for output in [
        "results",
        "runs/2026/May",
        "./runs\\b",
    ] {
        assert_eq!(refused(named(output))?, Vec::<String>::new(), "{output}");
    }
    Ok(())
}

#[test]
fn an_output_folder_must_be_a_relative_path_in_the_pipelines_folder() -> Result<()> {
    let cases = [
        ("/data/out", "is absolute"),
        ("\\out", "is absolute"),
        ("../out", "has a `..`"),
        ("out/../x", "has a `..`"),
        ("C:\\out", "has a `:`"),
        ("s3://bucket/out", "has a `:`"),
        ("", "names nothing"),
        ("./.", "names nothing"),
    ];
    for (output, wrong) in cases {
        let why = format!("the output folder `{output}` {wrong}, {RULE}");
        assert_eq!(refused(named(output))?, [why], "{output}");
    }
    Ok(())
}

#[test]
fn an_output_folder_inside_polaroids_own_folder_is_refused() -> Result<()> {
    for output in [".polaroid", ".Polaroid/x"] {
        let why =
            format!("the output folder `{output}` is inside `.polaroid`, polaroid's own folder");
        assert_eq!(refused(named(output))?, [why]);
    }
    Ok(())
}

#[test]
fn a_wrong_output_folder_stops_nothing_and_compares_no_source() -> Result<()> {
    let nodes = json!([
        node("x", "nothing", json!([])),
        scan("read", "out/rows.csv"),
        save("save", "rows.csv"),
    ]);
    let pipeline = checked(set(file(nodes), "output", json!("/out")))?;
    let why = format!("the output folder `/out` is absolute, {RULE}");
    assert_eq!(
        faults(&pipeline),
        [
            why.as_str(),
            "x: no block or group is called `nothing`"
        ]
    );
    Ok(())
}

#[test]
fn a_refused_file_does_not_look_at_its_output_folder() -> Result<()> {
    let old = json!({ "polars": "0.20.0", "nodes": [], "output": "/out" });
    assert_eq!(refused(old)?.len(), 1);
    Ok(())
}

#[test]
fn a_source_in_the_named_output_folder_is_compared_and_one_in_out_no_longer_is() -> Result<()> {
    let nodes = json!([
        scan("named", "Results/Day/rows.csv"),
        scan("out", "out/rows.csv"),
        scan("above", "results/rows.csv"),
        save("save", "rows.csv"),
    ]);
    let pipeline = checked(set(file(nodes), "output", json!("results/day")))?;
    assert_eq!(
        fault(&pipeline, "named"),
        args_fault("reads `Results/Day/rows.csv`, which `save` writes as `rows.csv`")
    );
    for id in ["out", "above"] {
        assert_eq!(fault(&pipeline, id), None, "{id}");
    }
    Ok(())
}

#[test]
fn the_pipeline_tells_its_output_folder_as_the_file_names_it() -> Result<()> {
    let results = checked(named("runs/May"))?;
    assert_eq!(results.output(), Some(Path::new("runs/May")));
    let plain = checked(json!({ "nodes": [] }))?;
    assert_eq!(plain.output(), Some(Path::new("out")));
    // none where the folder is refused, or the file
    let refused = checked(json!({ "polars": "0.20.0", "nodes": [] }))?;
    for pipeline in [
        checked(named("../out"))?,
        refused,
    ] {
        assert_eq!(pipeline.output(), None);
    }
    Ok(())
}
