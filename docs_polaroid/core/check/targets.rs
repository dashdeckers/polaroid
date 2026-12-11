//! Targets: each a path inside the output directory, apart from the others and from what is read.

mod local;
mod sources;

use serde_json::{Result, Value, json};

use super::{args_fault, checked, fault, node, set};

/// Returns a sink `id` that writes what `rows` gives to `path`.
pub(super) fn save(
    id: &str,
    path: &str,
) -> Value {
    let save = node(id, "save_csv", json!(["rows/frame"]));
    set(save, "args", json!({ "path": path }))
}

/// Returns a write `id` that writes what `rows` gives to `path` with its own code.
fn write(
    id: &str,
    path: &str,
) -> Value {
    let write = node(id, "write_csv", json!(["rows/frame"]));
    set(write, "args", json!({ "path": path }))
}

/// Returns a write `id` that writes what `rows` gives as files into the directory `path`.
fn each(
    id: &str,
    path: &str,
) -> Value {
    let each = node(id, "write_each", json!(["rows/frame"]));
    set(each, "args", json!({ "directory": path }))
}

/// Returns a source `id` that reads the file or the pattern `path`.
pub(super) fn scan(
    id: &str,
    path: &str,
) -> Value {
    set(node(id, "scan", json!([])), "args", json!({ "path": path }))
}

/// Returns the nodes of a file: rows to write, then `nodes`.
pub(super) fn file(nodes: Value) -> Value {
    let mut all = vec![node(
        "rows",
        "rows",
        json!([]),
    )];
    all.extend(
        nodes
            .as_array()
            .cloned()
            .unwrap_or_default(),
    );
    json!({ "nodes": all })
}

#[test]
fn a_target_must_be_a_relative_path_inside_the_output_directory() -> Result<()> {
    let cases = [
        ("/x.csv", "is absolute"),
        ("\\x.csv", "is absolute"),
        ("../x.csv", "has a `..`"),
        ("out/../x.csv", "has a `..`"),
        ("C:", "has a `:`"),
        ("C:\\x.csv", "has a `:`"),
        ("c:x.csv", "has a `:`"),
        ("s3://bucket/x.csv", "has a `:`"),
        ("x.csv:hidden", "has a `:`"),
        ("", "names nothing"),
        (".", "names nothing"),
        ("./.", "names nothing"),
    ];
    let rule = "and must be a relative path in the output directory";
    for (target, wrong) in cases {
        let why = format!("the target `{target}` {wrong}, {rule}");
        for writer in [save, write, each] {
            let pipeline = checked(file(json!([writer("w", target)])))?;
            assert_eq!(fault(&pipeline, "w"), args_fault(&why), "{target}");
        }
    }
    Ok(())
}

#[test]
fn a_target_inside_polaroids_own_directory_is_refused() -> Result<()> {
    for target in [
        ".polaroid_run",
        ".Polaroid_Run/lock",
        "./.polaroid_run/staging/x.csv",
    ] {
        let why =
            format!("the target `{target}` is inside `.polaroid_run`, polaroid's own directory");
        for writer in [save, write, each] {
            let pipeline = checked(file(json!([writer("w", target)])))?;
            assert_eq!(fault(&pipeline, "w"), args_fault(&why), "{target}");
        }
    }
    // a name that only begins like it is fine
    let pipeline = checked(file(json!([save(
        "w",
        ".polaroid_runs/x.csv"
    )])))?;
    assert_eq!(fault(&pipeline, "w"), None);
    Ok(())
}

#[test]
fn two_targets_that_differ_only_in_case_a_dot_or_a_doubled_separator_are_one() -> Result<()> {
    let pipeline = checked(file(json!([
        save("one", "rows/x"),
        write("two", "ROWS\\x"),
        save("dot", "./a//b.csv"),
        write("doubled", "a/./b.csv"),
    ])))?;
    let clash = |target: &str, theirs: &str, other: &str| {
        args_fault(&format!(
            "its target `{target}` and the target `{theirs}` of `{other}` clash"
        ))
    };
    assert_eq!(fault(&pipeline, "one"), clash("rows/x", "ROWS\\x", "two"));
    assert_eq!(fault(&pipeline, "two"), clash("ROWS\\x", "rows/x", "one"));
    assert_eq!(
        fault(&pipeline, "dot"),
        clash("./a//b.csv", "a/./b.csv", "doubled")
    );
    Ok(())
}

#[test]
fn a_directory_target_and_a_target_inside_it_clash() -> Result<()> {
    let pipeline = checked(file(json!([
        save("outer", "plots"),
        write("inner", "plots/a.csv"),
        save("beside", "plots.csv"),
    ])))?;
    assert_eq!(
        fault(&pipeline, "outer"),
        args_fault("its target `plots` and the target `plots/a.csv` of `inner` clash")
    );
    assert_eq!(fault(&pipeline, "beside"), None);
    Ok(())
}

#[test]
fn a_writer_that_is_faulty_or_not_wired_or_reads_such_a_node_is_left_out() -> Result<()> {
    let pipeline = checked(file(json!([
        save("sound", "out.csv"),
        set(save("open", "out.csv"), "inputs", json!([null])),
        set(save("short", "out.csv"), "inputs", json!([])),
        set(save("below", "out.csv"), "inputs", json!(["gone/frame"])),
        set(save("faulty", "OUT.csv"), "with", json!({ "tax": 1 })),
        set(save("after", "out.csv"), "inputs", json!(["faulty/frame"])),
        set(save("next", "out.csv"), "inputs", json!(["open/frame"])),
    ])))?;
    assert_eq!(fault(&pipeline, "sound"), None);
    // an unwired writer, and one that reads it, is not sound: it is left out and has no fault
    for id in ["open", "short", "next"] {
        assert_eq!(fault(&pipeline, id), None, "{id}");
    }
    assert_eq!(
        fault(&pipeline, "after"),
        super::graph("reads 'faulty/frame', which is faulty")
    );
    assert_eq!(
        fault(&pipeline, "below"),
        super::graph("reads 'gone/frame', and there is no node 'gone'")
    );
    Ok(())
}

#[test]
fn two_uses_that_write_one_target_make_both_inner_writers_faulty() -> Result<()> {
    let export = json!({ "export": { "nodes": [
        node("in", "input", json!([])),
        set(node("write", "save_csv", json!(["in/frame"])), "args", json!({ "path": "x.csv" })),
    ] } });
    let pipeline = checked(json!({
        "nodes": [
            node("rows", "rows", json!([])),
            node("left", "export", json!(["rows/frame"])),
            node("right", "export", json!(["rows/frame"])),
        ],
        "groups": export,
    }))?;
    let clash = |other: &str| {
        args_fault(&format!(
            "its target `x.csv` and the target `x.csv` of `{other}` clash"
        ))
    };
    assert_eq!(fault(&pipeline, "left/write"), clash("right/write"));
    assert_eq!(fault(&pipeline, "right/write"), clash("left/write"));
    Ok(())
}
