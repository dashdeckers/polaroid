//! A pipeline's directory whose name has `[`, `*` or `?`: each relative source reads in it alone.

use std::fs;
use std::path::Path;

use polars::prelude::*;
use serde_json::{Value, json};

use super::{framed, scan_in};
use crate::core_tests::blocks::Scratch;
use crate::{Result, numbers, parquet, sorted};

/// Each directory name that Polars would read as a glob, beside a directory that the glob matches.
const NAMES: [(&str, &str); 2] = [
    ("data [old]", "data o"),
    ("a*b?c", "aXbYc"),
];

/// Writes the files of the tests into `directory` inside `scratch`, their numbers starting at `a`.
fn files(
    scratch: &Scratch,
    directory: &str,
    a: i64,
) -> Result {
    let at = |name: &str| format!("{directory}/{name}");
    parquet(scratch, &at("rows.parquet"), df!("a" => [a])?)?;
    parquet(scratch, &at("parts/one.parquet"), df!("a" => [a])?)?;
    parquet(scratch, &at("parts/two.parquet"), df!("a" => [a + 1])?)?;
    parquet(scratch, &at("hive/day=2/p.parquet"), df!("a" => [a])?)?;
    parquet(scratch, &at("elsewhere/p.parquet"), df!("a" => [a + 4])?)?;
    fs::create_dir_all(
        scratch
            .0
            .join(at("eu")),
    )?;
    fs::write(
        scratch
            .0
            .join(at("eu/one.csv")),
        format!("a\n{a}\n"),
    )?;
    fs::write(
        scratch
            .0
            .join(at("eu/two.csv")),
        format!("a\n{}\n", a + 1),
    )?;
    #[cfg(unix)]
    std::os::unix::fs::symlink(
        scratch
            .0
            .join(at("elsewhere")),
        scratch
            .0
            .join(at("linked")),
    )?;
    Ok(())
}

/// Returns the frame of `block` with `args` in the pipeline's directory `directory`, sorted by `a`.
fn read_in(
    directory: &Path,
    block: &str,
    args: Value,
) -> Result<DataFrame> {
    sorted(framed(&scan_in(block, args, directory)?, "scan")?, "a")
}

#[test]
fn every_kind_of_relative_source_reads_in_a_pipelines_directory_whose_name_has_glob_characters()
-> Result {
    let scratch = Scratch::new();
    for (name, matched) in NAMES {
        files(&scratch, name, 1)?;
        files(&scratch, matched, 7)?;
        let directory = scratch.0.join(name);
        let mut cases = vec![
            ("scan_parquet", json!({ "path": "rows.parquet" }), vec![1]),
            ("scan_parquet", json!({ "path": "parts" }), vec![1, 2]),
            (
                "scan_parquet",
                json!({ "path": "parts/*.parquet" }),
                vec![1, 2],
            ),
            (
                "scan_parquet",
                json!({ "path": "parts", "each_file": true }),
                vec![1, 2],
            ),
            (
                "scan_parquet",
                json!({ "path": "parts/*.parquet", "each_file": true }),
                vec![1, 2],
            ),
            ("scan_csv", json!({ "path": "eu/one.csv" }), vec![1]),
            ("scan_csv", json!({ "path": "eu/*.csv" }), vec![1, 2]),
        ];
        if cfg!(unix) {
            cases.push(("scan_parquet", json!({ "path": "linked" }), vec![5]));
            cases.push((
                "scan_parquet",
                json!({ "path": "linked/*.parquet" }),
                vec![5],
            ));
        }
        for (block, args, a) in cases {
            let read = read_in(&directory, block, args.clone())?;
            assert_eq!(numbers(&read, "a")?, a, "{name}: {args}");
        }
    }
    Ok(())
}

#[test]
fn hive_columns_below_a_directory_are_found_in_a_pipelines_directory_whose_name_has_glob_characters()
-> Result {
    let scratch = Scratch::new();
    for (name, matched) in NAMES {
        files(&scratch, name, 1)?;
        files(&scratch, matched, 7)?;
        let directory = scratch.0.join(name);
        for each_file in [false, true] {
            let args = json!({ "path": "hive", "each_file": each_file });
            let read = read_in(&directory, "scan_parquet", args)?;
            assert_eq!(read, df!("a" => [1i64], "day" => [2i64])?, "{name}");
        }
    }
    Ok(())
}

#[test]
fn glob_off_reads_a_path_as_plain_text_also_in_a_pipelines_directory_whose_name_has_glob_characters()
-> Result {
    let scratch = Scratch::new();
    for (name, matched) in NAMES {
        for (directory, a) in [(name, 1), (matched, 7)] {
            let at = |path: &str| format!("{directory}/{path}");
            parquet(
                &scratch,
                &at("exports [old]/trips.parquet"),
                df!("a" => [a])?,
            )?;
            parquet(
                &scratch,
                &at("exports o/trips.parquet"),
                df!("a" => [a + 1])?,
            )?;
            fs::write(
                scratch
                    .0
                    .join(at("eu [old].csv")),
                format!("a\n{a}\n"),
            )?;
        }
        let directory = scratch.0.join(name);
        let trips = "exports [old]/trips.parquet";
        for (block, args, a) in [
            ("scan_parquet", json!({ "path": trips, "glob": false }), 1),
            (
                "scan_parquet",
                json!({ "path": trips, "glob": false, "each_file": true }),
                1,
            ),
            (
                "scan_parquet",
                json!({ "path": "exports [old]", "glob": false }),
                1,
            ),
            (
                "scan_parquet",
                json!({ "path": "exports [old]", "glob": false, "each_file": true }),
                1,
            ),
            (
                "scan_csv",
                json!({ "path": "eu [old].csv", "glob": false }),
                1,
            ),
            ("scan_parquet", json!({ "path": trips }), 2),
        ] {
            let read = read_in(&directory, block, args.clone())?;
            assert_eq!(numbers(&read, "a")?, [a], "{name}: {args}");
        }
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn a_glob_in_a_pipelines_directory_whose_name_is_not_text_is_a_fault_and_never_anothers_rows()
-> Result {
    use std::os::unix::ffi::OsStrExt;
    let scratch = Scratch::new();
    let directory = scratch
        .0
        .join(std::ffi::OsStr::from_bytes(b"n\xFFu"));
    if fs::create_dir(&directory).is_err() {
        return Ok(());
    }
    files(&scratch, "n\u{FFFD}u", 7)?;
    for (block, path) in [
        ("scan_parquet", "parts/*.parquet"),
        ("scan_parquet", "hive/*/*.parquet"),
        ("scan_csv", "eu/*.csv"),
    ] {
        let pipeline = scan_in(block, json!({ "path": path }), &directory)?;
        assert!(framed(&pipeline, "scan").is_err(), "{path}");
        assert_eq!(
            pipeline
                .faults()
                .count(),
            1,
            "{path}"
        );
    }
    Ok(())
}

#[test]
fn a_path_that_starts_with_a_tilde_is_read_below_the_pipelines_directory() -> Result {
    let scratch = Scratch::new();
    parquet(&scratch, "pipe/~/rows.parquet", df!("a" => [3i64])?)?;
    let directory = scratch
        .0
        .join("pipe");
    let read = read_in(
        &directory,
        "scan_parquet",
        json!({ "path": "~/rows.parquet" }),
    )?;
    assert_eq!(numbers(&read, "a")?, [3]);
    let missing = scan_in(
        "scan_parquet",
        json!({ "path": "~/none.parquet" }),
        &directory,
    )?;
    let whole = directory.join("~/none.parquet");
    let said: Vec<String> = missing
        .faults()
        .map(|fault| fault.to_string())
        .collect();
    assert!(
        said.iter()
            .any(|said| said.contains(
                &whole
                    .display()
                    .to_string()
            )),
        "{said:?}"
    );
    Ok(())
}
