//! The output directory: never home, a root or above the pipeline; named, taken or handed over.

mod made;
mod named;

use std::fs;
use std::path::Path;

use polaroid_run::Output;

use super::{Result, planted, put};
use crate::core_tests::blocks::Scratch;

/// Returns why `directory` is refused as the output directory of the pipeline file `pipeline`.
fn refused(
    directory: &Path,
    pipeline: &Path,
) -> Option<String> {
    Output::open(directory, pipeline)
        .err()
        .map(|fault| fault.why)
}

#[test]
fn the_home_directory_a_root_and_the_pipelines_directory_or_above_are_never_an_output_directory()
-> Result {
    let scratch = Scratch::new();
    let pipeline = scratch
        .0
        .join("plant/plant.json");
    put(&pipeline, "{}")?;
    let why = |directory: &Path, what: &str| {
        Some(format!(
            "`{}` {what}, and cannot be the output directory",
            directory.display()
        ))
    };
    if let Some(home) = std::env::home_dir() {
        let home = home.canonicalize()?;
        assert_eq!(
            refused(&home, &pipeline),
            why(&home, "is the home directory")
        );
    }
    let root = Path::new("/").canonicalize()?;
    assert_eq!(
        refused(&root, &pipeline),
        why(&root, "is the root of a file system")
    );
    let real = scratch
        .0
        .canonicalize()?;
    for directory in [
        real.join("plant"),
        real.clone(),
    ] {
        let said = why(&directory, "has the pipeline file in it");
        assert_eq!(refused(&directory, &pipeline), said);
    }
    // a directory beside the pipeline file is fine
    assert_eq!(refused(&real.join("plant/out"), &pipeline), None);
    Ok(())
}

#[test]
fn directories_are_compared_by_their_real_paths() -> Result {
    let scratch = Scratch::new();
    let pipeline = scratch
        .0
        .join("plant/plant.json");
    put(&pipeline, "{}")?;
    fs::create_dir(
        scratch
            .0
            .join("plant/sub"),
    )?;
    let plant = scratch
        .0
        .join("plant")
        .canonicalize()?;
    let why = format!(
        "`{}` has the pipeline file in it, and cannot be the output directory",
        plant.display()
    );
    let sub = scratch
        .0
        .join("plant/sub/..");
    assert_eq!(refused(&sub, &pipeline), Some(why.clone()));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(
            &plant,
            scratch
                .0
                .join("link"),
        )?;
        assert_eq!(
            refused(
                &scratch
                    .0
                    .join("link"),
                &pipeline
            ),
            Some(why)
        );
    }
    Ok(())
}

#[test]
fn a_directory_with_a_polaroid_run_directory_is_polaroids() -> Result {
    let (scratch, pipeline) = planted()?;
    let out = scratch
        .0
        .join("out");
    put(&out.join("rows.csv"), "n\n1\n")?;
    fs::create_dir(out.join(".polaroid_run"))?;
    let output = Output::open(&out, &pipeline)?;
    assert_eq!(output.directory(), out.canonicalize()?);
    // a `.polaroid_run` that is a file is refused
    let other = scratch
        .0
        .join("other");
    put(&other.join(".polaroid_run"), "")?;
    let mark = other
        .canonicalize()?
        .join(".polaroid_run");
    let why = format!(
        "`{}` is a link or a file, where a directory must be",
        mark.display()
    );
    assert_eq!(refused(&other, &pipeline), Some(why));
    Ok(())
}

#[test]
fn a_directory_with_other_files_is_refused_until_a_person_hands_it_over() -> Result {
    let (scratch, pipeline) = planted()?;
    let data = scratch
        .0
        .join("data");
    put(&data.join("rows.csv"), "n\n1\n")?;
    let why = format!(
        "`{}` has files and no `.polaroid_run`, so it is not polaroid's: \
         a person must hand it over first",
        data.canonicalize()?
            .display()
    );
    assert_eq!(refused(&data, &pipeline), Some(why));
    assert!(
        !data
            .join(".polaroid_run")
            .exists()
    );
    Output::hand_over(&data, &pipeline)?;
    assert!(
        data.join(".polaroid_run")
            .is_dir()
    );
    assert_eq!(refused(&data, &pipeline), None);
    // handing over refuses what opening refuses
    let above = Output::hand_over(&scratch.0, &pipeline)
        .err()
        .map(|fault| fault.why);
    assert_eq!(above, refused(&scratch.0, &pipeline));
    assert!(
        !scratch
            .0
            .join(".polaroid_run")
            .exists()
    );
    Ok(())
}
