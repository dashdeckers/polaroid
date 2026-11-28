//! `check` of groups: the frames inside a use under their paths, and a group that no node uses.

use serde_json::json;

use super::{checked, columns, trips};
use crate::{Ran, Result, node};

#[test]
fn the_frames_inside_a_use_are_listed_under_its_path_and_its_output_is_its_output_nodes_frame()
-> Result {
    let ok = json!({ "predicates": [{ "Column": "ok" }] });
    let export = json!({ "nodes": [
        node("rows", "input", json!([]), json!({})),
        node("keep", "filter", json!(["rows/frame"]), ok.clone()),
        node("written", "output", json!(["keep/frame"]), json!({})),
    ] });
    let ran = checked(json!({ "groups": { "export": export }, "nodes": [
        trips(),
        node("left", "export", json!(["trips/frame"]), json!({})),
        node("top", "filter", json!(["left/written"]), ok),
    ] }))?;
    let frames = json!({
        "trips/frame": columns(),
        "left/rows/frame": columns(),
        "left/keep/frame": columns(),
        "left/written/frame": columns(),
        "top/frame": columns(),
    });
    let printed = json!({ "faults": [], "incomplete": [], "columns": frames });
    let done = Ran {
        status: Some(0),
        out: format!("{printed}\n"),
        err: String::new(),
    };
    assert_eq!(ran, done);
    Ok(())
}

#[test]
fn a_faulty_group_that_no_node_uses_prints_nothing_and_ends_with_0() -> Result {
    let ok = json!({ "predicates": [{ "Column": "ok" }] });
    let lost = node("lost", "filter", json!(["gone/frame"]), ok);
    let groups = json!({ "broken": { "nodes": [lost] } });
    let ran = checked(json!({ "groups": groups, "nodes": [trips()] }))?;
    let printed =
        json!({ "faults": [], "incomplete": [], "columns": { "trips/frame": columns() } });
    let done = Ran {
        status: Some(0),
        out: format!("{printed}\n"),
        err: String::new(),
    };
    assert_eq!(ran, done);
    Ok(())
}
