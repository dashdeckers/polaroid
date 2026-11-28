//! Loads as the dynamic loader sees them: no command loads a plugin that is not allowed.

use std::fs;

use super::planted;
use crate::{Result, Scratch};

/// Returns what glibc's loader wrote of the files it loaded while `polaroid <arguments>` ran.
fn loader(
    scratch: &Scratch,
    name: &str,
    arguments: &[&str],
) -> Result<String> {
    let directory = scratch
        .0
        .join("ld")
        .join(name);
    fs::create_dir_all(&directory)?;
    scratch
        .command("plant")?
        .env("LD_DEBUG", "files")
        .env("LD_DEBUG_OUTPUT", directory.join("ld"))
        .args(arguments)
        .output()?;
    let mut said = String::new();
    for entry in fs::read_dir(&directory)? {
        said.push_str(&fs::read_to_string(entry?.path())?);
    }
    Ok(said)
}

#[cfg(target_os = "linux")]
#[test]
fn no_command_loads_a_plugin_beside_the_file_that_is_not_allowed_and_check_loads_the_users_own()
-> Result {
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    let own = scratch.install("user/plugins/utils")?;
    scratch.install("plant/plugins/copy")?;
    let beside = scratch
        .0
        .join("plant/plugins")
        .display()
        .to_string();
    let checked = loader(&scratch, "check", &["check", "plant.json"])?;
    assert!(
        checked.contains(
            &own.display()
                .to_string()
        )
    );
    assert!(!checked.contains(&beside));
    for (name, arguments) in [
        ("run", &["run", "plant.json"][..]),
        ("plugins", &["plugins", "plant.json"]),
        ("hand-over", &["hand-over", "plant.json"]),
        ("allow", &["allow", "plant.json", "copy"]),
    ] {
        assert!(!loader(&scratch, name, arguments)?.contains(&beside));
    }
    Ok(())
}
