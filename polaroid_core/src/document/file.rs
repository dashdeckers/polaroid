//! Reading a document from its file and writing it back, as it is: nothing is checked.

use std::fmt;
use std::path::Path;

use crate::document::Document;
use crate::document::unique::Unique;
use crate::fault::{Fault, Stage};

impl Document {
    /// The document in the file at `path`, or a fault of the file that starts with the path.
    pub fn load(path: impl AsRef<Path>) -> Result<Document, Fault> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).map_err(|e| failed(path, e))?;
        serde_json::from_str::<Unique>(&text)
            .and_then(|_| serde_json::from_str(&text))
            .map_err(|e| {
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
            })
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

/// A fault of the file at `path`: the path, then the reason the system gave.
fn failed(
    path: &Path,
    why: impl fmt::Display,
) -> Fault {
    Fault::new(Stage::File, format!("{}: {why}", path.display()))
}
