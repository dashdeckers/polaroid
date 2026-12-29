//! The pipeline file on disk: where it is written, and what of it was last read or written.

use std::path::{Path, PathBuf, absolute};
use std::sync::Arc;

use indexmap::IndexMap;
use polaroid_core::{Document, Fault};
use polaroid_work::Ask;
use rfd::AsyncFileDialog;
use serde_json::Value;

/// The pipeline file on disk, as the window knows it.
pub struct File {
    /// Where it is written; none until a new file is first saved.
    path: Option<PathBuf>,
    /// The plugins allowed with it, which the workers are told as they open it.
    allow: Vec<String>,
    /// The document as last read or written, none for a file that was not there yet; the file is
    /// unsaved while the editor's is another.
    saved: Option<Arc<Document>>,
}

/// Asks the system's dialog for a pipeline file to load, or with `is_new` for where to save one.
pub async fn asked(is_new: bool) -> Option<PathBuf> {
    let dialog = AsyncFileDialog::new().add_filter("pipeline", &["json"]);
    let file = match is_new {
        true => {
            dialog
                .set_file_name("pipeline.json")
                .save_file()
                .await
        }
        false => {
            dialog
                .pick_file()
                .await
        }
    };
    file.map(|file| {
        file.path()
            .to_owned()
    })
}

impl File {
    /// Returns the file at `path`, read as `document` if it is there, with the plugins `allow`
    /// allowed.
    pub fn new(
        path: Option<PathBuf>,
        allow: Vec<String>,
        document: &Arc<Document>,
    ) -> File {
        // a path a person typed starts where the program does, and the title says the whole of it
        let path = path.map(|path| absolute(&path).unwrap_or(path));
        let is_there = path
            .as_deref()
            .is_some_and(Path::exists);
        File {
            path,
            allow,
            saved: is_there.then(|| Arc::clone(document)),
        }
    }

    /// Returns where it is written, or none for a new file that was never saved.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Returns a file that is on no disk yet: no nodes, for the Polars the editor is built with.
    pub fn empty() -> Document {
        Document {
            polars: polars::VERSION.to_owned(),
            directory: PathBuf::from("out"),
            nodes: Vec::new(),
            keep: Vec::new(),
            expressions: IndexMap::new(),
            values: IndexMap::new(),
            groups: IndexMap::new(),
            ui: Value::Null,
        }
    }

    /// Returns what a worker is asked first: to open this file with its plugins.
    pub fn open(&self) -> Ask {
        Ask::Open {
            file: self.path.clone(),
            allow: self.allow.clone(),
        }
    }

    /// Returns the plugins allowed with it, which the next file is opened with too.
    pub fn allow(&self) -> Vec<String> {
        self.allow.clone()
    }

    /// Takes `plugin` off those allowed with it.
    pub fn disallow(
        &mut self,
        plugin: &str,
    ) {
        self.allow
            .retain(|allowed| allowed != plugin);
    }

    /// Checks whether `document` is not what the disk holds: one changed since, or never written.
    pub fn is_unsaved(
        &self,
        document: &Arc<Document>,
    ) -> bool {
        self.saved
            .as_ref()
            .is_none_or(|saved| !Arc::ptr_eq(document, saved))
    }

    /// Returns what the file is called where its nodes are told from a group's: its name
    /// without its ending.
    pub fn stem(&self) -> String {
        self.path
            .as_ref()
            .and_then(|path| path.file_stem())
            .map_or("untitled".into(), |stem| stem.to_string_lossy())
            .into_owned()
    }

    /// Returns the title of its window: the name of the file, a mark while it is unsaved, and its
    /// folder.
    pub fn title(
        &self,
        document: &Arc<Document>,
    ) -> String {
        let mark = match self.is_unsaved(document) {
            true => "*",
            false => "",
        };
        let place = self
            .path()
            .and_then(|path| {
                path.file_name()
                    .zip(path.parent())
            });
        match place {
            Some((name, folder)) => format!("{}{mark} — {}", name.display(), folder.display()),
            None => format!("untitled{mark}"),
        }
    }

    /// Writes `document` at `path`, which is its place once that is done, or returns why it could
    /// not be written there.
    pub fn save(
        &mut self,
        path: PathBuf,
        document: &Arc<Document>,
    ) -> Result<(), Fault> {
        document.save(&path)?;
        self.path = Some(path);
        self.saved = Some(Arc::clone(document));
        Ok(())
    }
}
