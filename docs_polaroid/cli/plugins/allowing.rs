//! `allow` refused: no plugin beside the file, one `find` refused, and the user directory.

use std::fs::{self, File};

use super::{planted, polaroid};
use crate::{Result, Scratch};

#[test]
fn a_plugin_beside_the_file_that_find_refused_is_told_with_its_reason_by_allow_and_the_flag()
-> Result {
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    scratch.write("plant/plugins/tools/README", "tools")?;
    let line = format!(
        "`{}`: has no library and no groups: a plugin directory has one `.so` file, a directory \
         `groups`, or both\n",
        scratch
            .0
            .join("plant/plugins/tools")
            .display()
    );
    let said = polaroid(&scratch, &["allow", "plant.json", "tools"])?;
    assert_eq!((said.status, said.err.as_str()), (Some(3), line.as_str()));
    let checked = polaroid(
        &scratch,
        &[
            "check",
            "plant.json",
            "--allow",
            "tools",
        ],
    )?;
    assert_eq!((checked.status, checked.err), (Some(3), line));
    Ok(())
}

#[test]
fn allow_naming_no_plugin_beside_the_file_ends_with_2() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    let said = polaroid(&scratch, &["allow", "plant.json", "tools"])?;
    let none = "no plugin `tools` is beside `plant.json`\n";
    assert_eq!((said.status, said.err.as_str()), (Some(2), none));
    Ok(())
}

#[cfg(unix)]
#[test]
fn allow_ends_with_3_while_another_program_allows_and_when_the_user_directory_is_not_writable()
-> Result {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new()?;
    planted(&scratch)?;
    scratch.install("plant/plugins/utils")?;
    let user = scratch
        .0
        .join("user");
    let lock = File::create(scratch.write("user/allowed.lock", "")?)?;
    lock.try_lock()?;
    let locked = polaroid(&scratch, &["allow", "plant.json", "utils"])?;
    let busy = format!(
        "another program is changing what is allowed in `{}`: try again when it is done\n",
        user.display()
    );
    assert_eq!((locked.status, locked.err), (Some(3), busy));
    drop(lock);
    fs::remove_file(user.join("allowed.lock"))?;
    fs::set_permissions(&user, fs::Permissions::from_mode(0o500))?;
    let closed = polaroid(&scratch, &["allow", "plant.json", "utils"]);
    fs::set_permissions(&user, fs::Permissions::from_mode(0o700))?;
    let denied = format!(
        "cannot write `{}`: Permission denied (os error 13)\n",
        user.join("allowed.lock")
            .display()
    );
    assert_eq!(closed.map(|ran| (ran.status, ran.err))?, (Some(3), denied));
    Ok(())
}
