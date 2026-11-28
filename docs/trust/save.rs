//! Allowing: one read, hash and save under a lock, written whole and never through a link.

use std::fs::{self, File};

use serde_json::json;

use crate::allowed::LIBRARY;
use crate::{Result, Scratch};

#[test]
fn allowing_replaces_the_file_whole_and_leaves_no_new_file_behind() -> Result {
    let scratch = Scratch::new()?;
    let tools = scratch.write(LIBRARY, "tools")?;
    let other = scratch.write("plant/plugins/other/libother.so", "other")?;
    let user = scratch.user()?;
    scratch.write("user/allowed.json.new", "half a file, left by a crash")?;
    user.allow(&tools)?;
    user.allow(&other)?;
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(scratch.path("user/allowed.json"))?)?;
    let real = |path: &std::path::Path| {
        path.canonicalize()
            .map(|real| {
                real.display()
                    .to_string()
            })
    };
    let hash = |text: &str| {
        blake3::hash(text.as_bytes())
            .to_hex()
            .to_string()
    };
    let expected = json!({ real(&tools)?: hash("tools"), real(&other)?: hash("other") });
    assert_eq!(saved, expected);
    assert!(
        !scratch
            .path("user/allowed.json.new")
            .exists()
    );
    Ok(())
}

#[test]
fn allowing_keeps_every_permission_saved_since_another_read() -> Result {
    let scratch = Scratch::new()?;
    let tools = scratch.write(LIBRARY, "tools")?;
    let other = scratch.write("plant/plugins/other/libother.so", "other")?;
    let early = scratch.allowed()?;
    scratch
        .user()?
        .allow(&tools)?;
    scratch
        .user()?
        .allow(&other)?;
    let now = scratch.allowed()?;
    assert!(now.allows(&tools) && now.allows(&other));
    assert!(!early.allows(&tools) && !early.allows(&other));
    Ok(())
}

#[test]
fn while_another_program_allows_allowing_is_refused_and_writes_nothing() -> Result {
    let scratch = Scratch::new()?;
    let tools = scratch.write(LIBRARY, "tools")?;
    let user = scratch.user()?;
    fs::create_dir(scratch.path("user"))?;
    let lock = File::create(scratch.path("user/allowed.lock"))?;
    lock.try_lock()?;
    let why = format!(
        "another program is changing what is allowed in `{}`: try again when it is done",
        user.directory()
            .display()
    );
    assert_eq!(user.allow(&tools), Err(why));
    assert!(
        !scratch
            .path("user/allowed.json")
            .exists()
    );
    drop(lock);
    user.allow(&tools)?;
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_link_or_a_directory_at_the_new_file_is_never_written_through() -> Result {
    use std::os::unix::fs::symlink;
    let scratch = Scratch::new()?;
    let tools = scratch.write(LIBRARY, "tools")?;
    let user = scratch.user()?;
    let victim = scratch.write("victim.txt", "precious")?;
    let new = scratch.path("user/allowed.json.new");
    fs::create_dir(scratch.path("user"))?;
    symlink(&victim, &new)?;
    user.allow(&tools)?;
    assert_eq!(fs::read_to_string(&victim)?, "precious");
    assert!(
        !fs::symlink_metadata(scratch.path("user/allowed.json"))?
            .file_type()
            .is_symlink()
    );
    fs::create_dir(&new)?;
    let why = "Is a directory (os error 21)";
    let why = format!("cannot write `{}`: {why}", new.display());
    assert_eq!(user.allow(&tools), Err(why));
    Ok(())
}

#[cfg(unix)]
#[test]
fn allowing_makes_the_user_directory_and_one_it_cannot_write_is_an_error() -> Result {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new()?;
    let tools = scratch.write(LIBRARY, "tools")?;
    let user = scratch.user()?;
    user.allow(&tools)?;
    let directory = scratch.path("user");
    assert!(directory.is_dir());
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o555))?;
    let allowed = user.allow(&tools);
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o755))?;
    let new = directory.join("allowed.json.new");
    let why = format!(
        "cannot write `{}`: Permission denied (os error 13)",
        new.display()
    );
    assert_eq!(allowed, Err(why));
    Ok(())
}
