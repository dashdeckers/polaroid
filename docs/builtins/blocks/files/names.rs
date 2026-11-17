//! `write_files` refusing a path: a wrong name, a null, bytes that tell no kind, two rows of one.

use std::fs;

use polaroid_builtins::WriteFiles;
use polaroid_core::{Pointer, Stage, WriteFiles as _};
use polars::prelude::*;
use serde_json::{Value, json};

use super::{args, listed, place, ran};
use crate::Result;
use crate::core_tests::blocks::Scratch;

/// A refusal of `write`: its arg, its row, and why.
type Refused = (Option<Pointer>, Option<usize>, String);

/// The first bytes of a PNG file, which tell its kind.
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

/// Returns the refusal of `write` for rows named `names`, each of the text `x`, into `scratch`.
fn refused(
    names: &[Option<&str>],
    extension: Option<Expr>,
    scratch: &Scratch,
) -> Result<Option<Refused>> {
    let block = WriteFiles {
        directory: "files".into(),
        name: col("name"),
        content: col("content"),
        extension,
    };
    let rows = df!("name" => names, "content" => vec!["x"; names.len()])?;
    Ok(block
        .write(rows, scratch)
        .err()
        .map(|refusal| (refusal.at, refusal.row, refusal.why)))
}

#[test]
fn two_rows_with_one_name_are_refused_with_both_rows_named_and_nothing_is_written() -> Result {
    let (_scratch, output) = place()?;
    for names in [
        ["a", "b", "a"],
        ["A", "b", "a"],
    ] {
        let rows = json!({ "name": names, "text": ["1", "2", "3"] });
        let fault = ran(rows, args(col("name"), col("text"))?, &output)?
            .err()
            .ok_or("no fault")?;
        let why = format!(
            "rows 0 and 2 write `{}.txt`, in letter case or not",
            names[2]
        );
        assert_eq!(
            (fault.at, fault.row, fault.why),
            (Some("/name".into()), Some(2), why)
        );
        assert!(
            !output
                .directory()
                .join("files")
                .exists()
        );
    }
    Ok(())
}

#[test]
fn a_name_with_a_separator_or_a_dotdot_cannot_leave_the_blocks_directory() -> Result {
    let scratch = Scratch::new();
    for name in [
        "../x",
        "a/../../x",
        "/x",
        "\\x",
        "c:x",
        "a//x",
        "x/",
        "",
        ".",
        "x.",
        "con",
        "a\0b",
    ] {
        let why = format!("`{name}.txt` has a name that not every platform allows");
        let refusal = refused(&[Some(name)], Some(lit("txt")), &scratch)?;
        assert_eq!(
            refusal,
            Some((Some("/name".into()), Some(0), why)),
            "{name:?}"
        );
    }
    let long = "x".repeat(251);
    assert_eq!(refused(&[Some(&long)], Some(lit("txt")), &scratch)?, None);
    let longer = "x".repeat(252);
    assert!(refused(&[Some(&longer)], Some(lit("txt")), &scratch)?.is_some());
    let refusal = refused(&[Some("x")], Some(lit("t/xt")), &scratch)?;
    assert!(refusal.is_some_and(|(at, _, _)| at == Some("/name".into())));
    assert_eq!(fs::read_dir(&scratch.0)?.count(), 1);
    Ok(())
}

#[test]
fn a_null_name_or_extension_is_refused_and_a_row_without_content_has_no_file() -> Result {
    let scratch = Scratch::new();
    let refusal = refused(&[Some("a"), None], Some(lit("txt")), &scratch)?;
    let why = "the name is null".to_owned();
    assert_eq!(refusal, Some((Some("/name".into()), Some(1), why)));
    let refusal = refused(&[Some("a")], Some(lit(NULL)), &scratch)?;
    let why = "the extension is null".to_owned();
    assert_eq!(refusal, Some((Some("/extension".into()), Some(0), why)));
    let (_scratch, output) = place()?;
    let rows = json!({ "name": [null, "b"], "text": [null, "2"] });
    ran(rows, args(col("name"), col("text"))?, &output)??;
    let files = listed(
        &output
            .directory()
            .join("files"),
    )?;
    assert_eq!(files, [("b.txt".to_owned(), "2".to_owned())]);
    Ok(())
}

#[test]
fn without_an_extension_the_bytes_tell_it_and_bytes_that_tell_none_are_refused() -> Result {
    let (_scratch, output) = place()?;
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\"/>";
    let content = when(col("n").eq(1))
        .then(lit(PNG))
        .otherwise(lit(svg).cast(DataType::Binary));
    let mut told = args(col("n"), content)?;
    told["extension"] = Value::Null;
    ran(json!({ "n": [1, 2] }), told.clone(), &output)??;
    let files = output
        .directory()
        .join("files");
    assert_eq!(fs::read(files.join("1.png"))?, PNG);
    assert_eq!(fs::read_to_string(files.join("2.svg"))?, svg);
    let scratch = Scratch::new();
    let why = "the bytes do not tell the kind of the file: give an extension".to_owned();
    let refusal = refused(&[Some("a")], None, &scratch)?;
    assert_eq!(refusal, Some((Some("/extension".into()), Some(0), why)));
    let dotted = refused(&[Some("a")], Some(lit(".csv")), &scratch)?;
    assert_eq!(
        (dotted, scratch.text("a.csv")),
        (None, Some("x".to_owned()))
    );
    Ok(())
}

#[test]
fn a_file_where_another_row_puts_a_directory_is_refused_by_the_runner_with_its_row() -> Result {
    let (_scratch, output) = place()?;
    for (names, row) in [
        (["x", "x.txt/y"], 1),
        (["x.txt/y", "x"], 1),
    ] {
        let rows = json!({ "name": names, "text": ["1", "2"] });
        let fault = ran(rows, args(col("name"), col("text"))?, &output)?
            .err()
            .ok_or("no fault")?;
        assert_eq!(
            (fault.stage, fault.row),
            (Stage::Run, Some(row)),
            "{}",
            fault.why
        );
    }
    Ok(())
}
