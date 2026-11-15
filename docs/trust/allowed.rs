//! The libraries a person allowed: each by its real path with its size and time, and saved whole.

use std::fs;
use std::time::{Duration, UNIX_EPOCH};

use serde_json::json;

use crate::{Result, Scratch, time, touch};

/// The library of a plugin beside a pipeline, as the tests place it.
const LIBRARY: &str = "plant/plugins/tools/libtools.so";

#[test]
fn a_library_allowed_and_saved_is_allowed_by_the_next_read() -> Result {
    let scratch = Scratch::new()?;
    let library = scratch.write(LIBRARY, "tools")?;
    let user = scratch.user()?;
    let mut allowed = user.allowed()?;
    assert!(!allowed.allows(&library));
    allowed.allow(&library)?;
    assert!(allowed.allows(&library));
    allowed.save()?;
    assert!(
        user.allowed()?
            .allows(&library)
    );
    Ok(())
}

#[test]
fn a_library_with_another_size_or_time_asks_again() -> Result {
    let scratch = Scratch::new()?;
    let library = scratch.write(LIBRARY, "tools")?;
    touch(&library, time(1_000))?;
    let mut allowed = scratch.allowed()?;
    allowed.allow(&library)?;
    touch(&library, time(2_000))?;
    assert!(!allowed.allows(&library));
    touch(&library, time(1_000))?;
    assert!(allowed.allows(&library));
    fs::write(&library, "tools, rebuilt")?;
    touch(&library, time(1_000))?;
    assert!(!allowed.allows(&library));
    Ok(())
}

#[test]
fn a_library_renamed_or_copied_elsewhere_asks_again() -> Result {
    let scratch = Scratch::new()?;
    let library = scratch.write(LIBRARY, "tools")?;
    let mut allowed = scratch.allowed()?;
    allowed.allow(&library)?;
    let copy = scratch.write("other/plugins/tools/libtools.so", "tools")?;
    touch(&copy, fs::metadata(&library)?.modified()?)?;
    assert!(!allowed.allows(&copy));
    let renamed = scratch.path("plant/plugins/tools/libtools2.so");
    fs::rename(&library, &renamed)?;
    assert!(!allowed.allows(&renamed));
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_link_is_allowed_by_the_real_path_it_leads_to() -> Result {
    use std::os::unix::fs::symlink;
    let scratch = Scratch::new()?;
    let built = scratch.write("build/libtools.so", "tools")?;
    let other = scratch.write("build/libother.so", "other")?;
    let link = scratch.path(LIBRARY);
    fs::create_dir_all(scratch.path("plant/plugins/tools"))?;
    symlink(&built, &link)?;
    let mut allowed = scratch.allowed()?;
    allowed.allow(&link)?;
    assert!(allowed.allows(&built));
    let elsewhere = scratch.path("other/plugins/tools/libtools.so");
    fs::create_dir_all(scratch.path("other/plugins/tools"))?;
    symlink(&built, &elsewhere)?;
    assert!(allowed.allows(&elsewhere));
    fs::remove_file(&link)?;
    symlink(&other, &link)?;
    assert!(!allowed.allows(&link));
    Ok(())
}

#[test]
fn a_deleted_library_or_a_directory_is_not_allowed_and_cannot_be_allowed() -> Result {
    let scratch = Scratch::new()?;
    let library = scratch.write(LIBRARY, "tools")?;
    let mut allowed = scratch.allowed()?;
    allowed.allow(&library)?;
    fs::remove_file(&library)?;
    assert!(!allowed.allows(&library));
    let gone = fs::metadata(&library)
        .err()
        .ok_or("the library is deleted")?;
    let why = format!("`{}` cannot be allowed: {gone}", library.display());
    assert_eq!(allowed.allow(&library), Err(why));
    let directory = scratch.path("plant/plugins/tools");
    assert!(!allowed.allows(&directory));
    let why = format!(
        "`{}` cannot be allowed: it is not a file",
        directory.display()
    );
    assert_eq!(allowed.allow(&directory), Err(why));
    Ok(())
}

#[test]
fn a_library_with_a_time_before_1970_cannot_be_allowed() -> Result {
    let scratch = Scratch::new()?;
    let library = scratch.write(LIBRARY, "tools")?;
    let before = UNIX_EPOCH
        .checked_sub(Duration::from_secs(60))
        .ok_or("this system has times before 1970")?;
    touch(&library, before)?;
    let mut allowed = scratch.allowed()?;
    let why = "its modification time is not between 1970 and 2554";
    let why = format!("`{}` cannot be allowed: {why}", library.display());
    assert_eq!(allowed.allow(&library), Err(why));
    assert!(!allowed.allows(&library));
    Ok(())
}

#[test]
fn a_missing_file_allows_nothing_and_a_damaged_one_is_an_error() -> Result {
    let scratch = Scratch::new()?;
    let library = scratch.write(LIBRARY, "tools")?;
    let user = scratch.user()?;
    assert!(
        !user
            .allowed()?
            .allows(&library)
    );
    let file = scratch.path("user/allowed.json");
    for (damaged, why) in [
        ("", "EOF while parsing a value at line 1 column 0"),
        (
            "[]",
            "invalid type: sequence, expected a map at line 1 column 0",
        ),
        (
            r#"{"/x": {"size": 1}}"#,
            "missing field `modified` at line 1 column 18",
        ),
        (
            r#"{"/x": {"size": 1, "modified": 2, "hash": "ab"}}"#,
            "unknown field `hash`, expected `size` or `modified` at line 1 column 40",
        ),
    ] {
        scratch.write("user/allowed.json", damaged)?;
        let why = format!("`{}` does not read: {why}", file.display());
        assert_eq!(user.allowed().err(), Some(why));
        assert_eq!(fs::read_to_string(&file)?, damaged);
    }
    Ok(())
}

#[test]
fn save_replaces_the_file_whole_and_leaves_no_new_file_behind() -> Result {
    let scratch = Scratch::new()?;
    let library = scratch.write(LIBRARY, "tools")?;
    touch(&library, time(1_000))?;
    let user = scratch.user()?;
    let mut allowed = user.allowed()?;
    scratch.write("user/allowed.json.new", "half a file, left by a crash")?;
    allowed.allow(&library)?;
    allowed.save()?;
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(scratch.path("user/allowed.json"))?)?;
    let real = library
        .canonicalize()?
        .into_os_string()
        .into_string()
        .map_err(|_| "the real path is UTF-8")?;
    let stamp = json!({ "size": 5, "modified": 1_000_000_000_000_u64 });
    assert_eq!(saved, json!({ real: stamp }));
    assert!(
        !scratch
            .path("user/allowed.json.new")
            .exists()
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn save_makes_the_user_directory_and_a_directory_it_cannot_write_is_an_error() -> Result {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new()?;
    let library = scratch.write(LIBRARY, "tools")?;
    let mut allowed = scratch.allowed()?;
    allowed.allow(&library)?;
    allowed.save()?;
    let directory = scratch.path("user");
    assert!(directory.is_dir());
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o555))?;
    let saved = allowed.save();
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o755))?;
    let file = directory.join("allowed.json");
    let why = format!(
        "cannot save `{}`: Permission denied (os error 13)",
        file.display()
    );
    assert_eq!(saved, Err(why));
    Ok(())
}
