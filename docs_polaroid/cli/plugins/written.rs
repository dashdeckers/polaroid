//! A kernel library from its build to its call: put beside a pipeline file, listed, allowed, run.

use serde_json::json;

use super::{NOT_ALLOWED, polaroid};
use crate::{Result, Scratch, node};

#[test]
fn a_library_put_beside_a_pipeline_file_is_listed_allowed_and_called_by_a_run() -> Result {
    let scratch = Scratch::new()?;
    let rows = json!([{ "stops": [1.5, 2.0] }, { "stops": [3.0] }]);
    let stops = json!({ "Column": "stops" });
    let call = json!({ "$kernel": "utils.zip_binary", "inputs": [stops, stops],
        "kwargs": { "op": "add" } });
    let exprs = json!({ "exprs": [{ "Alias": [call, "twice"] }] });
    let nodes = json!([
        node("trips", "table", json!([]), json!({ "rows": rows })),
        node("w", "with_columns", json!(["trips/frame"]), exprs),
        node(
            "save",
            "write_parquet",
            json!(["w/frame"]),
            json!({ "path": "twice.parquet" })
        ),
    ]);
    scratch.pipeline("plant/plant.json", json!({ "nodes": nodes }))?;
    scratch.install("plant/plugins/utils")?;
    let path = scratch
        .0
        .join("plant/plugins/utils")
        .display()
        .to_string();
    let waiting = json!([{ "name": "utils", "path": path, "state": "not allowed",
        "reason": NOT_ALLOWED }]);
    let listed = polaroid(&scratch, &["plugins", "plant.json"])?;
    assert_eq!(listed.out, format!("{waiting}\n"));
    let allowed = polaroid(&scratch, &["allow", "plant.json", "utils"])?;
    assert_eq!(allowed.status, Some(0));
    let loaded = json!([{ "name": "utils", "path": path, "state": "loaded" }]);
    let listed = polaroid(&scratch, &["plugins", "plant.json"])?;
    assert_eq!(listed.out, format!("{loaded}\n"));
    let ran = polaroid(&scratch, &["run", "plant.json"])?;
    assert_eq!(ran.status, Some(0));
    assert!(
        scratch
            .0
            .join("plant/out/twice.parquet")
            .is_file()
    );
    Ok(())
}
