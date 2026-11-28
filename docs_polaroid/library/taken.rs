//! No fallback: every entry with a plugin name takes it, and an unread plugins directory takes all.

use polaroid_library::Found;

use crate::shared::queries::library_file;
use crate::{Result, Scratch, TEXT, refused};

#[cfg(unix)]
#[test]
fn there_is_no_fallback_any_entry_with_a_plugin_name_takes_it_even_one_refused_or_passed_over()
-> Result {
    let scratch = Scratch::new()?;
    std::fs::create_dir_all(scratch.path("first/plugins"))?;
    std::os::unix::fs::symlink(
        scratch.path("build/gone"),
        scratch.path("first/plugins/gone"),
    )?;
    scratch.write("first/plugins/file", "a file")?;
    scratch.write("first/plugins/empty/README", "no library")?;
    let names = ["empty", "file", "gone"];
    for name in names {
        scratch.write(
            &format!("second/plugins/{name}/{}", library_file(name)),
            TEXT,
        )?;
    }
    let found = scratch.find();
    let taken = names.map(|name| {
        let first = scratch.path(&format!("first/plugins/{name}"));
        let reason = format!(
            "is not used: the name `{name}` is taken by `{}`",
            first.display()
        );
        refused(
            scratch.path(&format!("second/plugins/{name}")),
            &reason,
            Some(name),
        )
    });
    assert!(
        found
            .plugins
            .is_empty()
    );
    assert!(
        found
            .refused
            .ends_with(&taken),
        "{:#?}",
        found.refused
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_plugins_directory_that_cannot_be_read_such_as_a_link_to_nothing_ends_the_finding() -> Result {
    let scratch = Scratch::new()?;
    let first = scratch.path("first/plugins");
    std::fs::create_dir(scratch.path("first"))?;
    std::os::unix::fs::symlink(scratch.path("build/gone"), &first)?;
    scratch.write(
        &format!("second/plugins/utils/{}", library_file("utils")),
        TEXT,
    )?;
    let reason = "cannot be read: No such file or directory (os error 2)";
    let nothing = Found {
        plugins: Vec::new(),
        refused: vec![refused(first, reason, None)],
    };
    assert_eq!(scratch.find(), nothing);
    Ok(())
}
