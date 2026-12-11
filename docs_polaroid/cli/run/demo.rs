//! The demo of a release, `demo/fan_hall.json`: it has no fault, and a run writes all it says.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::{names, untimed};
use crate::{Ran, Result, Scratch};

/// The pictures of the six fans, each named by its hall and its fan.
const FANS: [&str; 6] = [
    "paint_shop-east.png",
    "paint_shop-north.png",
    "paint_shop-south.png",
    "weld_shop-cellar.png",
    "weld_shop-roof.png",
    "weld_shop-west.png",
];

/// Copies the demo to `demo/fan_hall.json`, and puts `utils` with its groups in the user directory.
fn unpacked(scratch: &Scratch) -> Result {
    let demo = fs::read_to_string("../demo/fan_hall.json")?;
    scratch.write("demo/fan_hall.json", &demo)?;
    scratch.install("user/plugins/utils")?;
    for entry in fs::read_dir(Path::new("../polaroid_utils/groups"))? {
        let path = entry?.path();
        let name = path
            .file_name()
            .ok_or("a group file has a name")?;
        let to = format!("user/plugins/utils/groups/{}", name.display());
        scratch.write(&to, &fs::read_to_string(&path)?)?;
    }
    Ok(())
}

#[test]
fn the_demo_has_no_fault_and_no_incomplete_node() -> Result {
    let scratch = Scratch::new()?;
    unpacked(&scratch)?;
    let checked = scratch.polaroid("", &["check", "demo/fan_hall.json"])?;
    assert_eq!((checked.status, checked.err), (Some(0), String::new()));
    let printed: Value = serde_json::from_str(&checked.out)?;
    assert_eq!(printed.get("faults"), Some(&json!([])));
    assert_eq!(printed.get("incomplete"), Some(&json!([])));
    Ok(())
}

#[test]
fn a_run_of_the_demo_writes_its_tables_and_pictures_and_its_summary_begins_with_the_loudest_fan()
-> Result {
    let scratch = Scratch::new()?;
    unpacked(&scratch)?;
    let out = scratch
        .0
        .canonicalize()?
        .join("demo/out");
    let ran = scratch.polaroid("", &["run", "demo/fan_hall.json"])?;
    let done = Ran {
        status: Some(0),
        out: String::new(),
        err: format!(
            "wrote `samples.parquet`, `summary.csv`, `waves`, `peaks`, `album` into `{}` in … s\n",
            out.display()
        ),
    };
    let ran = Ran {
        err: untimed(&ran.err),
        ..ran
    };
    assert_eq!(ran, done);
    assert_eq!(names(&out.join("waves"))?, FANS);
    assert_eq!(names(&out.join("peaks"))?, FANS);
    assert_eq!(names(&out.join("album"))?, ["bands.png", "loudness.png"]);
    let summary = fs::read_to_string(out.join("summary.csv"))?;
    let loudest = summary
        .lines()
        .nth(1);
    assert!(loudest.is_some_and(|row| row.starts_with("roof,weld shop,")));
    Ok(())
}
