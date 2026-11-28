//! The libraries a person allowed, kept in `allowed.json` in the user directory.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

/// The file of the libraries allowed, in the user directory.
const FILE: &str = "allowed.json";

/// The file a save writes first, and renames over `FILE` once it is whole.
const NEW: &str = "allowed.json.new";

/// The file locked by one `allow` or `forget` at a time, from its read to its save.
const LOCK: &str = "allowed.lock";

/// The libraries a person allowed: the hash of each one's bytes, by its real path.
#[derive(Debug)]
pub struct Allowed {
    libraries: BTreeMap<String, String>,
}

impl Allowed {
    /// Checks whether `library` is allowed and still has the bytes it had then.
    pub fn allows(
        &self,
        library: &Path,
    ) -> bool {
        let Ok(real) = real(library) else {
            return false;
        };
        self.libraries
            .get(&real)
            .is_some_and(|kept| hash(Path::new(&real)).is_ok_and(|hash| &hash == kept))
    }
}

/// Reads `allowed.json` in `directory`: none if it is missing, or why it does not read.
pub(crate) fn read(directory: &Path) -> Result<Allowed, String> {
    let file = directory.join(FILE);
    let libraries = match fs::symlink_metadata(&file) {
        Ok(found) if found.is_file() => fs::read(&file)
            .map_err(|e| e.to_string())
            .and_then(|text| serde_json::from_slice(&text).map_err(|e| e.to_string())),
        Ok(_) => Err("it is a link or a directory, where a file must be".to_string()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(e) => Err(e.to_string()),
    }
    .map_err(|why| format!("`{}` does not read: {why}", file.display()))?;
    Ok(Allowed { libraries })
}

/// Adds `library` to `allowed.json` in `directory` under its lock, and returns its real path.
pub(crate) fn allow(
    directory: &Path,
    library: &Path,
) -> Result<PathBuf, String> {
    fs::create_dir_all(directory).map_err(|e| failed(directory, e))?;
    let _lock = lock(directory)?;
    let mut libraries = read(directory)?.libraries;
    let refused = |why: String| format!("`{}` cannot be allowed: {why}", library.display());
    let real = real(library).map_err(refused)?;
    let hash = hash(Path::new(&real)).map_err(refused)?;
    libraries.insert(real.clone(), hash);
    save(directory, &libraries)?;
    Ok(PathBuf::from(real))
}

/// Takes `library` out of `allowed.json` in `directory` under its lock; its real path, if it was.
pub(crate) fn forget(
    directory: &Path,
    library: &Path,
) -> Result<Option<PathBuf>, String> {
    let refused = |why: String| format!("`{}` cannot be forgotten: {why}", library.display());
    let real = real(library).map_err(refused)?;
    if !read(directory)?
        .libraries
        .contains_key(&real)
    {
        return Ok(None);
    }
    let _lock = lock(directory)?;
    let mut libraries = read(directory)?.libraries;
    if libraries
        .remove(&real)
        .is_none()
    {
        return Ok(None);
    }
    save(directory, &libraries)?;
    Ok(Some(PathBuf::from(real)))
}

/// Opens or creates `allowed.lock` in `directory`, and locks it while no other program has it.
fn lock(directory: &Path) -> Result<File, String> {
    let path = directory.join(LOCK);
    let file = match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
    {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => File::open(&path),
        opened => opened,
    }
    .map_err(|e| failed(&path, e))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(format!(
            "another program is changing what is allowed in `{}`: try again when it is done",
            directory.display()
        )),
        Err(TryLockError::Error(e)) => Err(failed(&path, e)),
    }
}

/// Writes `libraries` into a new `allowed.json.new`, never through a link, and renames it over.
fn save(
    directory: &Path,
    libraries: &BTreeMap<String, String>,
) -> Result<(), String> {
    let (file, new) = (directory.join(FILE), directory.join(NEW));
    let text = serde_json::to_vec_pretty(libraries).map_err(|e| e.to_string())?;
    match fs::remove_file(&new) {
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(failed(&new, e)),
        _ => {}
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&new)
        .and_then(|mut written| written.write_all(&text))
        .map_err(|e| failed(&new, e))?;
    fs::rename(&new, &file).map_err(|e| failed(&file, e))
}

/// Returns the real path of `library` as text, with every link resolved.
fn real(library: &Path) -> Result<String, String> {
    library
        .canonicalize()
        .map_err(|e| e.to_string())?
        .into_os_string()
        .into_string()
        .map_err(|_| "its real path is not UTF-8".to_string())
}

/// Returns the BLAKE3 hash of the file at `path`, read in a stream, or why it has none.
fn hash(path: &Path) -> Result<String, String> {
    let text = |e: io::Error| e.to_string();
    if !fs::metadata(path)
        .map_err(text)?
        .is_file()
    {
        return Err("it is not a file".to_string());
    }
    let mut hasher = blake3::Hasher::new();
    hasher
        .update_reader(File::open(path).map_err(text)?)
        .map_err(text)?;
    Ok(hasher
        .finalize()
        .to_hex()
        .to_string())
}

/// Makes the text of an error of the file system at `path`.
fn failed(
    path: &Path,
    error: io::Error,
) -> String {
    format!("cannot write `{}`: {error}", path.display())
}
