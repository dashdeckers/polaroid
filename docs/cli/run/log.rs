//! The log of a run: made anew by each run, its lines, and the plans when `--verbose` asks.

use std::fs;

use polars::prelude::df;

use super::{collecting, out, planted, ran, untimed};
use crate::{Result, Scratch, binary};

/// Returns the lines of the log in `scratch`'s output directory, each without its seconds.
fn logged(scratch: &Scratch) -> Result<String> {
    let log = fs::read_to_string(out(scratch)?.join(".polaroid_run/log"))?;
    let lines: String = log
        .lines()
        .map(|line| {
            match line
                .get(..10)
                .map(|seconds| {
                    seconds
                        .trim()
                        .parse::<f64>()
                }) {
                Some(Ok(_)) => format!("{}\n", &line[10..]),
                _ => format!("{line}\n"),
            }
        })
        .collect();
    Ok(untimed(&lines))
}

#[test]
fn the_log_is_made_anew_by_each_run_and_has_the_plans_only_when_verbose() -> Result {
    let scratch = Scratch::new()?;
    planted(&scratch, "n\n1\n", &[])?;
    let out = out(&scratch)?;
    let file = scratch
        .0
        .canonicalize()?
        .join("plant/plant.json");
    let head = |flags: &str| {
        format!(
            "{:?} \"run\" \"plant/plant.json\"{flags}\npolaroid for Polars {}\nchecked 3 nodes, 0 \
             of them incomplete, in … s\npipeline file `{}`\noutput directory `{}`\nwriters \
             `save`, `pq`\n",
            binary().unwrap_or_default(),
            polars::VERSION,
            file.display(),
            out.display()
        )
    };
    let tail = format!(
        "ran in … s\nwrote `rows.csv`, `sub/rows.parquet` into `{}` in … s\n",
        out.display()
    );
    ran(&scratch, &[])?;
    ran(&scratch, &[])?;
    assert_eq!(logged(&scratch)?, format!("{}{tail}", head("")));
    ran(&scratch, &["--verbose"])?;
    let verbose = logged(&scratch)?;
    let (plans, rest) = verbose
        .strip_prefix(&head(" \"--verbose\""))
        .and_then(|rest| rest.split_once("the plan of `pq`:\n"))
        .ok_or("the log starts with its head, then the plans")?;
    assert!(plans.starts_with("the plan of `save`:\n") && plans.contains("rows.csv"));
    assert!(rest.ends_with(&tail) && rest.contains("rows.csv"));
    Ok(())
}

#[test]
fn the_log_has_a_line_for_each_level_of_kept_frames_with_its_size_and_seconds() -> Result {
    let scratch = Scratch::new()?;
    let numbers: Vec<i64> = (1..=100_000).collect();
    let rows: String = numbers
        .iter()
        .map(|n| format!("{n}\n"))
        .collect();
    collecting(&scratch, &format!("n\n{rows}"), &[], &["rows/frame"])?;
    assert_eq!(ran(&scratch, &[])?.status, Some(0));
    let megabytes = df!("n" => numbers)?.estimated_size() as f64 / 1e6;
    assert_eq!(format!("{megabytes:.1}"), "0.8");
    let line = "collected the kept frames `rows/frame`: 0.8 MB held, in … s\n";
    assert!(logged(&scratch)?.contains(line));
    Ok(())
}
