//! `write_files`: a file for each row, named by an expression, in a directory of its own.

use std::collections::HashMap;
use std::io::Write as _;
use std::path::Path;

use file_format::FileFormat;
use polaroid_core::{Block, Directory, Input, Refusal};
use polars::prelude::{DataFrame, DataType, Expr, IntoLazy, LazyFrame, NULL, col, lit};
use sanitize_filename::{OptionsForCheck, is_sanitized_with_options};
use schemars::JsonSchema;
use serde::Deserialize;

/// A file to write: its row, its path inside the directory, and its bytes.
type File<'a> = (usize, String, &'a [u8]);

/// Writes a file for each row into its directory, named by `name`, with the bytes of `content`.
#[derive(Deserialize, JsonSchema)]
pub struct WriteFiles {
    /// The directory it writes, inside the output directory; a run replaces it whole.
    pub directory: String,
    /// The path of each file inside the directory, without its extension; `/` parts directories.
    pub name: Expr,
    /// The bytes or the text of each file; a row where it is null has no file.
    pub content: Expr,
    /// The extension of each file, `png` or `.png`; when left out, the bytes tell it.
    #[serde(default)]
    pub extension: Option<Expr>,
}

impl WriteFiles {
    /// Returns the columns it reads of each row: `content`, and `name` and `extension` as text.
    fn read(&self) -> [Expr; 3] {
        let text = |expr: Expr, name: &str| {
            expr.cast(DataType::String)
                .alias(name)
        };
        let extension = self
            .extension
            .clone()
            .unwrap_or(lit(NULL));
        [
            self.content
                .clone()
                .alias("content"),
            text(self.name.clone(), "name"),
            text(extension, "extension"),
        ]
    }
}

impl Block for WriteFiles {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    /// Hands the frame on, and refuses a content that is neither bytes nor text, from its columns.
    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        let columns = input
            .frame
            .clone()
            .select(self.read())
            .collect_schema()?;
        match columns.get("content") {
            Some(DataType::Binary | DataType::String) => Ok([input.frame]),
            kind => {
                let kind = kind.map_or("missing".to_owned(), ToString::to_string);
                let why = format!("a file has bytes or text, and the content is {kind}");
                Err(Refusal::at("/content", why))
            }
        }
    }
}

impl polaroid_core::WriteFiles for WriteFiles {
    fn target(&self) -> &Path {
        Path::new(&self.directory)
    }

    /// Works out every file first, refusing a wrong path or two rows of one, then writes in order.
    fn write(
        &self,
        rows: DataFrame,
        to: &dyn Directory,
    ) -> Result<(), Refusal> {
        let read = rows
            .lazy()
            .select(self.read())
            .with_column(col("content").cast(DataType::Binary))
            .collect()?;
        let given = self
            .extension
            .is_some();
        for (row, path, bytes) in files(&read, given)? {
            let of_row = |refusal: Refusal| Refusal {
                row: Some(row),
                ..refusal
            };
            to.create(Path::new(&path))
                .map_err(of_row)?
                .write_all(bytes)
                .map_err(|e| of_row(Refusal::of(format!("cannot write `{path}`: {e}"))))?;
        }
        Ok(())
    }
}

/// Returns each file of `read`, its rows without content left out, or the first row refused.
fn files(
    read: &DataFrame,
    given: bool,
) -> Result<Vec<File<'_>>, Refusal> {
    let contents = read
        .column("content")?
        .binary()?;
    let names = read
        .column("name")?
        .str()?;
    let extensions = read
        .column("extension")?
        .str()?;
    let mut files = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    let rows = contents
        .iter()
        .zip(names.iter())
        .zip(extensions.iter())
        .enumerate();
    for (row, ((bytes, name), extension)) in rows {
        let Some(bytes) = bytes else {
            continue;
        };
        let at = |at: &str, why: String| Refusal {
            row: Some(row),
            ..Refusal::at(at, why)
        };
        let name = name.ok_or_else(|| at("/name", "the name is null".into()))?;
        let extension = match extension {
            Some(extension) => extension
                .strip_prefix('.')
                .unwrap_or(extension)
                .to_owned(),
            None if given => return Err(at("/extension", "the extension is null".into())),
            None => told(bytes).ok_or_else(|| {
                let why = "the bytes do not tell the kind of the file: give an extension";
                at("/extension", why.into())
            })?,
        };
        let path = path(name, &extension).ok_or_else(|| {
            let why = format!("`{name}.{extension}` has a name that not every platform allows");
            at("/name", why)
        })?;
        if let Some(earlier) = seen.insert(path.to_lowercase(), row) {
            let why = format!("rows {earlier} and {row} write `{path}`, in letter case or not");
            return Err(at("/name", why));
        }
        files.push((row, path, bytes));
    }
    Ok(files)
}

/// Returns `name.extension` parted by `/`, if each of its names is one every platform allows.
fn path(
    name: &str,
    extension: &str,
) -> Option<String> {
    let mut names: Vec<String> = name
        .split(['/', '\\'])
        .map(str::to_owned)
        .collect();
    let last = names.last_mut()?;
    let plain = is_name(last) && is_name(extension);
    last.push('.');
    last.push_str(extension);
    (plain
        && names
            .iter()
            .all(|name| is_name(name)))
    .then(|| names.join("/"))
}

/// Checks whether `name` is one name of a file on every platform, by the rules of Windows.
fn is_name(name: &str) -> bool {
    let windows = OptionsForCheck {
        windows: true,
        truncate: true,
    };
    !name.is_empty() && is_sanitized_with_options(name, windows)
}

/// Returns the extension the bytes tell, unless they are empty, plain text or unknown.
fn told(bytes: &[u8]) -> Option<String> {
    match FileFormat::from_bytes(bytes) {
        FileFormat::Empty | FileFormat::PlainText | FileFormat::ArbitraryBinaryData => None,
        kind => Some(
            kind.extension()
                .to_owned(),
        ),
    }
}
