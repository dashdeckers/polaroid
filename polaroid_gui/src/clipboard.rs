//! The clipboard of a person: what was copied, the newest first, kept in a file of their own.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use polaroid_core::Document;
use polaroid_edit::Fragment;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// The file of the clipboard in the user directory.
pub const FILE: &str = "clipboard.json";

/// How many entries the clipboard holds: the newest ones.
pub const LIMIT: usize = 50;

/// What was copied at one time: the nodes and the names they need, as the file writes them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// When it was copied, as the system's clock read then.
    pub time: String,
    #[serde(flatten)]
    pub fragment: Fragment,
}

/// What was copied, the newest first, and which of it Paste adds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clipboard {
    pub entries: Vec<Entry>,
    pub chosen: usize,
}

/// What happens to the clipboard.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// Its file was read as the window opened, and held these.
    Read(Vec<Entry>),
    /// The selected cards are copied while the clock reads this, and removed where true: a cut.
    Copy(String, bool),
    /// This entry was pressed, for Paste to add it from now.
    Choose(usize),
    /// The cross of this entry was pressed.
    Remove(usize),
    /// Its file could not be read or written, and this is why.
    Unkept(String),
}

impl Clipboard {
    /// Takes in what happened to it, but a copy and a fault, which are the editor's to take in.
    pub fn update(
        &mut self,
        message: Message,
    ) {
        match message {
            Message::Read(mut entries) => {
                entries.truncate(LIMIT);
                *self = Clipboard { entries, chosen: 0 };
            }
            Message::Choose(nth) => self.chosen = nth,
            Message::Remove(nth) if nth < self.entries.len() => {
                self.entries
                    .remove(nth);
                // the chosen entry stays the chosen one, and where it went, the one after it is
                let last = self
                    .entries
                    .len()
                    .saturating_sub(1);
                self.chosen = (self.chosen - usize::from(nth < self.chosen)).min(last);
            }
            Message::Remove(_) | Message::Copy(..) | Message::Unkept(_) => {}
        }
    }

    /// Adds `entry` as the newest, which is the chosen one after every copy, in place of one that
    /// is written the same; the oldest goes where that makes more than it holds.
    pub fn add(
        &mut self,
        entry: Entry,
    ) {
        let written = json!(entry.fragment);
        self.entries
            .retain(|kept| json!(kept.fragment) != written);
        self.entries
            .insert(0, entry);
        self.entries
            .truncate(LIMIT);
        self.chosen = 0;
    }

    /// Returns the entry that Paste adds.
    pub fn chosen(&self) -> Option<&Entry> {
        self.entries
            .get(self.chosen)
    }

    /// Returns what was copied last as the text of a file like `document`, for other programs.
    pub fn text(
        &self,
        document: &Document,
    ) -> Option<String> {
        let file = self
            .entries
            .first()?
            .fragment
            .file(document);
        serde_json::to_string_pretty(&file).ok()
    }

    /// Reads the entries of the clipboard in `directory`: none if nothing was copied yet.
    pub fn read(directory: &Path) -> Result<Vec<Entry>, String> {
        let file = directory.join(FILE);
        match fs::read(&file) {
            Ok(text) => serde_json::from_slice(&text).map_err(|e| e.to_string()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(e.to_string()),
        }
        .map_err(|why| format!("`{}` does not read: {why}", file.display()))
    }

    /// Writes its entries to the file of the clipboard in `directory`, which is made if missing.
    pub fn write(
        &self,
        directory: &Path,
    ) -> Result<(), String> {
        let file = directory.join(FILE);
        serde_json::to_vec_pretty(&self.entries)
            .map_err(|e| e.to_string())
            .and_then(|text| {
                fs::create_dir_all(directory)
                    .and_then(|()| fs::write(&file, text))
                    .map_err(|e| e.to_string())
            })
            .map_err(|why| format!("`{}` cannot be written: {why}", file.display()))
    }
}
