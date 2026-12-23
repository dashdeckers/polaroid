//! The files of a history: how they are laid out, and how they change whole or not at all.
//!
//! The directory `<pipeline file>.history` holds them. `history.zip` is an ordinary archive: `LIST`
//! is the `Store` as JSON, and `<number>.json` the pipeline of each checkpoint as Save writes it.
//! Beside it lie `.gitignore`, which keeps the directory out of a person's own git repository,
//! `lock`, which is empty and stays, and while one of the others is written `new`.

use std::error::Error;
use std::fs::{self, File};
use std::io::{BufReader, Cursor, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use polaroid_core::Document;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::store::{Checkpoint, Id, Store};

/// The archive of a history, read as a whole.
pub type Archive = ZipArchive<Cursor<Vec<u8>>>;

const ARCHIVE: &str = "history.zip";

/// The name of the list in the archive, whose number grows when the list is written in another way.
const LIST: &str = "history-1.json";

/// Makes one `change` of the history of `file`: on the disk when this returns, or not at all.
pub fn change<T>(
    file: &Path,
    make: impl FnOnce(&mut Store) -> Result<T, String>,
) -> Result<T, String> {
    let directory = file.with_added_extension("history");
    let failed = |why| {
        format!(
            "the history in `{}` cannot change: {why}",
            directory.display()
        )
    };
    let _lock = lock(file).map_err(failed)?;
    let mut store = read(file)?;
    let made = make(&mut store)?;
    bytes(store)
        .and_then(|bytes| put(file, ARCHIVE, &bytes))
        .map_err(failed)?;
    // the new names are on the disk once the directories are, where a system can flush one
    for directory in [
        &directory,
        &file.with_file_name("."),
    ] {
        let _ = File::open(directory).and_then(|directory| directory.sync_all());
    }
    Ok(made)
}

/// Locks the history of `file`, made where there is none, until what this returns is dropped.
fn lock(file: &Path) -> Result<File, Box<dyn Error>> {
    match fs::create_dir(file.with_added_extension("history")) {
        Err(e) if e.kind() != ErrorKind::AlreadyExists => return Err(e.into()),
        _ => {}
    }
    // a file of its own, as the archive is replaced, and the pipeline file by others
    let lock = File::options()
        // Windows locks no file that is open for appending alone
        .read(true)
        .append(true)
        .create(true)
        .open(inside(file, "lock")?)?;
    lock.lock()?;
    if !inside(file, ".gitignore")?.exists() {
        put(file, ".gitignore", b"*\n")?;
    }
    Ok(lock)
}

/// Writes `bytes` as the file `name` of the history of `file`, whole or not at all.
fn put(
    file: &Path,
    name: &str,
    bytes: &[u8],
) -> Result<(), Box<dyn Error>> {
    let new = inside(file, "new")?;
    // one that a killed program left
    fs::remove_file(&new).ok();
    let write = || -> Result<(), Box<dyn Error>> {
        let mut written = File::create_new(&new)?;
        // who may not read the pipeline file may not read its history, from the next change on
        #[cfg(unix)]
        if let Ok(pipeline) = fs::metadata(file) {
            written.set_permissions(pipeline.permissions())?;
        }
        written.write_all(bytes)?;
        match written.sync_all() {
            // ENOTSUP: a Mac cannot flush a file on some network shares
            Err(e) if cfg!(target_vendor = "apple") && e.raw_os_error() == Some(45) => {}
            flushed => flushed?,
        }
        Ok(fs::rename(&new, inside(file, name)?)?)
    };
    // on a full disk it would take the room that Save needs
    write().inspect_err(|_| drop(fs::remove_file(&new)))
}

/// Reads the history of the pipeline `file`, an empty one if it has none.
pub fn read(file: &Path) -> Result<Store, String> {
    let path = inside(file, ARCHIVE)?;
    let store = match fs::read(&path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Store::default()),
        Err(e) => Err(e.into()),
        Ok(bytes) => parse(bytes),
    };
    let path = path.display();
    store.map_err(|why| format!("cannot read `{path}`: {why}; move it away to begin a new history"))
}

/// Returns the bytes of the archive of `store`: its list, and the pipelines of it that read.
fn bytes(mut store: Store) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let packed = SimpleFileOptions::default();
    archive.start_file(LIST, packed)?;
    serde_json::to_writer(&mut archive, &store)?;
    for checkpoint in &store.list {
        let name = name(checkpoint.id);
        if let Some((added, text)) = &store.added
            && *added == checkpoint.id
        {
            archive.start_file(name, packed)?;
            archive.write_all(text)?;
        } else if let Some(before) = &mut store.before {
            let end = before.central_directory_start();
            // a wrong length would take what follows along, again with every change
            if let Some(at) = before.index_for_name(&name)
                && let Ok(pipeline) = before.by_index_raw(at)
                && pipeline
                    .header_start()
                    .saturating_add(pipeline.compressed_size())
                    <= end
            {
                archive.raw_copy_file(pipeline)?;
            } else if let Ok(text) = unpack(before, checkpoint) {
                archive.start_file(name, packed)?;
                archive.write_all(&text)?;
            }
        }
    }
    Ok(archive
        .finish()?
        .into_inner())
}

/// Returns the store in the `bytes` of an archive.
fn parse(bytes: Vec<u8>) -> Result<Store, Box<dyn Error>> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))?;
    let list = archive
        .by_name(LIST)
        .map_err(|e| format!("it has no `{LIST}` that this version of polaroid can read: {e}"))?;
    let mut store: Store = serde_json::from_reader(BufReader::new(list))?;
    store.place.here = store.nearest(store.place.here);
    store.before = Some(archive);
    Ok(store)
}

/// Returns the name in the archive of the pipeline of the checkpoint `id`.
fn name(Id(number): Id) -> String {
    format!("{number}.json")
}

/// Returns `document` as Save writes it.
pub fn text(document: &Document) -> Result<Vec<u8>, String> {
    let mut text = serde_json::to_vec_pretty(document).map_err(|e| e.to_string())?;
    text.push(b'\n');
    Ok(text)
}

/// Returns the pipeline of `checkpoint` in `archive`, and never that of another one.
pub fn document(
    archive: &mut Archive,
    checkpoint: &Checkpoint,
) -> Result<Document, String> {
    let text = unpack(archive, checkpoint)
        .map_err(|why| format!("the pipeline of this checkpoint cannot be read: {why}"))?;
    // it is as it was written, so what does not read is the pipeline of another polaroid
    serde_json::from_slice(&text)
        .map_err(|e| format!("another version of polaroid wrote this checkpoint: {e}"))
}

/// Returns the pipeline of `checkpoint` in `archive`, as Save wrote it.
fn unpack(
    archive: &mut Archive,
    checkpoint: &Checkpoint,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut packed = archive.by_name(&name(checkpoint.id))?;
    if packed.crc32() != checkpoint.crc32 {
        return Err("it is damaged, or not the one that was put there".into());
    }
    let mut text = Vec::new();
    packed.read_to_end(&mut text)?;
    Ok(text)
}

/// Returns the path of `name` in the directory of the history of `file`, unless a link lies there.
fn inside(
    file: &Path,
    name: &str,
) -> Result<PathBuf, String> {
    let directory = file.with_added_extension("history");
    if fs::symlink_metadata(&directory).is_ok_and(|found| !found.is_dir()) {
        return Err(format!(
            "`{}` is a link, or no directory",
            directory.display()
        ));
    }
    let path = directory.join(name);
    if fs::symlink_metadata(&path).is_ok_and(|found| !found.is_file()) {
        return Err(format!("`{}` is a link, or no file", path.display()));
    }
    Ok(path)
}
