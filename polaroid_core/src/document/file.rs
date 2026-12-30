//! Loading a document from its file and saving it back, without checking it.

use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use serde::de::{DeserializeOwned, IgnoredAny};

use crate::document::Document;
use crate::document::unique::Unique;
use crate::fault::{Fault, Stage};

/// The reason a JSON file is not read: the system's, or the first mistake of its JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unread {
    /// The system's reason, or that the path is no regular file: "it is not a file".
    File(String),
    /// The first mistake of its JSON, at its line and column first: "line 4, column 39: …".
    Json(String),
}

/// Reads the JSON file at `path` as a pipeline file is read: up to its first mistake only.
pub fn read<T: DeserializeOwned>(path: &Path) -> Result<T, Unread> {
    let system = |e: std::io::Error| Unread::File(e.to_string());
    let file = match std::fs::metadata(path) {
        Ok(metadata) if !metadata.is_file() => Err(Unread::File("it is not a file".to_owned())),
        _ => File::open(path).map_err(system),
    }?;
    let json = |e: serde_json::Error| Unread::Json(located(&e));
    let mut file = BufReader::new(file);
    // the mark of the byte order, which tools of Windows write first, says nothing in UTF-8
    let mark = "\u{feff}";
    if file
        .fill_buf()
        .map_err(system)?
        .starts_with(mark.as_bytes())
    {
        file.consume(mark.len());
    }
    serde_json::from_reader::<_, IgnoredAny>(file).map_err(json)?;
    let text = std::fs::read_to_string(path).map_err(system)?;
    let text = text.trim_start_matches(mark);
    serde_json::from_str::<Unique>(text)
        .and_then(|_| serde_json::from_str(text))
        .map_err(json)
}

impl Document {
    /// Loads the document at `path` by `read`, a fault of the file after its path.
    pub fn load(path: impl AsRef<Path>) -> Result<Document, Fault> {
        let path = path.as_ref();
        read(path).map_err(|unread| {
            let why = match unread {
                Unread::File(why) => format!(": {why}"),
                Unread::Json(why) => format!(", {why}"),
            };
            Fault::new(Stage::File, format!("{}{why}", path.display()))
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

/// Says a mistake of serde's at its line and column first, and not again at its end.
fn located(e: &serde_json::Error) -> String {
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
