//! Loading a document from its file and saving it back, without checking it.

use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use serde::de::IgnoredAny;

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
        let parsed = |e: serde_json::Error| {
            let message = e.to_string();
            let at = format!(" at line {} column {}", e.line(), e.column());
            let message = message
                .strip_suffix(&at)
                .unwrap_or(&message);
            let why = format!(
                "{}, line {}, column {}: {message}",
                path.display(),
                e.line(),
                e.column()
            );
            Fault::new(Stage::File, why)
        };
        serde_json::from_reader::<_, IgnoredAny>(BufReader::new(file)).map_err(parsed)?;
        let text = std::fs::read_to_string(path).map_err(|e| failed(path, e))?;
        serde_json::from_str::<Unique>(&text)
            .and_then(|_| serde_json::from_str(&text))
            .map_err(parsed)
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

/// Makes a fault of the file at `path`, with the reason the system gave.
fn failed(
    path: &Path,
    why: impl fmt::Display,
) -> Fault {
    Fault::new(Stage::File, format!("{}: {why}", path.display()))
}
