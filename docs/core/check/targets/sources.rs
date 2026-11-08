//! Sources: a node that reads where another writes, and that writer, are both faulty.

use polaroid_core::Stage;
use serde_json::{Result, json};

use super::{file, save, scan, write};
use crate::check::{args_fault, checked, fault, set};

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
fn a_node_that_reads_where_another_writes_and_that_writer_are_both_faulty() -> Result<()> {
    let pipeline = checked(file(json!([
        scan("file", "out/Rows.csv"),
        save("same", "OUT/rows.csv"),
        scan("folder", "plots"),
        write("into", "plots/day/a.csv"),
        scan("apart", "in/rows.csv"),
        save("beside", "in/rows.csv.bak"),
        scan("up", "in/../x.csv"),
        save("x", "x.csv"),
        set(
            write("more", "log.csv"),
            "args",
            json!({ "path": "log.csv", "append": true })
        ),
    ])))?;
    // the very file, compared without case
    assert_eq!(
        fault(&pipeline, "file"),
        reads("out/Rows.csv", "same", "OUT/rows.csv")
    );
    assert_eq!(
        fault(&pipeline, "same"),
        written("OUT/rows.csv", "file", "out/Rows.csv")
    );
    // a folder that is read, and a file written in it
    assert_eq!(
        fault(&pipeline, "folder"),
        reads("plots", "into", "plots/day/a.csv")
    );
    assert_eq!(
        fault(&pipeline, "into"),
        written("plots/day/a.csv", "folder", "plots")
    );
    // a write that appends reads its own target
    assert_eq!(
        fault(&pipeline, "more"),
        reads("log.csv", "more", "log.csv")
    );
    // a file beside the one that is read is another, and a source that steps out is left out
    for id in ["apart", "beside", "up", "x"] {
        assert_eq!(fault(&pipeline, id), None, "{id}");
    }
    Ok(())
}

#[test]
fn a_name_of_a_pattern_stands_for_every_name_it_matches_from_the_same_folder() -> Result<()> {
    let pipeline = checked(file(json!([
        scan("top", "*.csv"),
        save("below", "out/rows.csv"),
        save("beside", "Rows.CSV"),
        scan("one", "d/day_?.csv"),
        save("ten", "d/day_10.csv"),
        scan("class", "p/part_[!5-9].csv"),
        save("five", "p/part_5.csv"),
        write("two", "p/part_2.csv"),
        scan("deep", "logs/**/*.csv"),
        save("far", "logs/a/b"),
        scan("days", "days/*/part-*.csv"),
        save("under", "days/one"),
    ])))?;
    assert_eq!(
        fault(&pipeline, "top"),
        reads("*.csv", "beside", "Rows.CSV")
    );
    assert_eq!(
        fault(&pipeline, "class"),
        reads("p/part_[!5-9].csv", "two", "p/part_2.csv")
    );
    // `**` matches any names, and a pattern's folder is compared with a target's
    assert_eq!(
        fault(&pipeline, "far"),
        written("logs/a/b", "deep", "logs/**/*.csv")
    );
    assert_eq!(
        fault(&pipeline, "under"),
        written("days/one", "days", "days/*/part-*.csv")
    );
    // `*.csv` reads its own folder only, `?` is one character, and a class one of its own
    for id in ["below", "one", "ten", "five"] {
        assert_eq!(fault(&pipeline, id), None, "{id}");
    }
    Ok(())
}

#[test]
fn a_name_that_is_no_glob_is_compared_as_written() -> Result<()> {
    let pipeline = checked(file(json!([
        scan("open", "q/[ab.csv"),
        save("same", "q/[ab.csv"),
        save("a", "q/a.csv"),
        scan("stars", "r/a**b.csv"),
        save("ab", "r/ab.csv"),
    ])))?;
    assert_eq!(
        fault(&pipeline, "open"),
        reads("q/[ab.csv", "same", "q/[ab.csv")
    );
    for id in ["a", "ab"] {
        assert_eq!(fault(&pipeline, id), None, "{id}");
    }
    // Polars refuses `a**b` as a glob too, when it is asked for the columns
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
        scan("in", "out/rows.csv"),
        save("all", "out"),
        write("one", "out/one.csv"),
    ])))?;
    assert_eq!(fault(&pipeline, "in"), reads("out/rows.csv", "all", "out"));
    // `all` shows the clash of a source first, and still clashes with `one`
    assert_eq!(
        fault(&pipeline, "all"),
        written("out", "in", "out/rows.csv")
    );
    assert_eq!(
        fault(&pipeline, "one"),
        args_fault("its target `out/one.csv` and the target `out` of `all` clash")
    );
    Ok(())
}

#[test]
fn paths_are_compared_as_text_so_some_clash_that_differ_and_some_do_not_that_meet() -> Result<()> {
    let pipeline = checked(file(json!([
        scan("rooted", "/data/x.csv"),
        save("data", "data/x.csv"),
    ])))?;
    assert_eq!(
        fault(&pipeline, "rooted"),
        reads("/data/x.csv", "data", "data/x.csv")
    );
    for source in ["", "."] {
        let pipeline = checked(file(json!([
            scan("here", source),
            save("any", "far/away.csv"),
        ])))?;
        assert_eq!(
            fault(&pipeline, "here"),
            reads(source, "any", "far/away.csv"),
            "{source:?}"
        );
    }
    let pipeline = checked(file(json!([
        scan("inside", "/home/me/work/out/x.csv"),
        save("out", "out"),
    ])))?;
    for id in ["inside", "out"] {
        assert_eq!(fault(&pipeline, id), None, "{id}");
    }
    Ok(())
}
