//! The user directory and the plugins directories: their order, and which load by themselves.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use polaroid_trust::User;

use crate::Result;

#[test]
fn the_user_directory_is_the_named_directory_else_dot_polaroid_in_the_home_directory_else_none()
-> Result {
    let (named, home) = (
        std::env::temp_dir().join("mine"),
        std::env::temp_dir().join("ann"),
    );
    let directory = |variable: Option<&Path>, home: Option<&Path>| {
        User::new(
            variable.map(|named| {
                named
                    .as_os_str()
                    .to_owned()
            }),
            home.map(Path::to_path_buf),
            None,
        )
        .map(|user| {
            user.directory()
                .to_path_buf()
        })
    };
    assert_eq!(directory(Some(&named), Some(&home)), Ok(named.clone()));
    assert_eq!(directory(None, Some(&home)), Ok(home.join(".polaroid")));
    let none = "there is no home directory: set POLAROID_USER_DIRECTORY";
    assert_eq!(directory(None, None), Err(none.to_string()));
    Ok(())
}

#[test]
fn a_user_directory_that_is_not_an_absolute_path_is_refused() -> Result {
    let refused = |variable: Option<&str>, home: Option<&str>| {
        User::new(variable.map(OsString::from), home.map(PathBuf::from), None).err()
    };
    let why = |path: &str| {
        Some(format!(
            "`{path}` cannot be the user directory: it is not an absolute path"
        ))
    };
    assert_eq!(refused(Some("mine"), None), why("mine"));
    assert_eq!(refused(Some(""), None), why(""));
    assert_eq!(refused(None, Some("ann")), why("ann/.polaroid"));
    assert_eq!(refused(None, Some("")), why(".polaroid"));
    Ok(())
}

#[test]
fn the_plugins_directories_are_beside_the_pipeline_file_then_the_users_then_the_programs() -> Result
{
    let (directory, program) = (
        std::env::temp_dir().join("mine"),
        std::env::temp_dir().join("bin"),
    );
    let variable = Some(
        directory
            .clone()
            .into_os_string(),
    );
    let user = User::new(variable.clone(), None, Some(program.clone()))?;
    let (users, programs) = (directory.join("plugins"), program.join("plugins"));
    let beside = Some(Path::new("plant"));
    let all = [
        PathBuf::from("plant/plugins"),
        users.clone(),
        programs.clone(),
    ];
    assert_eq!(user.plugins(beside), all);
    assert_eq!(user.plugins(None), [users.clone(), programs]);
    let alone = User::new(variable, None, None)?;
    assert_eq!(
        alone.plugins(Some(Path::new(""))),
        [
            PathBuf::from("plugins"),
            users
        ]
    );
    Ok(())
}

#[test]
fn a_plugin_loads_by_itself_only_from_the_users_or_the_programs_plugins_directory() -> Result {
    let (directory, program) = (
        std::env::temp_dir().join("mine"),
        std::env::temp_dir().join("bin"),
    );
    let variable = Some(
        directory
            .clone()
            .into_os_string(),
    );
    let user = User::new(variable, None, Some(program.clone()))?;
    assert!(user.trusted(&directory.join("plugins")));
    assert!(user.trusted(&program.join("plugins")));
    assert!(!user.trusted(&std::env::temp_dir().join("plant/plugins")));
    assert!(!user.trusted(&directory));
    assert!(!user.trusted(&directory.join("x/../plugins")));
    assert!(!user.trusted(Path::new("plugins")));
    Ok(())
}
