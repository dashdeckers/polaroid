//! The output folder: never the home folder, a root or above the pipeline; taken or handed over.

mod made;

use std::fs;
use std::path::Path;

use polaroid_run::Output;

use super::{Result, planted, put};
use crate::core_tests::blocks::Scratch;

/// Returns why `folder` is refused as the output folder of the pipeline file `pipeline`.
fn refused(
    folder: &Path,
    pipeline: &Path,
) -> Option<String> {
    Output::open(folder, pipeline)
        .err()
        .map(|fault| fault.why)
}

#[test]
fn the_home_folder_a_root_and_the_pipelines_folder_or_above_are_never_an_output_folder() -> Result {
    let scratch = Scratch::new();
    let pipeline = scratch
        .0
        .join("plant/plant.json");
    put(&pipeline, "{}")?;
    let why = |folder: &Path, what: &str| {
        Some(format!(
            "`{}` {what}, and cannot be the output folder",
            folder.display()
        ))
    };
    if let Some(home) = std::env::home_dir() {
        let home = home.canonicalize()?;
        assert_eq!(refused(&home, &pipeline), why(&home, "is the home folder"));
    }
    let root = Path::new("/").canonicalize()?;
    assert_eq!(
        refused(&root, &pipeline),
        why(&root, "is the root of a file system")
    );
    let real = scratch
        .0
        .canonicalize()?;
    for folder in [
        real.join("plant"),
        real.clone(),
    ] {
        let said = why(&folder, "has the pipeline file in it");
        assert_eq!(refused(&folder, &pipeline), said);
    }
    // a folder beside the pipeline file is fine
    assert_eq!(refused(&real.join("plant/out"), &pipeline), None);
    Ok(())
}

#[test]
fn folders_are_compared_by_their_real_paths() -> Result {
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
        "`{}` has the pipeline file in it, and cannot be the output folder",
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
fn a_folder_with_a_polaroid_folder_is_polaroids() -> Result {
    let (scratch, pipeline) = planted()?;
    let out = scratch
        .0
        .join("out");
    put(&out.join("rows.csv"), "n\n1\n")?;
    fs::create_dir(out.join(".polaroid"))?;
    let output = Output::open(&out, &pipeline)?;
    assert_eq!(output.folder(), out.canonicalize()?);
    // a `.polaroid` that is a file is refused
    let other = scratch
        .0
        .join("other");
    put(&other.join(".polaroid"), "")?;
    let mark = other
        .canonicalize()?
        .join(".polaroid");
    let why = format!(
        "`{}` is a link or a file, where a folder must be",
        mark.display()
    );
    assert_eq!(refused(&other, &pipeline), Some(why));
    Ok(())
}

#[test]
fn a_folder_with_other_files_is_refused_until_a_person_hands_it_over() -> Result {
    let (scratch, pipeline) = planted()?;
    let data = scratch
        .0
        .join("data");
    put(&data.join("rows.csv"), "n\n1\n")?;
    let why = format!(
        "`{}` has files and no `.polaroid`, so it is not polaroid's: \
         a person must hand it over first",
        data.canonicalize()?
            .display()
    );
    assert_eq!(refused(&data, &pipeline), Some(why));
    assert!(
        !data
            .join(".polaroid")
            .exists()
    );
    Output::hand_over(&data, &pipeline)?;
    assert!(
        data.join(".polaroid")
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
            .join(".polaroid")
            .exists()
    );
    Ok(())
}
