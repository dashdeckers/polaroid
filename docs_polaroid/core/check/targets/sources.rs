//! Sources: a node that reads in the output directory where another writes, and that writer.

use polaroid_core::Stage;
use serde_json::{Result, json};

use super::{each, file, save, scan, write};
use crate::check::{args_fault, checked, fault, node, set};

/// Returns the fault of a reader of `source` that `writer` writes as `target`.
fn reads(
    source: &str,
    writer: &str,
    target: &str,
) -> Option<(Stage, String)> {
    args_fault(&format!(
        "reads `{source}`, which `{writer}` writes as `{target}`"
    ))
}

/// Returns the fault of a writer of `target` that `reader` reads as `source`.
fn written(
    target: &str,
    reader: &str,
    source: &str,
) -> Option<(Stage, String)> {
    args_fault(&format!(
        "its target `{target}` is read by `{reader}` as `{source}`"
    ))
}

#[test]
fn a_source_in_the_output_directory_and_its_writer_are_both_faulty() -> Result<()> {
    let pipeline = checked(file(json!([
        scan("file", "out/rows.csv"),
        save("save", "rows.csv"),
        scan("case", "OUT/Rows.csv"),
        scan("dot", "./out/rows.csv"),
        scan("directory", "out/pics"),
        write("into", "pics/day/a.csv"),
        scan("inside", "out/plots/a.png"),
        each("plots", "plots"),
        set(
            write("more", "log.csv"),
            "args",
            json!({ "path": "log.csv", "reads": ["out/log.csv"] })
        ),
    ])))?;
    assert_eq!(
        fault(&pipeline, "file"),
        reads("out/rows.csv", "save", "rows.csv")
    );
    assert_eq!(
        fault(&pipeline, "save"),
        written("rows.csv", "file", "out/rows.csv")
    );
    assert_eq!(
        fault(&pipeline, "case"),
        reads("OUT/Rows.csv", "save", "rows.csv"),
        "without case, and after a leading `.`"
    );
    assert_eq!(
        fault(&pipeline, "dot"),
        reads("./out/rows.csv", "save", "rows.csv")
    );
    assert_eq!(
        fault(&pipeline, "directory"),
        reads("out/pics", "into", "pics/day/a.csv"),
        "a directory read, a directory written, and a node that reads its own target"
    );
    assert_eq!(
        fault(&pipeline, "plots"),
        written("plots", "inside", "out/plots/a.png")
    );
    assert_eq!(
        fault(&pipeline, "more"),
        reads("out/log.csv", "more", "log.csv")
    );
    Ok(())
}

#[test]
fn a_source_read_as_plain_text_is_compared_by_its_name_and_one_read_as_a_glob_by_what_it_matches()
-> Result<()> {
    let plain = |path: &str| json!({ "path": path, "plain": true });
    let pipeline = checked(file(json!([
        set(
            node("plain", "echo", json!([])),
            "args",
            plain("out/rows [1].csv")
        ),
        scan("glob", "out/rows [1].csv"),
        save("save", "rows [1].csv"),
    ])))?;
    assert_eq!(
        fault(&pipeline, "plain"),
        reads("out/rows [1].csv", "save", "rows [1].csv")
    );
    assert_eq!(fault(&pipeline, "glob"), None);
    let mut bracketed = file(json!([
        set(
            node("plain", "echo", json!([])),
            "args",
            plain("out [x]/rows.csv")
        ),
        save("save", "rows.csv"),
    ]));
    bracketed["directory"] = json!("out [x]");
    assert_eq!(
        fault(&checked(bracketed)?, "plain"),
        reads("out [x]/rows.csv", "save", "rows.csv")
    );
    Ok(())
}

#[test]
fn a_source_outside_the_output_directory_by_its_text_is_not_compared() -> Result<()> {
    let pipeline = checked(file(json!([
        scan("data", "data/rows.csv"),
        save("written", "data/rows.csv"),
        scan("absolute", "/home/me/work/out/data/rows.csv"),
        scan("rooted", "/out/data/rows.csv"),
        scan("up", "../work/out/data/rows.csv"),
        scan("longer", "output/data/rows.csv"),
    ])))?;
    for id in [
        "data", "written", "absolute", "rooted", "up", "longer",
    ] {
        assert_eq!(fault(&pipeline, id), None, "{id}");
    }
    Ok(())
}

#[test]
fn a_name_of_a_pattern_stands_for_every_name_it_matches_from_the_same_directory() -> Result<()> {
    let pipeline = checked(file(json!([
        scan("top", "out/*.csv"),
        save("below", "day/rows.csv"),
        save("beside", "Rows.CSV"),
        scan("one", "out/d/day_?.csv"),
        save("ten", "d/day_10.csv"),
        scan("class", "out/p/part_[!5-9].csv"),
        save("five", "p/part_5.csv"),
        write("two", "p/part_2.csv"),
        scan("deep", "out/logs/**/*.csv"),
        save("far", "logs/a/b"),
        scan("days", "out/days/*/part-*.csv"),
        save("under", "days/one"),
    ])))?;
    assert_eq!(
        fault(&pipeline, "top"),
        reads("out/*.csv", "beside", "Rows.CSV")
    );
    assert_eq!(
        fault(&pipeline, "class"),
        reads("out/p/part_[!5-9].csv", "two", "p/part_2.csv")
    );
    assert_eq!(
        fault(&pipeline, "far"),
        written("logs/a/b", "deep", "out/logs/**/*.csv"),
        "`**` matches any names, and a pattern's directory is compared with a target's"
    );
    assert_eq!(
        fault(&pipeline, "under"),
        written("days/one", "days", "out/days/*/part-*.csv")
    );
    for id in ["below", "one", "ten", "five"] {
        assert_eq!(fault(&pipeline, id), None, "{id}");
    }
    Ok(())
}

#[test]
fn a_name_that_is_no_glob_is_compared_as_written() -> Result<()> {
    let pipeline = checked(file(json!([
        scan("open", "out/q/[ab.csv"),
        save("same", "q/[ab.csv"),
        save("a", "q/a.csv"),
        scan("stars", "out/r/a**b.csv"),
        save("ab", "r/ab.csv"),
    ])))?;
    assert_eq!(
        fault(&pipeline, "open"),
        reads("out/q/[ab.csv", "same", "q/[ab.csv")
    );
    for id in ["a", "ab"] {
        assert_eq!(fault(&pipeline, id), None, "{id}");
    }
    let refused = "Polars cannot tell its columns: invalid glob pattern given";
    assert_eq!(
        fault(&pipeline, "stars"),
        Some((Stage::Columns, refused.to_owned()))
    );
    Ok(())
}

#[test]
fn both_clashes_are_judged_among_the_nodes_that_were_sound_before_either() -> Result<()> {
    let pipeline = checked(file(json!([
        scan("in", "out/all/rows.csv"),
        save("all", "all"),
        write("one", "all/one.csv"),
    ])))?;
    assert_eq!(
        fault(&pipeline, "in"),
        reads("out/all/rows.csv", "all", "all")
    );
    assert_eq!(
        fault(&pipeline, "all"),
        written("all", "in", "out/all/rows.csv"),
        "`all` shows the clash of a source first, and still clashes with `one`"
    );
    assert_eq!(
        fault(&pipeline, "one"),
        args_fault("its target `all/one.csv` and the target `all` of `all` clash")
    );
    Ok(())
}
