//! Refusals of finding, each with its reason, while the plugins beside them still load.

use std::env::consts::DLL_EXTENSION;
use std::fs;

use polaroid_library::Refused;

use crate::shared::queries::{built, library_file};
use crate::{PANICKING, Result, Scratch, TEXT, UTILS, refused, without};

#[test]
fn a_plugin_directory_with_neither_a_library_nor_groups_is_refused() -> Result {
    let scratch = Scratch::new()?;
    scratch.write("first/plugins/empty/README", "no library")?;
    let reason = format!(
        "has no library and no groups: a plugin directory has one `.{DLL_EXTENSION}` file, a directory `groups`, or both"
    );
    refused_when_found(&scratch, "first/plugins/empty", Some("empty"), &reason)
}

#[test]
fn a_plugin_directory_with_two_libraries_is_refused_naming_both() -> Result {
    let scratch = Scratch::new()?;
    let (one, two) = (library_file("one"), library_file("two"));
    scratch.write(&format!("first/plugins/two/{one}"), "one")?;
    scratch.write(&format!("first/plugins/two/{two}"), "two")?;
    let reason = format!("has more than one library: `{one}`, `{two}`");
    refused_when_found(&scratch, "first/plugins/two", Some("two"), &reason)
}

#[test]
fn a_text_file_named_like_a_library_is_refused_by_its_export_table() -> Result {
    let scratch = Scratch::new()?;
    scratch.write(
        &format!("first/plugins/text/{}", library_file("text")),
        TEXT,
    )?;
    let reason = format!(
        "`{}` is not a library: Unknown file magic",
        library_file("text")
    );
    refused_when_found(&scratch, "first/plugins/text", Some("text"), &reason)
}

#[test]
fn a_polars_plugin_that_does_not_describe_itself_is_refused_by_its_export_table() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/panicking", PANICKING)?;
    let file = library_file("panicking");
    let reason =
        format!("`{file}` does not describe itself: it does not export `_polars_plugin_describe`");
    refused_when_found(
        &scratch,
        "first/plugins/panicking",
        Some("panicking"),
        &reason,
    )
}

#[test]
fn a_library_directly_in_a_plugins_directory_is_refused_and_another_file_passed_over() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins", UTILS)?;
    scratch.write("first/plugins/README", "plugins live in directories")?;
    let loose = format!("first/plugins/{}", library_file("polaroid_utils"));
    let reason =
        "is not in a plugin directory: a library goes in a directory named after its plugin";
    refused_when_found(&scratch, &loose, None, reason)
}

#[test]
fn a_directory_whose_name_is_not_a_plugin_name_is_refused_before_its_library_is_read() -> Result {
    let scratch = Scratch::new()?;
    scratch.write(
        &format!("first/plugins/My-Utils/{}", library_file("text")),
        TEXT,
    )?;
    let reason = "`My-Utils` is not a plugin name: it has lower-case letters, digits and `_`, and \
        starts with a letter";
    refused_when_found(&scratch, "first/plugins/My-Utils", None, reason)
}

#[test]
fn a_plugins_directory_that_is_a_file_is_refused() -> Result {
    let scratch = Scratch::new()?;
    scratch.write("second/plugins", "a file")?;
    let reason = "cannot be read: Not a directory (os error 20)";
    let expected = refused(scratch.path("second/plugins"), reason, None);
    assert_eq!(refusals(&scratch)?, (vec![expected], Vec::new()));
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_plugin_directory_that_cannot_be_read_is_refused() -> Result {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new()?;
    let locked = scratch.path("first/plugins/locked");
    fs::create_dir_all(&locked)?;
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000))?;
    let reason = "cannot be read: Permission denied (os error 13)";
    let result = refused_when_found(&scratch, "first/plugins/locked", Some("locked"), reason);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755))?;
    result
}

#[cfg(unix)]
#[test]
fn a_link_to_a_missing_plugin_directory_is_refused_as_one_that_cannot_be_read() -> Result {
    let scratch = Scratch::new()?;
    fs::create_dir_all(scratch.path("first/plugins"))?;
    std::os::unix::fs::symlink(
        scratch.path("build/gone"),
        scratch.path("first/plugins/gone"),
    )?;
    let reason = "cannot be read: No such file or directory (os error 2)";
    refused_when_found(&scratch, "first/plugins/gone", Some("gone"), reason)
}

#[cfg(unix)]
#[test]
fn a_library_whose_path_is_not_utf8_is_refused() -> Result {
    use std::os::unix::ffi::OsStrExt;
    let scratch = Scratch::new()?;
    let name = [
        b"lib\xff.".as_slice(),
        DLL_EXTENSION.as_bytes(),
    ]
    .concat();
    let odd = scratch.install("first/plugins/odd", UTILS)?;
    fs::rename(&odd, odd.with_file_name(std::ffi::OsStr::from_bytes(&name)))?;
    refused_when_found(
        &scratch,
        "first/plugins/odd",
        Some("odd"),
        "has a library whose path is not UTF-8",
    )
}

#[test]
fn a_library_that_does_not_export_get_version_is_refused_as_no_polars_plugin() -> Result {
    let scratch = Scratch::new()?;
    let file = library_file("polaroid_utils");
    scratch.write(
        &format!("first/plugins/stranger/{file}"),
        without("_polars_plugin_get_version")?,
    )?;
    let reason =
        format!("`{file}` is not a Polars plugin: it does not export `_polars_plugin_get_version`");
    refused_when_found(
        &scratch,
        "first/plugins/stranger",
        Some("stranger"),
        &reason,
    )
}

#[cfg(target_os = "linux")]
#[test]
fn a_library_whose_symbol_names_do_not_read_is_refused_by_its_export_table() -> Result {
    use object::{Object, ObjectSection};
    let scratch = Scratch::new()?;
    let mut bytes = fs::read(built("deps", "polaroid_utils")?)?;
    let (start, size) = object::File::parse(bytes.as_slice())?
        .section_by_name(".dynstr")
        .and_then(|names| names.file_range())
        .ok_or("the library has a table of symbol names")?;
    let names = bytes
        .get_mut(usize::try_from(start)?..usize::try_from(start + size)?)
        .ok_or("the table is inside the file")?;
    names.fill(b'X');
    let file = library_file("polaroid_utils");
    scratch.write(&format!("first/plugins/stranger/{file}"), bytes)?;
    let found = scratch.find();
    let reason = found
        .refused
        .first()
        .map(|refused| {
            refused
                .reason
                .clone()
        })
        .unwrap_or_default();
    assert!(
        reason.starts_with(&format!("`{file}` has no export table that reads: ")),
        "{reason}"
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_library_file_that_cannot_be_read_is_refused() -> Result {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new()?;
    let locked = scratch.install("first/plugins/locked", UTILS)?;
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000))?;
    let file = library_file("polaroid_utils");
    let reason = format!("`{file}` cannot be read: Permission denied (os error 13)");
    let result = refused_when_found(&scratch, "first/plugins/locked", Some("locked"), &reason);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o644))?;
    result
}

/// Checks that finding refuses `relative`, as `plugin`, alone for `reason`; `utils` still loads.
fn refused_when_found(
    scratch: &Scratch,
    relative: &str,
    plugin: Option<&str>,
    reason: &str,
) -> Result {
    let expected = vec![refused(
        scratch.path(relative),
        reason,
        plugin,
    )];
    assert_eq!(refusals(scratch)?, (expected, Vec::new()));
    Ok(())
}

/// Checks that loading refuses `relative`, as `plugin`, alone for `reason`; `utils` still loads.
pub(crate) fn refused_when_loaded(
    scratch: &Scratch,
    relative: &str,
    plugin: Option<&str>,
    reason: &str,
) -> Result {
    let expected = vec![refused(
        scratch.path(relative),
        reason,
        plugin,
    )];
    assert_eq!(refusals(scratch)?, (Vec::new(), expected));
    Ok(())
}

/// Returns the refusals of finding and of loading, beside a `utils` that is found and loads.
fn refusals(scratch: &Scratch) -> Result<(Vec<Refused>, Vec<Refused>)> {
    scratch.install("first/plugins/utils", UTILS)?;
    let found = scratch.find();
    let mut loaded = Vec::new();
    let mut refused = Vec::new();
    for plugin in &found.plugins {
        match plugin.load() {
            Ok(plugin) => loaded.push(
                plugin
                    .name()
                    .to_string(),
            ),
            Err(refusal) => refused.push(refusal),
        }
    }
    assert!(loaded.contains(&"utils".to_string()), "{loaded:?}");
    Ok((found.refused, refused))
}
