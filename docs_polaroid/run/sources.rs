//! Files read that the run writes: compared by their real paths before anything is created.

use std::path::Path;

use polaroid_core::NodeId;
use polaroid_run::{Output, collect, run};
use serde_json::json;

use super::{Result, checked, checked_in, frame, node, numbers, place, put, rows, text};
use crate::core_tests::blocks::Scratch;

/// Returns the fault of a run where `file` reads `source`, `plain` or as a glob, and three write.
fn reading(
    source: &Path,
    plain: bool,
    output: &Output,
) -> Result<Option<(Option<NodeId>, String)>> {
    let directory = output
        .directory()
        .parent()
        .ok_or("no pipeline's directory")?;
    let nodes = json!([
        rows("rows", &[1]),
        node(
            "save",
            "save_csv",
            json!(["rows/frame"]),
            json!({ "path": "rows.csv" })
        ),
        node(
            "each",
            "write_each",
            json!(["rows/frame"]),
            json!({ "directory": "plots" })
        ),
        node(
            "file",
            "echo",
            json!([]),
            json!({ "path": source, "plain": plain })
        ),
        node(
            "load",
            "noted",
            json!(["file/frame"]),
            json!({ "path": "read.csv", "name": "read" })
        ),
    ]);
    let pipeline = checked_in(json!({ "nodes": nodes }), directory)?;
    // a file the check refuses is not run
    let found = pipeline
        .faults()
        .next()
        .cloned();
    let writers = [
        "save".into(),
        "each".into(),
        "load".into(),
    ];
    Ok(found
        .or_else(|| run(&pipeline, &writers, output).err())
        .map(|fault| (fault.node, fault.why)))
}

#[test]
fn a_source_that_is_a_target_of_the_run_is_refused_by_its_real_path() -> Result {
    let (scratch, output) = place()?;
    let target = output
        .directory()
        .join("rows.csv");
    put(&target, "n\n7\n")?;
    let inside = output
        .directory()
        .join("plots/0.txt");
    let name = scratch
        .0
        .file_name()
        .ok_or("no name")?;
    let relative = Path::new("..")
        .join(name)
        .join("out/rows.csv");
    for (source, writer, written) in [
        (target.clone(), "save", "rows.csv"),
        (relative, "save", "rows.csv"),
        (inside, "each", "plots"),
    ] {
        let why = format!(
            "reads `{}`, which `{writer}` writes as `{written}`",
            source.display()
        );
        assert_eq!(
            reading(&source, false, &output)?,
            Some((Some("file".into()), why))
        );
    }
    assert_eq!(text(&target), Some("n\n7\n".to_owned()));
    Ok(())
}

#[test]
fn a_target_written_as_a_file_url_is_refused_at_the_check_before_the_run() -> Result {
    let (_scratch, output) = place()?;
    let url = format!(
        "file:{}",
        output
            .directory()
            .join("rows.csv")
            .display()
    );
    let why =
        format!("the source `{url}` names a scheme, and a block reads files on this machine only");
    assert_eq!(
        reading(Path::new(&url), false, &output)?,
        Some((Some("file".into()), why))
    );
    Ok(())
}

#[test]
fn a_glob_that_matches_a_target_is_refused_and_one_that_does_not_is_fine() -> Result {
    let (scratch, output) = place()?;
    let glob = output
        .directory()
        .join("*.CSV");
    let said = reading(&glob, false, &output)?.map(|(_, why)| why);
    let why = format!(
        "reads `{}`, which `save` writes as `rows.csv`",
        glob.display()
    );
    assert_eq!(said, Some(why));
    put(
        &scratch
            .0
            .join("data/a.csv"),
        "n\n5\n",
    )?;
    let elsewhere = scratch
        .0
        .join("data/*.csv");
    assert_eq!(reading(&elsewhere, false, &output)?, None);
    let pipeline = checked(json!([node(
        "file",
        "scan",
        json!([]),
        json!({ "path": elsewhere })
    )]))?;
    let frames = collect(&pipeline, &[frame("file/frame")?])?;
    let read: Vec<Vec<i64>> = frames
        .iter()
        .map(numbers)
        .collect::<Result<_>>()?;
    assert_eq!(read, [vec![5]]);
    Ok(())
}

#[cfg(unix)]
#[test]
fn reads_are_compared_before_anything_is_created_also_through_a_link_and_for_a_missing_file()
-> Result {
    let (scratch, output) = place()?;
    let link = scratch
        .0
        .join("link");
    std::os::unix::fs::symlink(output.directory(), &link)?;
    for source in [
        link.join("rows.csv"),
        link.join("plots/missing/0.txt"),
    ] {
        let said = reading(&source, false, &output)?.and_then(|(node, _)| node);
        assert_eq!(said, Some("file".into()), "{}", source.display());
    }
    assert_eq!(
        std::fs::read_dir(
            output
                .directory()
                .join(".polaroid_run")
        )?
        .count(),
        0,
        "not even the lock is made"
    );
    assert_eq!(std::fs::read_dir(output.directory())?.count(), 1);
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_pipelines_directory_whose_name_has_glob_characters_is_compared_by_its_name() -> Result {
    let scratch = Scratch::new();
    let directory = scratch
        .0
        .join("data [old]");
    std::fs::create_dir(&directory)?;
    let file = directory.join("plant.json");
    std::fs::write(&file, "{}")?;
    let output = Output::open(&directory.join("out"), &file)?;
    put(
        &output
            .directory()
            .join("rows.csv"),
        "n\n7\n",
    )?;
    std::os::unix::fs::symlink(output.directory(), directory.join("link"))?;
    for source in ["link/rows.csv", "link/*.csv"] {
        let said = reading(Path::new(source), false, &output)?.and_then(|(node, _)| node);
        assert_eq!(said, Some("file".into()), "{source}");
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_link_whose_name_has_a_bracket_is_followed_where_the_source_is_read_as_plain_text() -> Result {
    let (scratch, output) = place()?;
    let target = output
        .directory()
        .join("rows.csv");
    put(&target, "n\n7\n")?;
    std::os::unix::fs::symlink(
        &target,
        scratch
            .0
            .join("in [1].csv"),
    )?;
    std::os::unix::fs::symlink(
        output.directory(),
        scratch
            .0
            .join("ln [k]"),
    )?;
    for source in [
        "in [1].csv",
        "ln [k]/rows.csv",
    ] {
        let said = reading(Path::new(source), true, &output)?.map(|(_, why)| why);
        let why = format!("reads `{source}`, which `save` writes as `rows.csv`");
        assert_eq!(said, Some(why), "{source}");
    }
    Ok(())
}
