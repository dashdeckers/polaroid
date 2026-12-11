//! The output directory: named by the file inside its own directory, and `out` when it names none.

use std::path::Path;

use serde_json::{Result, Value, json};

use super::file::refused;
use super::targets::{file, save, scan};
use super::{args_fault, checked, document, fault, faults, node, set};

/// The rule that ends the fault of a wrong output directory.
const RULE: &str = "and must be a relative path in the pipeline's directory";

/// Returns a file of no nodes that names the output directory `directory`.
fn named(directory: &str) -> Value {
    json!({ "nodes": [], "directory": directory })
}

#[test]
fn the_output_directory_is_out_unless_the_file_names_one_and_out_is_not_written() -> Result<()> {
    let plain = document(json!({ "nodes": [] }))?;
    assert_eq!(plain.directory, Path::new("out"));
    assert_eq!(serde_json::to_value(&plain)?.get("directory"), None);
    let results = serde_json::to_value(document(named("results"))?)?;
    assert_eq!(results.get("directory"), Some(&json!("results")));
    Ok(())
}

#[test]
fn a_file_can_name_another_directory_inside_its_own_also_several_names_deep() -> Result<()> {
    for directory in [
        "results",
        "runs/2026/May",
        "./runs\\b",
    ] {
        assert_eq!(
            refused(named(directory))?,
            Vec::<String>::new(),
            "{directory}"
        );
    }
    Ok(())
}

#[test]
fn an_output_directory_must_be_a_relative_path_in_the_pipelines_directory() -> Result<()> {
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
    for (directory, wrong) in cases {
        let why = format!("`directory`: `{directory}` {wrong}, {RULE}");
        assert_eq!(refused(named(directory))?, [why], "{directory}");
    }
    Ok(())
}

#[test]
fn an_output_directory_inside_polaroids_own_directory_is_refused() -> Result<()> {
    for directory in [
        ".polaroid_run",
        ".Polaroid_Run/x",
    ] {
        let why = format!(
            "`directory`: `{directory}` is inside `.polaroid_run`, polaroid's own directory"
        );
        assert_eq!(refused(named(directory))?, [why]);
    }
    Ok(())
}

#[test]
fn a_wrong_output_directory_stops_nothing_and_compares_no_source() -> Result<()> {
    let nodes = json!([
        node("x", "nothing", json!([])),
        scan("read", "out/rows.csv"),
        save("save", "rows.csv"),
    ]);
    let pipeline = checked(set(file(nodes), "directory", json!("/out")))?;
    let why = format!("`directory`: `/out` is absolute, {RULE}");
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
fn a_refused_file_does_not_look_at_its_output_directory() -> Result<()> {
    let old = json!({ "polars": "0.20.0", "nodes": [], "directory": "/out" });
    assert_eq!(refused(old)?.len(), 1);
    Ok(())
}

#[test]
fn a_source_in_the_named_output_directory_is_compared_and_one_in_out_or_above_it_is_not()
-> Result<()> {
    let nodes = json!([
        scan("named", "Results/Day/rows.csv"),
        scan("out", "out/rows.csv"),
        scan("above", "results/rows.csv"),
        save("save", "rows.csv"),
    ]);
    let pipeline = checked(set(file(nodes), "directory", json!("results/day")))?;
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
fn the_pipeline_tells_its_output_directory_as_the_file_names_it() -> Result<()> {
    let results = checked(named("runs/May"))?;
    assert_eq!(results.directory(), Some(Path::new("runs/May")));
    let plain = checked(json!({ "nodes": [] }))?;
    assert_eq!(plain.directory(), Some(Path::new("out")));
    // none where the directory is refused, or the file
    let refused = checked(json!({ "polars": "0.20.0", "nodes": [] }))?;
    for pipeline in [
        checked(named("../out"))?,
        refused,
    ] {
        assert_eq!(pipeline.directory(), None);
    }
    Ok(())
}
