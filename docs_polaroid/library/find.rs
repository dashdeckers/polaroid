//! Finding plugins: in which directories, which name wins, and that no code of a plugin runs.

use std::env::consts::DLL_EXTENSION;

use polaroid_library::{Found, find};

use crate::shared::queries::library_file;
use crate::{ANOTHER_POLARS, PANICKING, Result, Scratch, TEXT, UTILS, names, refused, seen};

#[test]
fn a_plugin_in_the_first_plugins_directory_is_found() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    let found = scratch.find();
    assert_eq!(names(&found), ["utils"]);
    assert_eq!(
        seen(&found),
        (vec![scratch.path("first/plugins/utils")], vec![])
    );
    Ok(())
}

#[test]
fn a_plugin_in_the_second_plugins_directory_is_found() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("second/plugins/utils", UTILS)?;
    let found = scratch.find();
    assert_eq!(
        seen(&found),
        (vec![scratch.path("second/plugins/utils")], vec![])
    );
    Ok(())
}

#[test]
fn with_one_name_in_both_the_first_wins_and_the_second_is_not_used_nor_read() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    scratch.write(
        &format!("second/plugins/utils/{}", library_file("polaroid_utils")),
        TEXT,
    )?;
    let found = scratch.find();
    let (first, second) = (
        scratch.path("first/plugins/utils"),
        scratch.path("second/plugins/utils"),
    );
    assert_eq!(seen(&found), (vec![first.clone()], vec![second.clone()]));
    let reason = format!(
        "is not used: the name `utils` is taken by `{}`",
        first.display()
    );
    assert_eq!(
        found.refused,
        [refused(
            second,
            &reason,
            Some("utils")
        )]
    );
    Ok(())
}

#[test]
fn finding_reads_export_tables_only_so_a_library_that_would_not_load_is_found() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/another_polars", ANOTHER_POLARS)?;
    scratch.install("first/plugins/copy", UTILS)?;
    scratch.install("first/plugins/panicking", PANICKING)?;
    scratch.write(
        &format!("first/plugins/text/{}", library_file("text")),
        TEXT,
    )?;
    let found = scratch.find();
    assert_eq!(names(&found), ["another_polars", "copy"]);
    let panicking = format!(
        "`{}` does not describe itself: it does not export `_polars_plugin_describe`",
        library_file("panicking")
    );
    let text = format!(
        "`{}` is not a library: Unknown file magic",
        library_file("text")
    );
    let expected = [
        refused(
            scratch.path("first/plugins/panicking"),
            &panicking,
            Some("panicking"),
        ),
        refused(scratch.path("first/plugins/text"), &text, Some("text")),
    ];
    assert_eq!(found.refused, expected);
    Ok(())
}

#[test]
fn a_missing_plugins_directory_is_neither_a_plugin_nor_a_refusal() -> Result {
    let scratch = Scratch::new()?;
    let nothing = Found {
        plugins: Vec::new(),
        refused: Vec::new(),
    };
    assert_eq!(scratch.find(), nothing);
    Ok(())
}

#[test]
fn hidden_entries_are_passed_over() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    scratch.write(
        &format!("first/plugins/utils/._{}", library_file("polaroid_utils")),
        "macOS",
    )?;
    scratch.write("first/plugins/.DS_Store", "macOS")?;
    scratch.install("first/plugins/.cache", UTILS)?;
    assert_eq!(
        seen(&scratch.find()),
        (vec![scratch.path("first/plugins/utils")], vec![])
    );
    Ok(())
}

#[test]
fn the_result_is_the_same_on_every_run_in_name_order() -> Result {
    let scratch = Scratch::new()?;
    for name in ["zeta", "alpha", "mid"] {
        scratch.install(&format!("second/plugins/{name}"), UTILS)?;
        scratch.write(&format!("first/plugins/empty_{name}/README"), "no library")?;
    }
    scratch.install("first/plugins/beta", UTILS)?;
    let found = scratch.find();
    assert_eq!(names(&found), ["alpha", "beta", "mid", "zeta"]);
    let refused =
        ["alpha", "mid", "zeta"].map(|name| scratch.path(&format!("first/plugins/empty_{name}")));
    assert_eq!(seen(&found).1, refused);
    assert_eq!(scratch.find(), found);
    Ok(())
}

#[test]
fn the_extension_of_a_library_is_compared_without_case() -> Result {
    let scratch = Scratch::new()?;
    let upper = format!("first/plugins/upper/LIBU.{}", DLL_EXTENSION.to_uppercase());
    let library = scratch.copy(&upper, UTILS)?;
    let found = scratch.find();
    assert_eq!(
        found
            .plugins
            .first()
            .map(|plugin| plugin.library()),
        Some(Some(library.as_path()))
    );
    assert_eq!(
        seen(&found),
        (vec![scratch.path("first/plugins/upper")], vec![])
    );
    Ok(())
}

#[test]
fn a_versioned_library_and_the_companions_cargo_writes_are_passed_over() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    let versioned = format!("{}.1", library_file("utils"));
    for file in [
        versioned.as_str(),
        "utils.pdb",
        "libutils.d",
        "libutils.rlib",
    ] {
        scratch.write(&format!("first/plugins/utils/{file}"), TEXT)?;
    }
    assert_eq!(
        seen(&scratch.find()),
        (vec![scratch.path("first/plugins/utils")], vec![])
    );
    Ok(())
}

#[test]
fn a_plugins_directory_named_twice_is_read_once() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("first/plugins/utils", UTILS)?;
    let plugins = scratch.path("first/plugins");
    let found = find(&[plugins.clone(), plugins]);
    assert_eq!(
        seen(&found),
        (vec![scratch.path("first/plugins/utils")], vec![])
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_plugin_directory_reached_through_a_link_is_found_at_the_link_and_loads() -> Result {
    let scratch = Scratch::new()?;
    scratch.install("build/utils", UTILS)?;
    std::fs::create_dir_all(scratch.path("first/plugins"))?;
    std::os::unix::fs::symlink(
        scratch.path("build/utils"),
        scratch.path("first/plugins/utils"),
    )?;
    let found = scratch.find();
    assert_eq!(
        seen(&found),
        (vec![scratch.path("first/plugins/utils")], vec![])
    );
    assert_eq!(
        scratch
            .load("utils")?
            .name(),
        "utils"
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_library_reached_through_a_link_is_found_and_loads() -> Result {
    let scratch = Scratch::new()?;
    let built = scratch.install("build", UTILS)?;
    std::fs::create_dir_all(scratch.path("first/plugins/utils"))?;
    std::os::unix::fs::symlink(
        built,
        scratch.path(&format!(
            "first/plugins/utils/{}",
            library_file("polaroid_utils")
        )),
    )?;
    assert_eq!(
        scratch
            .load("utils")?
            .name(),
        "utils"
    );
    Ok(())
}
