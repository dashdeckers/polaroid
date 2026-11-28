//! Sources: a block reads files on this machine only, so a path with a scheme is refused.

use serde_json::{Result, json};

use super::{file, scan};
use crate::check::{args_fault, checked, fault, graph, node, set};

#[test]
fn a_source_with_a_scheme_is_refused_at_reading_and_a_node_that_reads_it_is_faulty() -> Result<()> {
    for source in [
        "https://example.invalid/x.csv",
        "s3://bucket/x.csv",
        "file:///tmp/x.csv",
        "file:/tmp/x.csv",
        "HF://datasets/x.csv",
        "data/x.csv?u=https://example.invalid",
    ] {
        let reader = node("keep", "filter", json!(["s/frame"]));
        let reader = set(reader, "args", json!({ "predicates": [{ "Column": "n" }] }));
        let pipeline = checked(file(json!([scan("s", source), reader])))?;
        let why = format!(
            "the source `{source}` names a scheme, and a block reads files on this machine only"
        );
        assert_eq!(fault(&pipeline, "s"), args_fault(&why), "{source}");
        assert_eq!(
            fault(&pipeline, "keep"),
            graph("reads 's/frame', which is faulty")
        );
    }
    Ok(())
}

#[test]
fn a_source_with_a_drive_or_a_colon_but_no_scheme_is_not_refused_for_it() -> Result<()> {
    for source in [
        "C:\\data\\x.csv",
        "c:/data/x.csv",
        "data/x:y.csv",
        "F:\\files\\x.csv",
        "data/file:x.csv",
    ] {
        let pipeline = checked(file(json!([scan("s", source)])))?;
        let why = fault(&pipeline, "s").map(|(_, why)| why);
        assert!(!why.is_some_and(|why| why.contains("scheme")), "{source}");
    }
    Ok(())
}
