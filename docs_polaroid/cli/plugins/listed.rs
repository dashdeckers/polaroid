//! Plugins listed: `plugins` as JSON, refusals as lines, and no user directory.

use std::fs;

use serde_json::{Value, json};

use super::{planted, polaroid};
use crate::{Ran, Result, Scratch, node};

/// Returns the line of the plugins directory entry `My-Utils` beside `plant.json`, refused by name.
fn misnamed(scratch: &Scratch) -> String {
    let rule = "it has lower-case letters, digits and `_`, and starts with a letter";
    format!(
        "`{}`: `My-Utils` is not a plugin name: {rule}",
        scratch
            .0
            .join("plant/plugins/My-Utils")
            .display()
    )
}

#[test]
fn plugins_lists_as_json_what_a_check_would_load_and_what_not_and_why() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    scratch.install("user/plugins/utils")?;
    scratch.install("plant/plugins/copy")?;
    fs::create_dir_all(
        scratch
            .0
            .join("plant/plugins/My-Utils"),
    )?;
    let at = |relative: &str| {
        scratch
            .0
            .join(relative)
            .display()
            .to_string()
    };
    let utils = json!({ "name": "utils", "path": at("user/plugins/utils"), "state": "loaded" });
    let alone = polaroid(&scratch, &["plugins"])?;
    assert_eq!(
        (alone.status, alone.out),
        (Some(0), format!("{}\n", json!([utils])))
    );
    let copy = json!({ "name": "copy", "path": at("plant/plugins/copy"), "state": "not allowed",
        "reason": super::NOT_ALLOWED });
    let misnamed = json!({ "name": null, "path": at("plant/plugins/My-Utils"), "state": "refused",
        "reason": "`My-Utils` is not a plugin name: it has lower-case letters, digits and `_`, and \
                   starts with a letter" });
    let listed = Ran {
        status: Some(0),
        out: format!("{}\n", json!([copy, utils, misnamed])),
        err: String::new(),
    };
    assert_eq!(polaroid(&scratch, &["plugins", "plant.json"])?, listed);
    assert_eq!(polaroid(&scratch, &["plugins", "plant.json"])?, listed);
    polaroid(&scratch, &["allow", "plant.json", "copy"])?;
    let refused = json!({ "name": "copy", "path": at("plant/plugins/copy"), "state": "refused",
        "reason": "is named `copy`, but its library describes the plugin `utils`" });
    let printed: Value =
        serde_json::from_str(&polaroid(&scratch, &["plugins", "plant.json"])?.out)?;
    assert_eq!(printed, json!([refused, utils, misnamed]));
    let missing = polaroid(&scratch, &["plugins", "missing.json"])?;
    let unread = "missing.json: No such file or directory (os error 2)\n";
    assert_eq!(
        (missing.status, missing.out.as_str(), missing.err.as_str()),
        (Some(1), "", unread)
    );
    Ok(())
}

#[test]
fn refused_plugins_are_printed_with_their_reasons_by_check_and_run_and_not_by_hand_over() -> Result
{
    let scratch = Scratch::new()?;
    let table = node("rows", "table", json!([]), json!({ "rows": { "n": [1] } }));
    let save = node(
        "save",
        "write_csv",
        json!(["rows/frame"]),
        json!({ "path": "n.csv" }),
    );
    scratch.pipeline("plant/plant.json", json!({ "nodes": [table, save] }))?;
    fs::create_dir_all(
        scratch
            .0
            .join("plant/plugins/My-Utils"),
    )?;
    let line = format!("{}\n", misnamed(&scratch));
    let checked = polaroid(&scratch, &["check", "plant.json"])?;
    assert_eq!((checked.status, checked.err), (Some(0), line.clone()));
    let ran = polaroid(&scratch, &["run", "plant.json"])?;
    assert_eq!(ran.status, Some(0));
    assert!(
        ran.err
            .starts_with(&line)
    );
    let log = fs::read_to_string(
        scratch
            .0
            .join("plant/out/.polaroid_run/log"),
    )?;
    assert!(log.contains(&misnamed(&scratch)));
    let handed = polaroid(&scratch, &["hand-over", "plant.json"])?;
    assert_eq!(handed.status, Some(0));
    assert!(
        !handed
            .err
            .contains("My-Utils")
    );
    Ok(())
}

#[test]
fn without_a_user_directory_a_command_that_loads_plugins_ends_with_3_and_no_other() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    let why = "`relative` cannot be the user directory: it is not an absolute path\n";
    let failed = Ran {
        status: Some(3),
        out: String::new(),
        err: why.to_owned(),
    };
    let without = |arguments: &[&str]| -> Result<Ran> {
        let output = scratch
            .command("plant")?
            .env("POLAROID_USER_DIRECTORY", "relative")
            .args(arguments)
            .output()?;
        crate::ran(output)
    };
    for arguments in [
        &["check", "plant.json"][..],
        &["run", "plant.json"],
        &["plugins"],
        &["allow", "plant.json", "utils"],
    ] {
        assert_eq!(without(arguments)?, failed);
    }
    for arguments in [
        &["--help"][..],
        &["--version"],
        &["hand-over", "plant.json"],
    ] {
        assert_eq!(without(arguments)?.status, Some(0));
    }
    Ok(())
}
