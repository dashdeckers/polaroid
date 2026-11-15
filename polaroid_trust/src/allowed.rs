//! The libraries a person allowed, kept in `allowed.json` in the user directory.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

/// The file of the libraries allowed, in the user directory.
const FILE: &str = "allowed.json";

/// The file a save writes first, and renames over `FILE` once it is whole.
const NEW: &str = "allowed.json.new";

/// A library's size in bytes, and its modification time in nanoseconds since 1970.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stamp {
    size: u64,
    modified: u64,
}

/// The libraries a person allowed, each by its real path with its size and time then.
#[derive(Clone, Debug)]
pub struct Allowed {
    directory: PathBuf,
    libraries: BTreeMap<String, Stamp>,
}

impl Allowed {
    /// Reads `allowed.json` in `directory`: none if it is missing, or why it does not read.
    pub(crate) fn read(directory: &Path) -> Result<Allowed, String> {
        let file = directory.join(FILE);
        let libraries = match fs::read(&file) {
            Ok(text) => serde_json::from_slice(&text).map_err(|e| e.to_string()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(BTreeMap::new()),
            Err(e) => Err(e.to_string()),
        }
        .map_err(|why| format!("`{}` does not read: {why}", file.display()))?;
        Ok(Allowed {
            directory: directory.to_path_buf(),
            libraries,
        })
    }

    /// Checks whether `library` is allowed and still has the size and time it had then.
    pub fn allows(
        &self,
        library: &Path,
    ) -> bool {
        stamped(library).is_ok_and(|(real, stamp)| {
            self.libraries
                .get(&real)
                == Some(&stamp)
        })
    }

    /// Remembers `library` by its real path with its size and time now, or says why it cannot.
    pub fn allow(
        &mut self,
        library: &Path,
    ) -> Result<(), String> {
        let (real, stamp) = stamped(library)
            .map_err(|why| format!("`{}` cannot be allowed: {why}", library.display()))?;
        self.libraries
            .insert(real, stamp);
        Ok(())
    }

    /// Writes the libraries into `allowed.json.new`, and renames it over `allowed.json`.
    pub fn save(&self) -> Result<(), String> {
        let (file, new) = (
            self.directory
                .join(FILE),
            self.directory
                .join(NEW),
        );
        fs::create_dir_all(&self.directory)
            .and_then(|()| serde_json::to_vec_pretty(&self.libraries).map_err(io::Error::other))
            .and_then(|text| fs::write(&new, text))
            .and_then(|()| fs::rename(&new, &file))
            .map_err(|e| format!("cannot save `{}`: {e}", file.display()))
    }
}

/// Returns the real path of the file `library` and its stamp, or why it has none.
fn stamped(library: &Path) -> Result<(String, Stamp), String> {
    let real = library
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let found = fs::metadata(&real).map_err(|e| e.to_string())?;
    if !found.is_file() {
        return Err("it is not a file".to_string());
    }
    let since = found
        .modified()
        .map_err(|e| e.to_string())?
        .duration_since(UNIX_EPOCH);
    let modified = since
        .ok()
        .and_then(|since| u64::try_from(since.as_nanos()).ok())
        .ok_or("its modification time is not between 1970 and 2554")?;
    let real = real
        .into_os_string()
        .into_string()
        .map_err(|_| "its real path is not UTF-8")?;
    let size = found.len();
    Ok((real, Stamp { size, modified }))
}
