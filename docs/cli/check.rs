//! `check`: faults and the columns of every frame as JSON, each fault as a line, and the status.

mod disk;
mod groups;

use serde_json::{Value, json};

use crate::{Ran, Result, Scratch, node};

/// Returns a node `trips` of a table with a text, a float, a boolean and a list column.
fn trips() -> Value {
    let rows = json!([
        { "day": "mon", "km": 12.5, "ok": true, "stops": [1, 2] },
        { "day": "tue", "km": 3.0, "ok": false, "stops": [] },
    ]);
    node("trips", "table", json!([]), json!({ "rows": rows }))
}

/// Returns the columns of `trips` as `check` prints them: each name with Polars' short type.
fn columns() -> Value {
    json!([
        ["day", "str"],
        ["km", "f64"],
        ["ok", "bool"],
        ["stops", "list[i64]"]
    ])
}

/// Returns a fault as `check` prints it in its JSON.
fn fault(
    node: Option<&str>,
    at: Option<&str>,
    stage: &str,
    why: &str,
) -> Value {
    json!({ "node": node, "at": at, "row": null, "stage": stage, "why": why })
}

/// Returns what `check` prints and ends with for the pipeline file of `fields` in a new directory.
fn checked(fields: Value) -> Result<Ran> {
    let scratch = Scratch::new()?;
    scratch.pipeline("plant.json", fields)?;
    scratch.polaroid("", &["check", "plant.json"])
}

/// Returns the pipeline file of the nodes `trips`, then one of each stage that finds a fault.
fn faulty() -> Value {
    let ok = json!({ "predicates": [{ "Column": "ok" }] });
    let subset = json!({ "options": { "subset": [{ "Selector": { "Matches": "^zzz$" } }] } });
    let trips_frame = json!(["trips/frame"]);
    json!({ "directory": "../x", "nodes": [
        trips(),
        node("lost", "filter", json!(["gone/frame"]), ok),
        node("bad", "filter", trips_frame.clone(), json!({ "predicates": 3 })),
        node("few", "unique", trips_frame.clone(), subset),
        node("odd", "rename", trips_frame, json!({ "mapping": { "zz": "c" } })),
    ]})
}

#[test]
fn check_prints_the_columns_of_every_frame_as_json_and_ends_with_0() -> Result {
    let ok = json!({ "predicates": [{ "Column": "ok" }] });
    let parquet = json!({ "path": "long.parquet" });
    let ran = checked(json!({ "nodes": [
        trips(),
        node("long", "filter", json!(["trips/frame"]), ok),
        node("save", "write_parquet", json!(["long/frame"]), parquet),
    ]}))?;
    let frames =
        json!({ "trips/frame": columns(), "long/frame": columns(), "save/frame": columns() });
    let printed = json!({ "faults": [], "incomplete": [], "columns": frames });
    assert_eq!(serde_json::from_str::<Value>(&ran.out)?, printed);
    let done = Ran {
        status: Some(0),
        out: format!("{printed}\n"),
        err: String::new(),
    };
    assert_eq!(ran, done);
    Ok(())
}

#[test]
fn check_prints_each_fault_as_json_and_as_a_line_and_ends_with_1() -> Result {
    let up =
        "`directory`: `../x` has a `..`, and must be a relative path in the pipeline's directory";
    let gone = "reads 'gone/frame', and there is no node 'gone'";
    let three = "invalid type: integer `3`, expected a sequence";
    let none = r#"no column is found by cs.matches("^zzz$")"#;
    let ran = checked(faulty())?;
    let out: Value = serde_json::from_str(&ran.out)?;
    let lacking = out
        .pointer("/faults/4/why")
        .and_then(Value::as_str)
        .unwrap_or_default();
    assert!(
        lacking
            .lines()
            .count()
            > 1
            && lacking.contains("\"zz\"")
    );
    let faults = json!([
        fault(None, None, "File", up),
        fault(Some("lost"), None, "Graph", gone),
        fault(Some("bad"), Some("/predicates"), "Args", three),
        fault(Some("few"), Some("/options/subset"), "Plan", none),
        fault(Some("odd"), None, "Columns", lacking),
    ]);
    let printed =
        json!({ "faults": faults, "incomplete": [], "columns": { "trips/frame": columns() } });
    let lines = format!(
        "{up}\nlost: {gone}\nbad, at /predicates: {three}\nfew, at /options/subset: {none}\n\
         odd: {lacking}\n"
    );
    let found = Ran {
        status: Some(1),
        out: format!("{printed}\n"),
        err: lines,
    };
    assert_eq!(ran, found);
    Ok(())
}

#[test]
fn a_file_that_does_not_read_or_is_refused_whole_is_one_fault_of_stage_file_and_ends_with_1()
-> Result {
    let scratch = Scratch::new()?;
    scratch.write("text.json", "nope")?;
    scratch.write(
        "other.json",
        r#"{ "polars": "0.55.2", "nodes": 3, "outputs": [] }"#,
    )?;
    let older = json!({ "polars": "0.0.1", "nodes": [] });
    scratch.pipeline("older.json", older)?;
    let refusals = [
        (
            "missing.json",
            "missing.json: No such file or directory (os error 2)".to_owned(),
        ),
        (
            "text.json",
            "text.json, line 1, column 2: expected ident".to_owned(),
        ),
        (
            "other.json",
            "other.json, line 1, column 32: invalid type: integer `3`, expected a sequence"
                .to_owned(),
        ),
        (
            "older.json",
            format!(
                "the file is for Polars 0.0.1, and this is Polars {}",
                polars::VERSION
            ),
        ),
    ];
    for (file, why) in refusals {
        let printed =
            json!({ "faults": [fault(None, None, "File", &why)], "incomplete": [], "columns": {} });
        let refused = Ran {
            status: Some(1),
            out: format!("{printed}\n"),
            err: format!("{why}\n"),
        };
        assert_eq!(scratch.polaroid("", &["check", file])?, refused);
    }
    Ok(())
}

/// The JSON that `check` prints for `trips` and a filter `draft` that reads nothing, spread out.
const DRAFT: &str = r#"{
  "faults": [],
  "incomplete": [
    { "node": "draft", "at": null, "row": null, "stage": "Graph",
      "why": "input 'frame' is not wired" }
  ],
  "columns": {
    "trips/frame": [["day", "str"], ["km", "f64"], ["ok", "bool"], ["stops", "list[i64]"]]
  }
}"#;

#[test]
fn an_incomplete_node_is_listed_and_is_no_fault() -> Result {
    let ok = json!({ "predicates": [{ "Column": "ok" }] });
    let ran = checked(json!({ "nodes": [trips(), node("draft", "filter", json!([]), ok)] }))?;
    let printed: Value = serde_json::from_str(DRAFT)?;
    let done = Ran {
        status: Some(0),
        out: format!("{printed}\n"),
        err: String::new(),
    };
    assert_eq!(ran, done);
    Ok(())
}

#[test]
fn a_kernel_call_is_a_fault_of_its_node_since_no_plugin_is_loaded() -> Result {
    let any = json!({ "predicates": [{ "$kernel": "utils.any", "inputs": [{ "Column": "ok" }] }] });
    let ran =
        checked(json!({ "nodes": [trips(), node("k", "filter", json!(["trips/frame"]), any)] }))?;
    let why = "no kernel is called 'utils.any'";
    let found = (ran.status, ran.err);
    assert_eq!(found, (Some(1), format!("k, at /predicates/0: {why}\n")));
    Ok(())
}

#[test]
fn the_same_file_prints_the_same_bytes_every_time() -> Result {
    let scratch = Scratch::new()?;
    scratch.pipeline("plant.json", faulty())?;
    let first = scratch.polaroid("", &["check", "plant.json"])?;
    assert_eq!(scratch.polaroid("", &["check", "plant.json"])?, first);
    Ok(())
}
