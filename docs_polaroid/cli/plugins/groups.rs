//! Groups of plugins: used without a load, beside the file first, listed, and their faults told.

use std::fs;

use serde_json::{Value, json};

use super::polaroid;
use crate::{Result, Scratch, node};

/// Writes the group file `pick` of the plugin directory `plugin`, which keeps the column `column`.
fn pick(
    scratch: &Scratch,
    plugin: &str,
    column: &str,
) -> Result {
    let nodes = json!([
        { "id": "rows", "block": "input" },
        node("kept", "select", json!(["rows/frame"]), json!({ "exprs": [{ "Column": column }] })),
        { "id": "frame", "block": "output", "inputs": ["kept/frame"] },
    ]);
    let group = json!({ "polars": polars::VERSION, "nodes": nodes });
    scratch.write(&format!("{plugin}/groups/pick.json"), &group.to_string())?;
    Ok(())
}

/// Writes `plant/plant.json`: a table of `a` and `b`, the use `s` of `block`, and a CSV of it.
fn used(
    scratch: &Scratch,
    block: &str,
) -> Result {
    let rows = json!({ "rows": { "a": [1], "b": [2] } });
    let nodes = json!([
        node("t", "table", json!([]), rows),
        { "id": "s", "block": block, "inputs": ["t/frame"] },
        node("save", "write_csv", json!(["s/frame"]), json!({ "path": "s.csv" })),
    ]);
    scratch.pipeline("plant/plant.json", json!({ "nodes": nodes }))?;
    Ok(())
}

#[test]
fn a_group_beside_the_file_is_used_without_a_permission_and_replaces_the_users_of_its_name()
-> Result {
    let scratch = Scratch::new()?;
    pick(&scratch, "user/plugins/kit", "a")?;
    pick(&scratch, "plant/plugins/kit", "b")?;
    used(&scratch, "kit.pick")?;
    let checked = polaroid(&scratch, &["check", "plant.json"])?;
    let printed: Value = serde_json::from_str(&checked.out)?;
    let kept = printed.pointer("/columns/s~1frame~1frame");
    assert_eq!(kept, Some(&json!([["b", "i64"]])));
    let taken = format!(
        "`{}`: is not used: the name `kit` is taken by `{}`\n",
        scratch
            .0
            .join("user/plugins/kit")
            .display(),
        scratch
            .0
            .join("plant/plugins/kit")
            .display()
    );
    assert_eq!((checked.status, checked.err), (Some(0), taken));
    assert_eq!(polaroid(&scratch, &["run", "plant.json"])?.status, Some(0));
    let written = fs::read_to_string(
        scratch
            .0
            .join("plant/out/s.csv"),
    )?;
    assert_eq!(written, "b\n2\n");
    Ok(())
}

#[test]
fn a_missing_plugin_a_missing_group_and_a_fault_inside_a_group_are_told_at_the_use() -> Result {
    let scratch = Scratch::new()?;
    pick(&scratch, "plant/plugins/kit", "z")?;
    for (block, why) in [
        ("gone.pick", "s: no plugin is called `gone`"),
        ("kit.nope", "s: the plugin `kit` has no group `nope`"),
        (
            "kit.pick",
            "s/kept, at /exprs/0: Polars cannot tell its columns: not found: unable to find column \
             \"z\"",
        ),
    ] {
        used(&scratch, block)?;
        let checked = polaroid(&scratch, &["check", "plant.json"])?;
        assert_eq!(checked.status, Some(1), "{block}");
        assert!(
            checked
                .err
                .contains(why),
            "{block}: {}",
            checked.err
        );
        let ran = polaroid(&scratch, &["run", "plant.json"])?;
        assert_eq!(ran.status, Some(1), "{block}");
        assert!(
            ran.err
                .contains(why),
            "{block}: {}",
            ran.err
        );
    }
    Ok(())
}

#[test]
fn plugins_lists_the_groups_of_each_plugin_a_plugin_of_groups_alone_and_a_refused_group_file()
-> Result {
    let scratch = Scratch::new()?;
    used(&scratch, "kit.pick")?;
    scratch.install("user/plugins/utils")?;
    pick(&scratch, "user/plugins/utils", "a")?;
    pick(&scratch, "plant/plugins/kit", "a")?;
    let bad = scratch.write("plant/plugins/kit/groups/broken.json", "{")?;
    let at = |relative: &str| {
        scratch
            .0
            .join(relative)
            .display()
            .to_string()
    };
    let utils = json!({ "name": "utils", "path": at("user/plugins/utils"), "state": "loaded",
        "groups": ["pick"] });
    let kit = json!({ "name": "kit", "path": at("plant/plugins/kit"), "state": "no library",
        "groups": ["pick"] });
    let listed = polaroid(&scratch, &["plugins", "plant.json"])?;
    let printed: Value = serde_json::from_str(&listed.out)?;
    let entries = printed
        .as_array()
        .ok_or("no list")?;
    assert_eq!(entries.get(..2), Some(&[kit, utils][..]));
    let refused = entries
        .get(2)
        .ok_or("no refusal")?;
    assert_eq!(
        refused.get("path"),
        Some(&json!(
            bad.display()
                .to_string()
        ))
    );
    assert_eq!(refused.get("state"), Some(&json!("refused")));
    let checked = polaroid(&scratch, &["check", "plant.json"])?;
    assert!(
        checked
            .err
            .contains(&format!("`{}`: does not read", bad.display()))
    );
    let said = polaroid(&scratch, &["allow", "plant.json", "kit"])?;
    let alone = "the plugin `kit` has no library to allow: its groups are used without one\n";
    assert_eq!((said.status, said.err.as_str()), (Some(2), alone));
    Ok(())
}

#[test]
fn a_plugin_of_groups_alone_beside_the_file_takes_the_users_name_and_a_call_of_it_names_its_directory()
-> Result {
    let scratch = Scratch::new()?;
    super::planted(&scratch)?;
    scratch.install("user/plugins/utils")?;
    pick(&scratch, "plant/plugins/utils", "stops")?;
    let at = |relative: &str| {
        scratch
            .0
            .join(relative)
            .display()
            .to_string()
    };
    let (user, beside) = (at("user/plugins/utils"), at("plant/plugins/utils"));
    let taken = format!("`{user}`: is not used: the name `utils` is taken by `{beside}`");
    let call = format!(
        "w, at /exprs/0/Alias/0: `utils.zip_binary`: the plugin `utils` has no library in `{beside}`"
    );
    let checked = polaroid(&scratch, &["check", "plant.json"])?;
    assert_eq!(
        (checked.status, checked.err),
        (Some(1), format!("{taken}\n{call}\n"))
    );
    Ok(())
}
