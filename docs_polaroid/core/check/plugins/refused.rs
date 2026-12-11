//! The faults of groups of plugins: each at the use or under it, with the group's name first.

use polaroid_core::Stage;
use serde_json::{Result, json};

use super::{file, keeps, kit, plugged};
use crate::check::{args_fault, fault, graph, node, order, reads, set};

#[test]
fn a_missing_plugin_and_a_missing_group_are_faults_of_the_node_that_names_them_which_keeps_its_wires()
-> Result<()> {
    for (block, why) in [
        ("gone.keep", "no plugin is called `gone`"),
        ("kit.gone", "the plugin `kit` has no group `gone`"),
    ] {
        let pipeline = plugged(file(block, json!({})), kit())?;
        assert_eq!(fault(&pipeline, "s"), args_fault(why));
        assert_eq!(reads(&pipeline, "s"), [Some("a/frame".to_owned())]);
        assert_eq!(order(&pipeline), "a s top");
        assert_eq!(
            fault(&pipeline, "top"),
            graph("reads 's/frame', which is faulty")
        );
    }
    Ok(())
}

#[test]
fn a_circle_of_groups_of_plugins_makes_the_use_that_closes_it_faulty() -> Result<()> {
    let groups = json!({
        "a": { "nodes": [node("b", "kit.b", json!([]))] },
        "b": { "nodes": [node("a", "kit.a", json!([]))] },
    });
    let pipeline = plugged(json!({ "nodes": [node("s", "kit.a", json!([]))] }), groups)?;
    assert_eq!(order(&pipeline), "s s/b s/b/a");
    assert_eq!(
        fault(&pipeline, "s/b/a"),
        graph("`kit.a` uses `kit.b`, which uses `kit.a`")
    );
    Ok(())
}

#[test]
fn a_group_of_a_plugin_with_two_nodes_of_one_id_is_a_fault_of_each_use_and_is_not_unfolded()
-> Result<()> {
    let groups = json!({ "twice": { "nodes": [
        node("keep", "filter", json!([])),
        node("keep", "filter", json!([])),
    ] } });
    let pipeline = plugged(
        json!({ "nodes": [
            node("one", "kit.twice", json!([])),
            node("two", "kit.twice", json!([])),
        ] }),
        groups,
    )?;
    assert_eq!(order(&pipeline), "one two");
    for id in ["one", "two"] {
        assert_eq!(
            fault(&pipeline, id),
            graph("`kit.twice`: two nodes have the id `keep`")
        );
    }
    Ok(())
}

#[test]
fn a_group_of_a_plugin_that_calls_a_library_by_its_path_is_refused_at_each_use_and_not_unfolded()
-> Result<()> {
    let call = json!({ "Function": {
        "input": [{ "Column": "n" }],
        "function": { "FfiPlugin": { "flags": {}, "lib": "/tmp/any.so", "symbol": "s", "kwargs": [] } },
    } });
    let why = "`kit.ffi`: the group calls a library by its path with `FfiPlugin`, and a group may load none";
    let mut defaulted = keeps(json!({ "$arg": "keep" }));
    defaulted["defaults"] = json!({ "keep": call });
    let mut switched = keeps(json!({ "Column": "n" }));
    switched["nodes"][1]["enabled"] = call.clone();
    let mut given = keeps(json!({ "Column": "n" }));
    given["nodes"][1] = set(
        node("kept", "kit.keep", json!(["rows/frame"])),
        "with",
        json!({ "keep": call }),
    );
    for group in [
        keeps(call.clone()),
        defaulted,
        switched,
        given,
    ] {
        let mut groups = json!({ "ffi": group });
        groups["keep"] = keeps(json!({ "$arg": "keep" }));
        let pipeline = plugged(file("kit.ffi", json!({})), groups)?;
        assert_eq!(order(&pipeline), "a s top");
        assert_eq!(fault(&pipeline, "s"), graph(why));
        let holes = pipeline
            .holes(&"kit.ffi".into())
            .and_then(|holes| holes.err())
            .map(|fault| fault.why.clone());
        assert_eq!(holes.as_deref(), why.strip_prefix("`kit.ffi`: "));
    }
    Ok(())
}

#[test]
fn a_mistake_inside_a_group_of_a_plugin_is_a_fault_of_each_use_after_the_groups_name() -> Result<()>
{
    let both = json!({ "nodes": [
        set(node("f", "filter", json!([])), "args", json!({ "predicates": [{ "$arg": "x" }] })),
        set(node("g", "scan", json!([])), "args", json!({ "path": { "$arg": "x" } })),
    ] });
    let pipeline = plugged(
        json!({ "nodes": [node("s", "kit.both", json!([]))] }),
        json!({ "both": both }),
    )?;
    let why = "`kit.both`: `$x` stands where an expression is taken, and where text";
    assert_eq!(fault(&pipeline, "s"), Some((Stage::Args, why.to_owned())));
    Ok(())
}

#[test]
fn a_group_of_a_plugin_that_uses_itself_is_a_fault_of_the_use_and_of_the_node_that_uses_it()
-> Result<()> {
    let groups = json!({ "a": { "nodes": [node("b", "kit.a", json!([]))] } });
    let pipeline = plugged(json!({ "nodes": [node("s", "kit.a", json!([]))] }), groups)?;
    assert_eq!(order(&pipeline), "s s/b");
    assert_eq!(
        fault(&pipeline, "s"),
        args_fault("`kit.a`: `kit.a` uses `kit.a`")
    );
    assert_eq!(fault(&pipeline, "s/b"), graph("`kit.a` uses `kit.a`"));
    Ok(())
}
