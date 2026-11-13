//! Files read that the run writes: compared by their real paths before anything is created.

use std::path::{Component, Path, PathBuf};

use polaroid_core::NodeId;
use polaroid_run::{Mode, run};
use serde_json::json;

use super::{Result, checked, frame, node, numbers, place, put, rows, text};

/// Returns `path` relative to the working directory, by going up to the root and down again.
fn relative(path: &Path) -> Result<PathBuf> {
    let normal = |part: &Component| matches!(part, Component::Normal(_));
    let up = std::env::current_dir()?
        .components()
        .filter(normal)
        .map(|_| "..")
        .collect::<PathBuf>();
    Ok(up.join(
        path.components()
            .filter(normal)
            .collect::<PathBuf>(),
    ))
}

/// Returns the fault of a run in which `file` reads `source` and `save` and `each` write.
fn reading(
    source: &Path,
    output: &polaroid_run::Output,
) -> Result<Option<(Option<NodeId>, String)>> {
    let pipeline = checked(json!([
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
        node("file", "scan", json!([]), json!({ "path": source })),
    ]))?;
    let writers = ["save".into(), "each".into()];
    let ran = run(
        &pipeline,
        &[frame("file/frame")?],
        &writers,
        output,
        Mode::Swap,
    );
    Ok(ran
        .err()
        .map(|fault| (fault.node, fault.why)))
}

#[test]
fn a_source_that_is_a_target_of_the_run_is_refused_by_its_real_path() -> Result {
    let (_scratch, output) = place()?;
    let target = output
        .directory()
        .join("rows.csv");
    put(&target, "n\n7\n")?;
    let inside = output
        .directory()
        .join("plots/0.txt");
    for (source, writer, written) in [
        (target.clone(), "save", "rows.csv"),
        (relative(&target)?, "save", "rows.csv"),
        (inside, "each", "plots"),
    ] {
        let why = format!(
            "reads `{}`, which `{writer}` writes as `{written}`",
            source.display()
        );
        assert_eq!(reading(&source, &output)?, Some((Some("file".into()), why)));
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
        reading(Path::new(&url), &output)?,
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
    let said = reading(&glob, &output)?.map(|(_, why)| why);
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
    assert_eq!(reading(&elsewhere, &output)?, None);
    let pipeline = checked(json!([node(
        "file",
        "scan",
        json!([]),
        json!({ "path": elsewhere })
    )]))?;
    let frames = run(&pipeline, &[frame("file/frame")?], &[], &output, Mode::Swap)?;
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
        let said = reading(&source, &output)?.and_then(|(node, _)| node);
        assert_eq!(said, Some("file".into()), "{}", source.display());
    }
    // not even the lock is made
    assert_eq!(
        std::fs::read_dir(
            output
                .directory()
                .join(".polaroid_run")
        )?
        .count(),
        0
    );
    assert_eq!(std::fs::read_dir(output.directory())?.count(), 1);
    Ok(())
}
