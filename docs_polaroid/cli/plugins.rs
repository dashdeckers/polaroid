//! Plugins: which load by themselves, which wait to be allowed, and what their calls then say.

mod allowing;
mod groups;
mod listed;
#[cfg(target_os = "linux")]
mod loads;
mod taken;
mod written;

use std::fs::{self, OpenOptions};
use std::io::Write;

use serde_json::json;

use crate::{Ran, Result, Scratch, node};

/// Writes `plant/plant.json`: a table `trips` of lists of floats, and `w`, which calls `utils`.
fn planted(scratch: &Scratch) -> Result {
    let rows = json!([{ "stops": [1.5, 2.0] }, { "stops": [3.0] }]);
    let stops = json!({ "Column": "stops" });
    let call = json!({ "$kernel": "utils.zip_binary", "inputs": [stops, stops],
        "kwargs": { "op": "add" } });
    let exprs = json!({ "exprs": [{ "Alias": [call, "twice"] }] });
    let nodes = json!([
        node("trips", "table", json!([]), json!({ "rows": rows })),
        node("w", "with_columns", json!(["trips/frame"]), exprs),
    ]);
    scratch.pipeline("plant/plant.json", json!({ "nodes": nodes }))?;
    Ok(())
}

/// Returns what `check` prints when `utils` is loaded: the columns, `twice` among them.
fn loaded() -> Ran {
    let floats = json!(["stops", "list[f64]"]);
    let columns = json!({ "trips/frame": [floats], "w/frame": [floats, ["twice", "list[f64]"]] });
    let printed = json!({ "faults": [], "incomplete": [], "columns": columns });
    Ran {
        status: Some(0),
        out: format!("{printed}\n"),
        err: String::new(),
    }
}

/// The reason of a plugin beside the pipeline file that is not allowed, as a refusal says it.
const NOT_ALLOWED: &str = "is beside the pipeline file and not allowed: a person allows it by \
                           \"load\" under Plugins in the window, or with `polaroid allow`, or for \
                           one command with `--allow`";

/// Returns the line of `utils` beside `plant.json`, not allowed.
fn not_allowed(scratch: &Scratch) -> String {
    let directory = scratch
        .0
        .join("plant/plugins/utils");
    format!("`{}`: {NOT_ALLOWED}", directory.display())
}

/// Returns the fault of `w`'s call of `utils` when the plugin beside the file is not allowed.
fn waiting() -> String {
    format!("w, at /exprs/0/Alias/0: `utils.zip_binary`: the plugin `utils` {NOT_ALLOWED}")
}

/// Returns what `polaroid <arguments>` printed, started in `plant`.
fn polaroid(
    scratch: &Scratch,
    arguments: &[&str],
) -> Result<Ran> {
    scratch.polaroid("plant", arguments)
}

#[test]
fn a_plugin_in_the_user_directory_loads_by_itself() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    scratch.install("user/plugins/utils")?;
    assert_eq!(polaroid(&scratch, &["check", "plant.json"])?, loaded());
    let said = polaroid(&scratch, &["allow", "plant.json", "utils"])?;
    let itself = format!(
        "`utils` loads by itself from `{}`\n",
        scratch
            .0
            .join("user/plugins")
            .display()
    );
    assert_eq!((said.status, said.err), (Some(0), itself));
    Ok(())
}

#[test]
fn a_plugin_beside_the_pipeline_is_found_and_not_loaded_until_allowed_and_its_calls_say_so()
-> Result {
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    scratch.install("plant/plugins/utils")?;
    let checked = polaroid(&scratch, &["check", "plant.json"])?;
    let lines = format!("{}\n{}\n", not_allowed(&scratch), waiting());
    assert_eq!((checked.status, checked.err), (Some(1), lines));
    Ok(())
}

#[test]
fn the_plugin_beside_the_pipeline_takes_its_name_before_the_users_allowed_or_not() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    scratch.install("user/plugins/utils")?;
    scratch.install("plant/plugins/utils")?;
    let checked = polaroid(&scratch, &["check", "plant.json"])?;
    let (user, beside) = (
        scratch
            .0
            .join("user/plugins/utils"),
        scratch
            .0
            .join("plant/plugins/utils"),
    );
    let taken = format!(
        "`{}`: is not used: the name `utils` is taken by `{}`",
        user.display(),
        beside.display()
    );
    let lines = format!("{}\n{taken}\n{}\n", not_allowed(&scratch), waiting());
    assert_eq!((checked.status, checked.err), (Some(1), lines));
    Ok(())
}

#[cfg(unix)]
#[test]
fn allow_remembers_the_library_by_its_real_path_for_every_file_and_later_commands_load_it() -> Result
{
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    let library = scratch.install("build/utils")?;
    let link = scratch
        .0
        .join("plant/plugins/utils/libpolaroid_utils.so");
    fs::create_dir_all(
        link.parent()
            .ok_or("a library has a directory")?,
    )?;
    std::os::unix::fs::symlink(&library, &link)?;
    let said = polaroid(&scratch, &["allow", "plant.json", "utils"])?;
    let allowed = format!(
        "the library `{}` is allowed for every pipeline file that reaches it, until it changes\n",
        library
            .canonicalize()?
            .display()
    );
    assert_eq!((said.status, said.err), (Some(0), allowed));
    assert_eq!(polaroid(&scratch, &["check", "plant.json"])?, loaded());
    Ok(())
}

#[test]
fn a_replaced_library_is_not_allowed_until_it_is_allowed_again() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    let library = scratch.install("plant/plugins/utils")?;
    polaroid(&scratch, &["allow", "plant.json", "utils"])?;
    fs::remove_file(&library)?;
    fs::copy(crate::utils()?, &library)?;
    OpenOptions::new()
        .append(true)
        .open(&library)?
        .write_all(b"another byte")?;
    let checked = polaroid(&scratch, &["check", "plant.json"])?;
    assert_eq!(checked.status, Some(1));
    assert!(
        checked
            .err
            .ends_with(&format!("{}\n", waiting()))
    );
    polaroid(&scratch, &["allow", "plant.json", "utils"])?;
    assert_eq!(polaroid(&scratch, &["check", "plant.json"])?, loaded());
    Ok(())
}

#[test]
fn the_allow_flag_loads_a_plugin_for_one_command_and_remembers_nothing() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    let wrong = polaroid(
        &scratch,
        &[
            "check",
            "plant.json",
            "--allow",
            "tools",
        ],
    )?;
    let none = "no plugin `tools` is beside `plant.json`\n";
    assert_eq!((wrong.status, wrong.err.as_str()), (Some(2), none));
    scratch.install("plant/plugins/utils")?;
    let allowed = polaroid(
        &scratch,
        &[
            "check",
            "--allow",
            "utils",
            "plant.json",
        ],
    )?;
    assert_eq!(allowed, loaded());
    let wrong = polaroid(
        &scratch,
        &[
            "check",
            "plant.json",
            "--allow",
            "tools",
        ],
    )?;
    let found = "no plugin `tools` is beside `plant.json`; found: `utils`\n";
    assert_eq!((wrong.status, wrong.err.as_str()), (Some(2), found));
    assert!(
        !scratch
            .0
            .join("user/allowed.json")
            .exists()
    );
    let checked = polaroid(&scratch, &["check", "plant.json"])?;
    assert_eq!(checked.status, Some(1));
    Ok(())
}

#[test]
fn a_damaged_allowed_json_allows_nothing_and_allow_does_not_write_over_it() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    scratch.install("plant/plugins/utils")?;
    let file = scratch.write("user/allowed.json", "nope")?;
    let unread = format!(
        "`{}` does not read: expected ident at line 1 column 2",
        file.display()
    );
    let line =
        format!("{unread}; no plugin beside a pipeline is allowed until it is fixed or deleted\n");
    let checked = polaroid(&scratch, &["check", "plant.json"])?;
    assert_eq!(checked.status, Some(1));
    assert!(
        checked
            .err
            .starts_with(&line)
    );
    let listed = polaroid(&scratch, &["plugins", "plant.json"])?;
    assert_eq!((listed.status, listed.err), (Some(0), line));
    let said = polaroid(&scratch, &["allow", "plant.json", "utils"])?;
    assert_eq!((said.status, said.err), (Some(3), format!("{unread}\n")));
    assert_eq!(fs::read_to_string(&file)?, "nope");
    Ok(())
}
