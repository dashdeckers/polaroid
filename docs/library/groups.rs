//! Groups of plugins when finding: one JSON file each in `groups`, read under its name, never run.

use std::collections::BTreeMap;

use polaroid_library::Found;
use serde_json::{Value, json};

use crate::{Result, Scratch, UTILS, names, refused};

/// Returns a group file for this Polars whose filter keeps the rows where `$keep` is true.
pub(crate) fn keep() -> Value {
    keeping(json!({ "$arg": "keep" }))
}

/// Returns a group file for this version of Polars whose filter keeps the rows by `predicate`.
pub(crate) fn keeping(predicate: Value) -> Value {
    json!({
        "polars": polars::VERSION,
        "nodes": [
            { "id": "rows", "block": "input" },
            { "id": "kept", "block": "filter", "inputs": ["rows/frame"],
              "args": { "predicates": [predicate] } },
            { "id": "frame", "block": "output", "inputs": ["kept/frame"] },
        ],
    })
}

/// Returns the groups found of each plugin, as the names of its groups.
fn groups(found: &Found) -> BTreeMap<&str, Vec<&str>> {
    found
        .plugins
        .iter()
        .map(|plugin| {
            let names = plugin
                .groups()
                .iter()
                .map(|(name, _)| name.as_str())
                .collect();
            (plugin.name(), names)
        })
        .collect()
}

#[test]
fn a_plugin_directory_may_have_groups_and_no_library_and_is_then_a_plugin_with_no_library() -> Result
{
    let scratch = Scratch::new()?;
    scratch.write("first/plugins/kit/groups/keep.json", keep().to_string())?;
    let found = scratch.find();
    assert_eq!(groups(&found), BTreeMap::from([("kit", vec!["keep"])]));
    let kit = found
        .plugins
        .first()
        .ok_or("a plugin is found")?;
    assert_eq!(kit.directory(), scratch.path("first/plugins/kit"));
    let file = scratch.path("first/plugins/kit/groups/keep.json");
    assert_eq!((kit.library(), kit.file("keep")), (None, file));
    let loaded = kit
        .load()
        .map(|loaded| {
            loaded
                .kernels()
                .len()
        });
    assert_eq!(loaded, Ok(0));
    assert_eq!(found.refused, []);
    Ok(())
}

#[test]
fn each_group_file_is_read_under_its_name_in_name_order_beside_a_library() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    for file in [
        "split.json",
        "between.json",
        "pick.json",
    ] {
        scratch.write(
            &format!("first/plugins/utils/groups/{file}"),
            keep().to_string(),
        )?;
    }
    let found = scratch.find();
    assert_eq!(names(&found), ["utils"]);
    assert_eq!(
        groups(&found),
        BTreeMap::from([("utils", vec!["between", "pick", "split"])])
    );
    let (_, group) = found
        .plugins
        .first()
        .and_then(|plugin| {
            plugin
                .groups()
                .first()
        })
        .ok_or("a group is found")?;
    assert_eq!(group.nodes.len(), 3);
    Ok(())
}

#[test]
fn a_group_file_that_does_not_read_is_refused_alone_and_the_rest_is_kept() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    let mut old = keep();
    old["polars"] = json!("0.54.0");
    let twice = format!(
        r#"{{"polars": "{}", "nodes": [], "nodes": []}}"#,
        polars::VERSION
    );
    let files = [
        ("a_text.json", "a text".to_owned()),
        ("b_field.json", r#"{"nodez": []}"#.to_owned()),
        ("c_twice.json", twice),
        ("d_old.json", old.to_string()),
        ("Sample.json", keep().to_string()),
        ("keep.json", keep().to_string()),
    ];
    for (file, text) in &files {
        scratch.write(&format!("first/plugins/utils/groups/{file}"), text)?;
    }
    let found = scratch.find();
    assert_eq!(names(&found), ["utils"]);
    assert_eq!(groups(&found), BTreeMap::from([("utils", vec!["keep"])]));
    let old = format!(
        "is for Polars 0.54.0, and this is Polars {}",
        polars::VERSION
    );
    let expected: Vec<_> = [
        ("Sample.json", "`Sample` is not a group name: it has lower-case letters, digits and `_`, and starts with a letter"),
        ("a_text.json", "does not read: line 1, column 1: expected value"),
        ("b_field.json", "does not read: line 1, column 8: unknown field `nodez`, expected one of `polars`, `defaults`, `nodes`"),
        ("c_twice.json", "does not read: line 1, column 41: the key `nodes` is there twice"),
        ("d_old.json", &old),
    ]
    .iter()
    .map(|(file, reason)| {
        let path = scratch.path(&format!("first/plugins/utils/groups/{file}"));
        refused(path, reason, Some("utils"))
    })
    .collect();
    assert_eq!(found.refused, expected);
    Ok(())
}

#[test]
fn files_in_groups_that_are_no_json_hidden_ones_and_directories_are_passed_over() -> Result {
    let scratch = Scratch::new()?;
    scratch.write("first/plugins/kit/groups/README", "not a group")?;
    scratch.write("first/plugins/kit/groups/keep.JSON", "not this group")?;
    scratch.write("first/plugins/kit/groups/.keep.json", "hidden")?;
    scratch.write(
        "first/plugins/kit/groups/inner.json/keep.json",
        keep().to_string(),
    )?;
    scratch.write("first/plugins/kit/groups/keep.json", keep().to_string())?;
    let found = scratch.find();
    assert_eq!(groups(&found), BTreeMap::from([("kit", vec!["keep"])]));
    assert_eq!(found.refused, []);
    Ok(())
}

#[test]
fn with_one_name_in_both_plugins_directories_the_groups_of_the_second_are_not_read() -> Result {
    let scratch = Scratch::new()?;
    scratch.write("first/plugins/kit/groups/keep.json", keep().to_string())?;
    scratch.write("second/plugins/kit/groups/other.json", keep().to_string())?;
    scratch.write("second/plugins/kit/groups/broken.json", "a text")?;
    let found = scratch.find();
    assert_eq!(groups(&found), BTreeMap::from([("kit", vec!["keep"])]));
    let taken = format!(
        "is not used: the name `kit` is taken by `{}`",
        scratch
            .path("first/plugins/kit")
            .display()
    );
    let second = refused(scratch.path("second/plugins/kit"), &taken, Some("kit"));
    assert_eq!(found.refused, [second]);
    Ok(())
}

#[test]
fn a_group_file_that_links_to_a_megabyte_that_is_not_json_is_refused_at_its_first_byte() -> Result {
    let scratch = Scratch::new()?;
    scratch.write("large", vec![0xff; 1 << 20])?;
    let large = scratch.path("large");
    let link = scratch.path("first/plugins/kit/groups/large.json");
    scratch.write("first/plugins/kit/groups/keep.json", keep().to_string())?;
    std::os::unix::fs::symlink(&large, &link)?;
    let found = scratch.find();
    assert_eq!(groups(&found), BTreeMap::from([("kit", vec!["keep"])]));
    let why = "does not read: line 1, column 1: expected value";
    assert_eq!(
        found.refused,
        [refused(
            link,
            why,
            Some("kit")
        )]
    );
    Ok(())
}
