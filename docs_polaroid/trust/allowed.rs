//! The libraries a person allowed: each by its real path and the hash of its bytes.

use std::fs;

use crate::{Result, Scratch, time, touch};

/// The library of a plugin beside a pipeline, as the tests place it.
pub(crate) const LIBRARY: &str = "plant/plugins/tools/libtools.so";

#[test]
fn a_library_allowed_is_allowed_by_the_next_read() -> Result {
    let scratch = Scratch::new()?;
    let library = scratch.write(LIBRARY, "tools")?;
    let user = scratch.user()?;
    assert!(
        !user
            .allowed()?
            .allows(&library)
    );
    user.allow(&library)?;
    assert!(
        user.allowed()?
            .allows(&library)
    );
    Ok(())
}

#[test]
fn other_bytes_of_the_same_size_and_time_ask_again() -> Result {
    let scratch = Scratch::new()?;
    let library = scratch.write(LIBRARY, "tools")?;
    touch(&library, time(1_000))?;
    scratch
        .user()?
        .allow(&library)?;
    fs::write(&library, "tooLs")?;
    touch(&library, time(1_000))?;
    assert!(
        !scratch
            .allowed()?
            .allows(&library)
    );
    fs::write(&library, "tools")?;
    touch(&library, time(2_000))?;
    assert!(
        scratch
            .allowed()?
            .allows(&library)
    );
    Ok(())
}

#[test]
fn a_library_renamed_or_copied_elsewhere_asks_again() -> Result {
    let scratch = Scratch::new()?;
    let library = scratch.write(LIBRARY, "tools")?;
    scratch
        .user()?
        .allow(&library)?;
    let copy = scratch.write("other/plugins/tools/libtools.so", "tools")?;
    let renamed = scratch.path("plant/plugins/tools/libtools2.so");
    fs::rename(&library, &renamed)?;
    let allowed = scratch.allowed()?;
    assert!(!allowed.allows(&copy));
    assert!(!allowed.allows(&renamed));
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_link_is_allowed_by_the_real_path_it_leads_to_which_allowing_returns() -> Result {
    use std::os::unix::fs::symlink;
    let scratch = Scratch::new()?;
    let built = scratch.write("build/libtools.so", "tools")?;
    let other = scratch.write("build/libother.so", "other")?;
    let link = scratch.path(LIBRARY);
    let elsewhere = scratch.path("other/plugins/tools/libtools.so");
    fs::create_dir_all(scratch.path("plant/plugins/tools"))?;
    fs::create_dir_all(scratch.path("other/plugins/tools"))?;
    symlink(&built, &link)?;
    symlink(&built, &elsewhere)?;
    let real = scratch
        .user()?
        .allow(&link)?;
    assert_eq!(real, built.canonicalize()?);
    let allowed = scratch.allowed()?;
    assert!(allowed.allows(&built));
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
    let user = scratch.user()?;
    user.allow(&library)?;
    fs::remove_file(&library)?;
    assert!(
        !user
            .allowed()?
            .allows(&library)
    );
    let gone = fs::metadata(&library)
        .err()
        .ok_or("the library is deleted")?;
    let why = format!("`{}` cannot be allowed: {gone}", library.display());
    assert_eq!(user.allow(&library), Err(why));
    let directory = scratch.path("plant/plugins/tools");
    assert!(
        !user
            .allowed()?
            .allows(&directory)
    );
    let why = format!(
        "`{}` cannot be allowed: it is not a file",
        directory.display()
    );
    assert_eq!(user.allow(&directory), Err(why));
    Ok(())
}

#[test]
fn a_missing_file_allows_nothing_and_a_damaged_one_is_an_error_that_allow_does_not_write_over()
-> Result {
    let scratch = Scratch::new()?;
    let library = scratch.write(LIBRARY, "tools")?;
    let user = scratch.user()?;
    let file = scratch.path("user/allowed.json");
    for (damaged, why) in [
        ("", "EOF while parsing a value at line 1 column 0"),
        (
            "[]",
            "invalid type: sequence, expected a map at line 1 column 0",
        ),
        (
            r#"{"/x": 3}"#,
            "invalid type: integer `3`, expected a string at line 1 column 8",
        ),
    ] {
        scratch.write("user/allowed.json", damaged)?;
        let why = format!("`{}` does not read: {why}", file.display());
        assert_eq!(user.allowed().err(), Some(why.clone()));
        assert_eq!(user.allow(&library), Err(why));
        assert_eq!(fs::read_to_string(&file)?, damaged);
    }
    fs::remove_file(&file)?;
    fs::create_dir(&file)?;
    let why = "it is a link or a directory, where a file must be";
    let why = format!("`{}` does not read: {why}", file.display());
    assert_eq!(user.allowed().err(), Some(why));
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_link_at_allowed_json_does_not_read_even_when_it_leads_nowhere() -> Result {
    use std::os::unix::fs::symlink;
    let scratch = Scratch::new()?;
    let user = scratch.user()?;
    let file = scratch.path("user/allowed.json");
    let kept = scratch.write("dotfiles/allowed.json", "{}")?;
    fs::create_dir(scratch.path("user"))?;
    let why = "it is a link or a directory, where a file must be";
    let why = format!("`{}` does not read: {why}", file.display());
    symlink(&kept, &file)?;
    assert_eq!(user.allowed().err(), Some(why.clone()));
    fs::remove_file(&kept)?;
    assert_eq!(user.allowed().err(), Some(why));
    Ok(())
}
