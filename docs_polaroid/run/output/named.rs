//! The output directory a pipeline names: in the pipeline file's directory, or the fault why not.

use std::fs;
use std::path::Path;

use polaroid_core::{Pipeline, Stage};
use polaroid_run::Output;
use serde_json::json;

use crate::core_tests::blocks::Scratch;
use crate::{Result, checked_in};

#[test]
fn the_output_directory_is_named_in_the_pipeline_files_directory() -> Result {
    let plant = Path::new("/data/plant");
    let out = checked_in(json!({ "nodes": [] }), plant)?;
    assert_eq!(Output::named(&out)?, plant.join("out"));
    let results = checked_in(json!({ "nodes": [], "directory": "results/x" }), plant)?;
    assert_eq!(Output::named(&results)?, plant.join("results/x"));
    let bare = checked_in(json!({ "nodes": [] }), Path::new(""))?;
    assert_eq!(Output::named(&bare)?, Path::new("out"));
    Ok(())
}

#[test]
fn a_file_whose_directory_is_refused_names_none_and_says_why() -> Result {
    let scratch = Scratch::new();
    let refused = |fields| -> Result<_> {
        let pipeline = checked_in(fields, &scratch.0)?;
        Ok(Output::named(&pipeline)
            .err()
            .map(|fault| (fault.stage, fault.why)))
    };
    let up =
        "`directory`: `../x` has a `..`, and must be a relative path in the pipeline's directory";
    let both = json!({ "nodes": [], "directory": "../x", "expressions": { "bad": 3 } });
    assert_eq!(
        checked_in(both.clone(), &scratch.0)?
            .faults()
            .count(),
        2
    );
    assert_eq!(refused(both)?, Some((Stage::File, up.to_owned())));
    let other = format!(
        "the file is for Polars 0.0.1, and this is Polars {}",
        polars::VERSION
    );
    assert_eq!(
        refused(json!({ "nodes": [], "polars": "0.0.1" }))?,
        Some((Stage::File, other))
    );
    assert!(
        fs::read_dir(&scratch.0)?
            .next()
            .is_none()
    );
    Ok(())
}

#[test]
fn a_pipeline_no_file_made_names_none_which_is_there_only_so_that_named_is_total() {
    let none = "the file names no output directory that can be used".to_owned();
    assert_eq!(
        Output::named(&Pipeline::default())
            .err()
            .map(|fault| (fault.stage, fault.why)),
        Some((Stage::Output, none))
    );
}
