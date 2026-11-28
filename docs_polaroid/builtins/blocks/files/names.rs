//! `write_files` refusing a path: a wrong name, a null, bytes that tell no kind, a clash of rows.

use std::cell::RefCell;
use std::fs::{self, File};
use std::path::Path;

use polaroid_builtins::WriteFiles;
use polaroid_core::{Directory, Pointer, Refusal, WriteFiles as _};
use polars::prelude::*;
use serde_json::{Value, json};

use super::{args, listed, place, ran};
use crate::Result;

/// A refusal of `write`: its arg, its row, and why.
type Refused = (Option<Pointer>, Option<usize>, String);

/// The end of the refusal of a name of a file that Windows does not allow.
const WINDOWS: &str = "of a file on Windows, whose rules polaroid keeps on every platform";

/// The first bytes of a PNG file, which tell its kind.
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

/// A directory that makes no file: it keeps the first path asked of it, and refuses it.
#[derive(Default)]
struct Shut(RefCell<Option<String>>);

impl Directory for Shut {
    fn create(
        &self,
        name: &Path,
    ) -> std::result::Result<File, Refusal> {
        self.0
            .borrow_mut()
            .get_or_insert_with(|| {
                name.to_string_lossy()
                    .into_owned()
            });
        Err(Refusal::of("the directory is shut"))
    }
}

/// Returns the first path `write` asks for rows named `names` of the text `x`, or its refusal.
fn asked(
    names: &[Option<&str>],
    extension: Option<Expr>,
) -> Result<std::result::Result<String, Refused>> {
    let block = WriteFiles {
        directory: "files".into(),
        name: col("name"),
        content: col("content"),
        extension,
    };
    let rows = df!("name" => names, "content" => vec!["x"; names.len()])?;
    let shut = Shut::default();
    let refusal = block
        .write(rows, &shut)
        .err()
        .ok_or("a shut directory made a file")?;
    Ok(match shut.0.take() {
        Some(path) => Ok(path),
        None => Err((refusal.at, refusal.row, refusal.why)),
    })
}

/// Returns the refusal at `at` of the first row, for `why`.
fn first(
    at: &str,
    why: String,
) -> std::result::Result<String, Refused> {
    Err((Some(at.into()), Some(0), why))
}

#[test]
fn two_rows_with_one_name_are_refused_with_both_rows_named_and_nothing_is_written() -> Result {
    for names in [
        ["a", "b", "a"],
        ["A", "b", "a"],
    ] {
        let why = format!(
            "rows 0 and 2 write `{}.txt`, in letter case or not",
            names[2]
        );
        let refusal = asked(&names.map(Some), Some(lit("txt")))?;
        assert_eq!(refusal, Err((Some("/name".into()), Some(2), why)));
    }
    Ok(())
}

#[test]
fn a_file_where_another_row_puts_a_directory_is_refused_with_both_rows_before_any_file() -> Result {
    let file = "as a file and as a directory";
    let directory = "as a directory and as a file";
    for (names, part, how) in [
        (["x", "x.txt/y"], "x.txt", file),
        (["x.txt/y", "x"], "x.txt", directory),
        (["x", "X.TXT/y"], "X.TXT", file),
        (["X.TXT/y", "x"], "x.txt", directory),
    ] {
        let why = format!("rows 0 and 1 write `{part}` {how}, in letter case or not");
        let refusal = asked(&names.map(Some), Some(lit("txt")))?;
        assert_eq!(refusal, Err((Some("/name".into()), Some(1), why)));
    }
    let both = asked(&["A/x", "a/y"].map(Some), Some(lit("txt")))?;
    assert_eq!(both, Ok("A/x.txt".into()));
    Ok(())
}

#[test]
fn a_name_with_a_separator_or_a_dotdot_cannot_leave_the_blocks_directory() -> Result {
    for (name, wrong) in [
        ("../x", ".."),
        ("a/../../x", ".."),
        ("/x", ""),
        ("\\x", ""),
        ("a//x", ""),
        ("c:x", "c:x.txt"),
        ("con", "con.txt"),
        ("a\0b", "a\0b.txt"),
        ("12:30", "12:30.txt"),
    ] {
        let why = format!("`{wrong}` is no name {WINDOWS}");
        let refusal = asked(&[Some(name)], Some(lit("txt")))?;
        assert_eq!(refusal, first("/name", why), "{name:?}");
    }
    for name in ["", "x/"] {
        let why = format!("the file of `{name}` has no name");
        assert_eq!(asked(&[Some(name)], Some(lit("txt")))?, first("/name", why));
    }
    for (name, path) in [
        ("x.", "x..txt"),
        (".", "..txt"),
        ("x ", "x .txt"),
        ("a\\b", "a/b.txt"),
    ] {
        assert_eq!(asked(&[Some(name)], Some(lit("txt")))?, Ok(path.into()));
    }
    let long = "x".repeat(251);
    assert!(asked(&[Some(&long)], Some(lit("txt")))?.is_ok());
    let longer = "x".repeat(252);
    assert!(asked(&[Some(&longer)], Some(lit("txt")))?.is_err());
    Ok(())
}

#[test]
fn a_bad_extension_is_refused_at_extension_and_a_device_name_is_one_only_before_the_dot() -> Result
{
    for (extension, wrong) in [
        ("t/xt", "t/xt"),
        ("", ""),
        (".", ""),
        ("png.", "png."),
        ("c:", "c:"),
    ] {
        let why = format!("`{wrong}` is no extension {WINDOWS}");
        let refusal = asked(&[Some("x")], Some(lit(extension)))?;
        assert_eq!(refusal, first("/extension", why), "{extension:?}");
    }
    assert_eq!(asked(&[Some("x")], Some(lit("con")))?, Ok("x.con".into()));
    Ok(())
}

#[test]
fn a_null_name_or_extension_is_refused_and_a_row_without_content_has_no_file() -> Result {
    let refusal = asked(&[Some("a"), None], Some(lit("txt")))?;
    let why = "the name is null".to_owned();
    assert_eq!(refusal, Err((Some("/name".into()), Some(1), why)));
    let refusal = asked(&[Some("a")], Some(lit(NULL)))?;
    let why = "the extension is null".to_owned();
    assert_eq!(refusal, Err((Some("/extension".into()), Some(0), why)));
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
    let why = "the bytes do not tell the kind of the file: give an extension".to_owned();
    let refusal = asked(&[Some("a")], None)?;
    assert_eq!(refusal, Err((Some("/extension".into()), Some(0), why)));
    assert_eq!(asked(&[Some("a")], Some(lit(".csv")))?, Ok("a.csv".into()));
    Ok(())
}
