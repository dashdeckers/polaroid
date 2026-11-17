//! Loading a document from its file and saving it back, without checking it.

use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use serde::de::{DeserializeOwned, IgnoredAny};

use crate::document::Document;
use crate::document::unique::Unique;
use crate::fault::{Fault, Stage};

impl Document {
    /// Loads the document at `path`, a file whose JSON is read up to its first mistake only.
    pub fn load(path: impl AsRef<Path>) -> Result<Document, Fault> {
        let path = path.as_ref();
        let file = match std::fs::metadata(path) {
            Ok(metadata) if !metadata.is_file() => Err(failed(path, "it is not a file")),
            _ => File::open(path).map_err(|e| failed(path, e)),
        }?;
        let parsed = |why: String| Fault::new(Stage::File, format!("{}, {why}", path.display()));
        serde_json::from_reader::<_, IgnoredAny>(BufReader::new(file))
            .map_err(|e| parsed(said(&e)))?;
        let text = std::fs::read_to_string(path).map_err(|e| failed(path, e))?;
        parse(&text).map_err(parsed)
    }

    /// Writes the document in place as JSON, indented by two spaces and ending in a newline.
    pub fn save(
        &self,
        path: impl AsRef<Path>,
    ) -> Result<(), Fault> {
        let path = path.as_ref();
        let mut text = serde_json::to_string_pretty(self).map_err(|e| failed(path, e))?;
        text.push('\n');
        std::fs::write(path, text).map_err(|e| failed(path, e))
    }
}

/// Reads `text` as JSON as a pipeline file is read, refusing a key twice: "line 4, column 39: …".
pub fn parse<T: DeserializeOwned>(text: &str) -> Result<T, String> {
    serde_json::from_str::<Unique>(text)
        .and_then(|_| serde_json::from_str(text))
        .map_err(|e| said(&e))
}

/// Says a mistake of serde's at its line and column first, and not again at its end.
fn said(e: &serde_json::Error) -> String {
    let message = e.to_string();
    let at = format!(" at line {} column {}", e.line(), e.column());
    let message = message
        .strip_suffix(&at)
        .unwrap_or(&message);
    format!("line {}, column {}: {message}", e.line(), e.column())
}

/// Makes a fault of the file at `path`, with the reason the system gave.
fn failed(
    path: &Path,
    why: impl fmt::Display,
) -> Fault {
    Fault::new(Stage::File, format!("{}: {why}", path.display()))
}
