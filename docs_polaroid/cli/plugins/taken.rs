//! No fallback: a link to nothing beside the file, as a plugin or as `plugins`, hides the user's.

use std::fs;

use super::{planted, polaroid};
use crate::{Result, Scratch};

#[cfg(unix)]
#[test]
fn a_link_to_nothing_beside_the_file_takes_its_name_so_check_and_run_stop_at_its_calls() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    scratch.install("user/plugins/utils")?;
    let (beside, user) = (
        scratch
            .0
            .join("plant/plugins/utils"),
        scratch
            .0
            .join("user/plugins/utils"),
    );
    fs::create_dir_all(
        scratch
            .0
            .join("plant/plugins"),
    )?;
    std::os::unix::fs::symlink(
        scratch
            .0
            .join("build/gone"),
        &beside,
    )?;
    let gone = "cannot be read: No such file or directory (os error 2)";
    let taken = format!(
        "is not used: the name `utils` is taken by `{}`",
        beside.display()
    );
    let fault = format!("w, at /exprs/0/Alias/0: `utils.zip_binary`: the plugin `utils` {gone}");
    let lines = format!(
        "`{}`: {gone}\n`{}`: {taken}\n{fault}\n",
        beside.display(),
        user.display()
    );
    let checked = polaroid(&scratch, &["check", "plant.json"])?;
    assert_eq!((checked.status, checked.err), (Some(1), lines));
    let ran = polaroid(&scratch, &["run", "plant.json"])?;
    assert_eq!(ran.status, Some(1));
    assert!(
        ran.err
            .ends_with(&format!("{fault}\n")),
        "{}",
        ran.err
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn plugins_beside_the_file_that_links_to_nothing_hides_the_users_so_check_and_run_stop() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    scratch.install("user/plugins/utils")?;
    let beside = scratch
        .0
        .join("plant/plugins");
    std::os::unix::fs::symlink(
        scratch
            .0
            .join("build/gone"),
        &beside,
    )?;
    let line = format!(
        "`{}`: cannot be read: No such file or directory (os error 2)",
        beside.display()
    );
    let fault = "w, at /exprs/0/Alias/0: no plugin `utils` with functions is found";
    let checked = polaroid(&scratch, &["check", "plant.json"])?;
    assert_eq!(
        (checked.status, checked.err),
        (Some(1), format!("{line}\n{fault}\n"))
    );
    let ran = polaroid(&scratch, &["run", "plant.json"])?;
    assert_eq!(
        (ran.status, ran.err),
        (Some(1), format!("{line}\n{fault}\n"))
    );
    Ok(())
}
