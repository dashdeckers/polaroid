//! Targets: two writers of one file, and a node that reads what another writes.

mod sources;

use serde_json::{Result, Value, json};

use super::{args_fault, checked, fault, node, set};

/// Returns a sink `id` that writes what `rows` gives to `path`.
fn save(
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

/// Returns a source `id` that reads the file or the pattern `path`.
fn scan(
    id: &str,
    path: &str,
) -> Value {
    set(node(id, "scan", json!([])), "args", json!({ "path": path }))
}

/// Returns the nodes of a file: rows to write, then `nodes`.
fn file(nodes: Value) -> Value {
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
fn two_writers_of_one_target_or_one_inside_another_are_both_faulty() -> Result<()> {
    let pipeline = checked(file(json!([
        save("one", "out/x"),
        write("two", "OUT\\x"),
        save("outer", "./plots"),
        write("inner", "plots/day/a.csv"),
        save("apart", "../elsewhere"),
    ])))?;
    let clash = |target: &str, theirs: &str, other: &str| {
        args_fault(&format!(
            "its target `{target}` and the target `{theirs}` of `{other}` clash"
        ))
    };
    assert_eq!(fault(&pipeline, "one"), clash("out/x", "OUT\\x", "two"));
    assert_eq!(fault(&pipeline, "two"), clash("OUT\\x", "out/x", "one"));
    assert_eq!(
        fault(&pipeline, "outer"),
        clash("./plots", "plots/day/a.csv", "inner")
    );
    assert_eq!(
        fault(&pipeline, "inner"),
        clash("plots/day/a.csv", "./plots", "outer")
    );
    assert_eq!(fault(&pipeline, "apart"), None);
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
    // a node that reads a faulty or an unwired node is not sound, so it is left out too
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
        set(node("write", "save_csv", json!(["in/frame"])), "args", json!({ "path": "out/x" })),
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
            "its target `out/x` and the target `out/x` of `{other}` clash"
        ))
    };
    assert_eq!(fault(&pipeline, "left/write"), clash("right/write"));
    assert_eq!(fault(&pipeline, "right/write"), clash("left/write"));
    Ok(())
}
