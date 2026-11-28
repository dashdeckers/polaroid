//! The document: the pipeline file, field for field, and how it is loaded and saved.

mod file;

use std::path::Path;

use polaroid_core::{Document, Fault, FrameId, Node, Stage};
use polars::VERSION;
use serde_json::{Value, json};

use crate::temporary;

/// Writes `text` to the file at `path`, loads it, and removes the file.
fn load(
    path: &Path,
    text: &str,
) -> Result<Document, Fault> {
    std::fs::write(path, text).ok();
    let read = Document::load(path);
    std::fs::remove_file(path).ok();
    read
}

/// Returns the text that `save` writes of what `load` reads from `text`.
fn again(text: &str) -> Result<String, Fault> {
    let path = temporary();
    let saved = load(&path, text)?
        .save(&path)
        .map(|()| std::fs::read_to_string(&path).unwrap_or_default());
    std::fs::remove_file(&path).ok();
    saved
}

/// Returns the fault `load` gives for the file at `path`, at a line and a column of its text.
fn refused(
    path: &Path,
    line: usize,
    column: usize,
    why: &str,
) -> Result<Document, Fault> {
    let why = format!("{}, line {line}, column {column}: {why}", path.display());
    Err(Fault::new(Stage::File, why))
}

/// Returns a file of one node and nothing else.
fn one(node: Value) -> String {
    format!("{:#}", json!({ "polars": VERSION, "nodes": [node] }))
}

#[test]
fn a_file_is_written_back_as_it_was_read() {
    let file = json!({
        "polars": VERSION,
        "nodes": [
            { "id": "trips", "block": "scan_parquet", "args": { "path": "trips.parquet" },
              "ui": { "x": 240, "y": 80 } },
            { "id": "left", "block": "export", "inputs": ["trips/frame", null], "args": {},
              "with": { "keep": { "$expr": "is_long" } } },
        ],
        "keep": ["left/written", "trips/frame"],
        "expressions": { "is_long": { "Column": "long" }, "is_far": { "Column": "far" } },
        "values": { "top": 10, "far": 100 },
        "groups": { "export": { "nodes": [
            { "id": "rows", "block": "input", "args": {} },
            { "id": "keep", "block": "filter", "inputs": ["rows/frame"],
              "args": { "predicates": [{ "$arg": "keep" }] } },
            { "id": "written", "block": "output", "inputs": ["keep/frame"], "args": {} },
        ] } },
        "ui": { "tags": { "is_long": ["trips"] } },
    });
    // every list and map keeps its order; two-space indent and a final newline
    let text = format!("{file:#}\n");
    assert_eq!(again(&text), Ok(text));
}

#[test]
fn what_is_empty_is_left_out_when_saved_and_args_are_always_written() {
    let empty = r#"{ "polars": "VERSION", "keep": [], "expressions": {}, "values": {},
        "groups": {}, "ui": null, "nodes": [{ "id": "a", "block": "scan_parquet", "inputs": [],
        "with": {}, "ui": null }] }"#;
    let text = r#"{
  "polars": "VERSION",
  "nodes": [
    {
      "id": "a",
      "block": "scan_parquet",
      "args": {}
    }
  ]
}
"#;
    let version = |text: &str| text.replace("VERSION", VERSION);
    assert_eq!(again(&version(empty)), Ok(version(text)));
}

#[test]
fn an_input_that_is_not_wired_is_null_and_a_node_without_args_has_empty_args() {
    let node = json!({ "id": "b", "block": "join", "inputs": [null, "a/frame"] });
    let read = Node {
        id: "b".into(),
        block: "join".to_owned(),
        inputs: vec![
            None,
            Some(FrameId::new("a".into(), "frame")),
        ],
        args: json!({}),
        with: Default::default(),
        enabled: json!(true),
        ui: Value::Null,
    };
    assert_eq!(serde_json::from_value(node).ok(), Some(read));
}

#[test]
fn ui_is_kept_as_it_is_whatever_it_has() {
    for ui in [
        json!(1),
        json!("tag"),
        json!([{ "x": 1 }, null]),
        json!({ "frozen": true }),
    ] {
        let node = json!({ "id": "a", "block": "x", "args": {}, "ui": ui });
        let text = format!("{}\n", one(node));
        assert_eq!(again(&text), Ok(text));
    }
}

#[test]
fn json_that_does_not_read_is_refused_with_the_path_the_line_and_the_column() {
    let path = temporary();
    let cut = r#"{ "polars": "0.55.2", "nodes": ["#;
    let why = "EOF while parsing a list";
    assert_eq!(load(&path, cut), refused(&path, 1, 32, why));
    let list = r#"{ "polars": "0.55.2", "nodes": {} }"#;
    let why = "invalid type: map, expected a sequence";
    assert_eq!(load(&path, list), refused(&path, 1, 31, why));
    // a field that is never left out must be present
    let missing = r#"{ "polars": "0.55.2" }"#;
    let why = "missing field `nodes`";
    assert_eq!(load(&path, missing), refused(&path, 1, 22, why));
}

#[test]
fn a_field_that_is_not_known_is_refused_in_the_file_in_a_node_and_in_a_group() {
    let path = temporary();
    let node = r#"{
  "polars": "0.55.2",
  "nodes": [
    { "id": "a", "block": "x", "inptus": [] }
  ]
}"#;
    let why = "unknown field `inptus`, expected one of `id`, `block`, `inputs`, `args`, `with`, `enabled`, `ui`";
    assert_eq!(load(&path, node), refused(&path, 4, 39, why));
    let file = r#"{ "polars": "0.55.2", "nodes": [], "names": {} }"#;
    let why = "unknown field `names`, expected one of `polars`, `directory`, `nodes`, `keep`, `expressions`, `values`, `groups`, `ui`";
    assert_eq!(load(&path, file), refused(&path, 1, 42, why));
    let group = r#"{ "polars": "0.55.2", "nodes": [],
  "groups": { "g": { "nodes": [], "inputs": [] } } }"#;
    let why = "unknown field `inputs`, expected `defaults` or `nodes`";
    assert_eq!(load(&path, group), refused(&path, 2, 42, why));
}

#[test]
fn a_file_with_an_old_name_of_keep_is_refused_as_an_unknown_field() {
    let path = temporary();
    for old in ["outputs", "collect"] {
        let file = format!(r#"{{ "polars": "0.55.2", "nodes": [], "{old}": ["a/frame"] }}"#);
        let why = format!(
            "unknown field `{old}`, expected one of `polars`, `directory`, `nodes`, `keep`, `expressions`, `values`, `groups`, `ui`"
        );
        assert_eq!(load(&path, &file), refused(&path, 1, 44, &why));
    }
}

#[test]
fn a_group_keeps_its_defaults_in_their_order_and_writes_none_when_empty() {
    let group = |defaults: Value| json!({ "defaults": defaults, "nodes": [] });
    let file = |groups: Value| json!({ "polars": VERSION, "nodes": [], "groups": groups });
    let read = file(json!({ "g": group(json!({ "z": 1, "a": [null] })), "h": group(json!({})) }));
    let written = file(json!({ "g": group(json!({ "z": 1, "a": [null] })), "h": { "nodes": [] } }));
    assert_eq!(again(&format!("{read:#}")), Ok(format!("{written:#}\n")));
}

#[test]
fn defaults_that_are_not_an_object_or_nest_too_deeply_are_refused_when_the_file_is_read() {
    let path = temporary();
    let file = r#"{ "polars": "0.55.2", "nodes": [],
"groups": { "g": { "defaults": DEFAULTS, "nodes": [] } } }"#;
    let group = |defaults: &str| file.replace("DEFAULTS", defaults);
    let why = "invalid type: sequence, expected a map";
    assert_eq!(load(&path, &group("[1]")), refused(&path, 2, 31, why));
    let deep = format!("{{ \"x\": {}1{} }}", "[".repeat(200), "]".repeat(200));
    let why = "recursion limit exceeded";
    let deeper_than_128 = load(&path, &group(&deep));
    assert_eq!(deeper_than_128, refused(&path, 2, 162, why));
}

#[test]
fn a_frame_without_its_output_is_refused() {
    let path = temporary();
    let bare = r#"{ "polars": "0.55.2", "nodes": [], "keep": ["a"] }"#;
    let why = "a frame is written `node/output`, not `a`";
    assert_eq!(load(&path, bare), refused(&path, 1, 48, why));
    // an empty text does not mean "not wired": `null` does
    let node = r#"{
  "polars": "0.55.2",
  "nodes": [
    { "id": "b", "block": "join", "inputs": ["a/frame", ""] }
  ]
}"#;
    let why = "a frame is written `node/output`, not ``";
    assert_eq!(load(&path, node), refused(&path, 4, 59, why));
}

#[test]
fn a_key_repeated_in_one_object_is_refused_at_any_depth() {
    let path = temporary();
    // this is checked first, so the rest of the file need not be valid
    for (fields, key) in [
        (r#""nodes": [], "nodes": []"#, "nodes"),
        (r#""nodes": [], "values": { "v": 1, "v": 2 }"#, "v"),
        (r#""nodes": [], "groups": { "g": {}, "g": {} }"#, "g"),
        (r#""nodes": [{ "args": [{ "n": 1, "n": 2 }] }]"#, "n"),
        (r#""nodes": [{ "with": { "s": 1, "s": 2 } }]"#, "s"),
        (r#""nodes": [], "ui": [{ "x": 1, "x": 2 }]"#, "x"),
    ] {
        let text = format!(r#"{{ "polars": "0.55.2", {fields} }}"#);
        let why = format!("the key `{key}` is there twice");
        let ends = load(&path, &text).map_err(|fault| {
            fault
                .why
                .ends_with(&why)
        });
        assert_eq!(ends, Err(true), "{text}");
    }
}

#[test]
fn a_file_of_another_version_of_polars_is_read_as_it_is() {
    let path = temporary();
    let other = r#"{ "polars": "0.1.0", "nodes": [] }"#;
    let read = load(&path, other).map(|document| document.polars);
    assert_eq!(read, Ok("0.1.0".to_owned()));
}

#[test]
fn a_document_is_saved_without_being_checked() {
    let node = json!({ "id": "a", "block": "no such block", "args": {} });
    let file = json!({ "polars": "0.1.0", "nodes": [node, node], "keep": ["b/frame"] });
    let text = format!("{file:#}\n");
    assert_eq!(again(&text), Ok(text));
}

#[test]
fn a_file_that_cannot_be_read_or_written_is_a_fault_with_its_path_and_the_reason() {
    let path = temporary().join("file.json");
    let fault = |e: std::io::Error| Fault::new(Stage::File, format!("{}: {e}", path.display()));
    let read = std::fs::read_to_string(&path).map_err(fault);
    assert_eq!(Document::load(&path).map(drop), read.map(drop));
    let write = std::fs::write(&path, "").map_err(fault);
    let saved = load(&temporary(), &one(json!({ "id": "a", "block": "x" })));
    assert_eq!(saved.map(|document| document.save(&path)), Ok(write));
}
