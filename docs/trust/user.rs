//! The user directory and the plugins directories: their order, and which load by themselves.

use std::path::{Path, PathBuf, absolute};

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
            variable.map(Path::to_path_buf),
            home.map(Path::to_path_buf),
            None,
        )
        .map(|user| {
            user.directory()
                .to_path_buf()
        })
    };
    assert_eq!(directory(Some(&named), Some(&home)), Ok(named));
    assert_eq!(directory(None, Some(&home)), Ok(home.join(".polaroid")));
    assert_eq!(
        directory(Some(Path::new("mine")), None),
        Ok(absolute("mine")?)
    );
    let none = "there is no home directory: set POLAROID_USER_DIRECTORY";
    assert_eq!(directory(None, None), Err(none.to_string()));
    let empty = "`` cannot be the user directory: cannot make an empty path absolute";
    assert_eq!(
        directory(Some(Path::new("")), Some(&home)),
        Err(empty.to_string())
    );
    Ok(())
}

#[test]
fn the_plugins_directories_are_beside_the_pipeline_file_then_the_users_then_the_programs() -> Result
{
    let (directory, program) = (
        std::env::temp_dir().join("mine"),
        std::env::temp_dir().join("bin"),
    );
    let user = User::new(Some(directory.clone()), None, Some(program.clone()))?;
    let (users, programs) = (directory.join("plugins"), program.join("plugins"));
    let beside = Some(Path::new("plant"));
    let all = [
        PathBuf::from("plant/plugins"),
        users.clone(),
        programs.clone(),
    ];
    assert_eq!(user.plugins(beside), all);
    assert_eq!(user.plugins(None), [users.clone(), programs]);
    let alone = User::new(Some(directory), None, None)?;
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
    let user = User::new(Some(directory.clone()), None, Some(program.clone()))?;
    assert!(user.trusted(&directory.join("plugins")));
    assert!(user.trusted(&program.join("plugins")));
    assert!(!user.trusted(&std::env::temp_dir().join("plant/plugins")));
    assert!(!user.trusted(&directory));
    assert!(!user.trusted(&directory.join("x/../plugins")));
    let relative = User::new(Some(PathBuf::from("mine")), None, None)?;
    assert!(relative.trusted(Path::new("mine/plugins")));
    assert!(!relative.trusted(Path::new("")));
    Ok(())
}
