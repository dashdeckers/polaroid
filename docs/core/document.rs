//! The document: the pipeline file, field for field, and how it is loaded and saved.

use std::path::PathBuf;

use polaroid_core::{Document, Fault, FrameId, Node, Stage};
use polars::VERSION;
use serde_json::{Value, json};

/// A path of its own in the temporary folder, for one test.
fn temporary(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("polaroid-{}-{name}.json", std::process::id()))
}

/// What `load` reads from `text`, written to the file `name` and taken away after.
fn load(
    name: &str,
    text: &str,
) -> Result<Document, Fault> {
    let path = temporary(name);
    std::fs::write(&path, text).ok();
    let read = Document::load(&path);
    std::fs::remove_file(&path).ok();
    read
}

/// The text `save` writes of what `load` reads from `text`, both in the file `name`.
fn again(
    name: &str,
    text: &str,
) -> Result<String, Fault> {
    let path = temporary(name);
    let saved = load(name, text)?
        .save(&path)
        .map(|()| std::fs::read_to_string(&path).unwrap_or_default());
    std::fs::remove_file(&path).ok();
    saved
}

/// What `load` refuses about the file `name`, at a line and a column of its text.
fn refused(
    name: &str,
    line: usize,
    column: usize,
    why: &str,
) -> Result<Document, Fault> {
    let path = temporary(name);
    let why = format!("{}, line {line}, column {column}: {why}", path.display());
    Err(Fault::new(Stage::File, why))
}

/// A file of one node, with nothing else in it.
fn one(node: Value) -> String {
    format!(
        "{:#}",
        json!({ "polars": VERSION, "nodes": [node], "outputs": [] })
    )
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
        "outputs": ["left/written", "trips/frame"],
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
    // every list and map in its order, two spaces, and a newline at the end
    let text = format!("{file:#}\n");
    assert_eq!(again("again", &text), Ok(text));
}

#[test]
fn what_is_empty_is_left_out_when_saved_and_args_are_always_written() {
    let empty = r#"{ "polars": "VERSION", "outputs": [], "expressions": {}, "values": {},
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
  ],
  "outputs": []
}
"#;
    let version = |text: &str| text.replace("VERSION", VERSION);
    assert_eq!(again("empty", &version(empty)), Ok(version(text)));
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
        ui: Value::Null,
    };
    assert_eq!(serde_json::from_value(node).ok(), Some(read));
}

#[test]
fn ui_is_carried_as_it_is_whatever_it_holds() {
    for ui in [
        json!(1),
        json!("tag"),
        json!([{ "x": 1 }, null]),
        json!({ "frozen": true }),
    ] {
        let node = json!({ "id": "a", "block": "x", "args": {}, "ui": ui });
        let text = format!("{}\n", one(node));
        assert_eq!(again("ui", &text), Ok(text));
    }
}

#[test]
fn json_that_does_not_read_is_refused_with_the_path_the_line_and_the_column() {
    let cut = r#"{ "polars": "0.55.2", "nodes": ["#;
    let why = "EOF while parsing a list";
    assert_eq!(load("cut", cut), refused("cut", 1, 32, why));
    let list = r#"{ "polars": "0.55.2", "nodes": {}, "outputs": [] }"#;
    let why = "invalid type: map, expected a sequence";
    assert_eq!(load("list", list), refused("list", 1, 31, why));
    // a field that is never left out must be there
    let missing = r#"{ "polars": "0.55.2", "nodes": [] }"#;
    let why = "missing field `outputs`";
    assert_eq!(load("missing", missing), refused("missing", 1, 35, why));
}

#[test]
fn a_field_that_is_not_known_is_refused_in_the_file_in_a_node_and_in_a_group() {
    let node = r#"{
  "polars": "0.55.2",
  "nodes": [
    { "id": "a", "block": "x", "inptus": [] }
  ],
  "outputs": []
}"#;
    let why =
        "unknown field `inptus`, expected one of `id`, `block`, `inputs`, `args`, `with`, `ui`";
    assert_eq!(load("node", node), refused("node", 4, 39, why));
    let file = r#"{ "polars": "0.55.2", "nodes": [], "outputs": [], "names": {} }"#;
    let why = "unknown field `names`, expected one of `polars`, `nodes`, `outputs`, `expressions`, `values`, `groups`, `ui`";
    assert_eq!(load("file", file), refused("file", 1, 57, why));
    let group = r#"{ "polars": "0.55.2", "nodes": [], "outputs": [],
  "groups": { "g": { "nodes": [], "inputs": [] } } }"#;
    let why = "unknown field `inputs`, expected `nodes`";
    assert_eq!(load("group", group), refused("group", 2, 42, why));
}

#[test]
fn a_frame_without_its_output_is_refused_where_a_frame_stands() {
    let bare = r#"{ "polars": "0.55.2", "nodes": [], "outputs": ["a"] }"#;
    let why = "a frame is written `node/output`, not `a`";
    assert_eq!(load("bare", bare), refused("bare", 1, 51, why));
    // an empty text is no input that is not wired: that is `null`
    let node = r#"{
  "polars": "0.55.2",
  "nodes": [
    { "id": "b", "block": "join", "inputs": ["a/frame", ""] }
  ],
  "outputs": []
}"#;
    let why = "a frame is written `node/output`, not ``";
    assert_eq!(load("empty", node), refused("empty", 4, 59, why));
}

#[test]
fn a_key_that_one_object_holds_twice_is_refused_at_any_depth() {
    // the whole file is read for this first, so nothing else in it needs to read
    for (fields, key) in [
        (r#""nodes": [], "nodes": []"#, "nodes"),
        (r#""nodes": [], "values": { "v": 1, "v": 2 }"#, "v"),
        (r#""nodes": [], "groups": { "g": {}, "g": {} }"#, "g"),
        (r#""nodes": [{ "args": [{ "n": 1, "n": 2 }] }]"#, "n"),
        (r#""nodes": [{ "with": { "s": 1, "s": 2 } }]"#, "s"),
        (r#""nodes": [], "ui": [{ "x": 1, "x": 2 }]"#, "x"),
    ] {
        let text = format!(r#"{{ "polars": "0.55.2", "outputs": [], {fields} }}"#);
        let why = format!("the key `{key}` is there twice");
        let ends = load("twice", &text).map_err(|fault| {
            fault
                .why
                .ends_with(&why)
        });
        assert_eq!(ends, Err(true), "{text}");
    }
}

#[test]
fn a_file_of_another_version_of_polars_is_read_as_it_is() {
    let other = r#"{ "polars": "0.1.0", "nodes": [], "outputs": [] }"#;
    let read = load("other", other).map(|document| document.polars);
    assert_eq!(read, Ok("0.1.0".to_owned()));
}

#[test]
fn a_document_is_saved_as_it_is_without_a_check() {
    let node = json!({ "id": "a", "block": "no such block", "args": {} });
    let file = json!({ "polars": "0.1.0", "nodes": [node, node], "outputs": ["b/frame"] });
    let text = format!("{file:#}\n");
    assert_eq!(again("unchecked", &text), Ok(text));
}

#[test]
fn a_file_that_cannot_be_read_or_written_is_a_fault_of_the_file_with_its_path_and_the_reason() {
    let path = temporary("no folder").join("file.json");
    let fault = |e: std::io::Error| Fault::new(Stage::File, format!("{}: {e}", path.display()));
    let read = std::fs::read_to_string(&path).map_err(fault);
    assert_eq!(Document::load(&path).map(drop), read.map(drop));
    let write = std::fs::write(&path, "").map_err(fault);
    let saved = load("saved", &one(json!({ "id": "a", "block": "x" })));
    assert_eq!(saved.map(|document| document.save(&path)), Ok(write));
}
