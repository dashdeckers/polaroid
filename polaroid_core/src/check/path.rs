//! Paths as check sees them: why a target, a source or an output directory is refused; overlaps.

use std::path::Path;

use glob::Pattern;

/// The name of polaroid's own directory, which no target or output directory may begin with.
pub const POLAROID_DIRECTORY: &str = ".polaroid_run";

/// Returns the names of a path as written, or why it is absolute, has a `..` or `:`, or is empty.
pub fn relative(path: &Path) -> Result<Vec<String>, &'static str> {
    let text = path.to_string_lossy();
    let names = split(&text);
    if text.contains(':') {
        Err("has a `:`")
    } else if text.starts_with(['/', '\\']) {
        Err("is absolute")
    } else if names
        .iter()
        .any(|name| name == "..")
    {
        Err("has a `..`")
    } else if names.is_empty() {
        Err("names nothing")
    } else {
        Ok(names)
    }
}

/// Returns the names of a target, without case, or why it is refused.
pub(super) fn target(path: &Path) -> Result<Vec<String>, String> {
    inside(path, "the target", "the output directory")
}

/// Returns the names of the output directory, without case, or why it is refused.
pub(super) fn directory(path: &Path) -> Result<Vec<String>, String> {
    inside(path, "`directory`:", "the pipeline's directory")
}

/// Returns the names of `path` without case, or why it is not a relative path in `directory`.
fn inside(
    path: &Path,
    what: &str,
    directory: &str,
) -> Result<Vec<String>, String> {
    let text = path.to_string_lossy();
    let names = relative(path).map_err(|wrong| {
        format!("{what} `{text}` {wrong}, and must be a relative path in {directory}")
    })?;
    let names = lowercase(names);
    match names.first() {
        Some(first) if first == POLAROID_DIRECTORY => Err(format!(
            "{what} `{text}` is inside `{POLAROID_DIRECTORY}`, polaroid's own directory"
        )),
        _ => Ok(names),
    }
}

/// Returns why a source is refused: an empty `path`, one that Polars reads as a URL, or a relative
/// one where the file has no `directory`.
pub(super) fn local(
    path: &Path,
    directory: Option<&Path>,
) -> Option<String> {
    let text = path.to_string_lossy();
    if text.is_empty() {
        Some("the source is empty, and must name a file, a directory or a glob".into())
    } else if text.contains("://") || text.starts_with("file:") {
        Some(format!(
            "the source `{text}` names a scheme, and a block reads files on this machine only"
        ))
    } else if directory.is_none() && path.is_relative() {
        Some(format!(
            "the file is not saved yet, so the source `{text}` has no directory to start from: save \
             the file, or give the whole path"
        ))
    } else {
        None
    }
}

/// Returns the names of a relative source after those of `directory`, as globs, if it begins so.
pub(super) fn source(
    path: &Path,
    glob: bool,
    directory: &[String],
) -> Option<Vec<String>> {
    let text = path.to_string_lossy();
    let names = lowercase(split(&text));
    let rest = names.strip_prefix(directory)?;
    let rest = rest
        .iter()
        .map(|name| {
            if glob {
                name.clone()
            } else {
                Pattern::escape(name)
            }
        });
    (!text.starts_with(['/', '\\'])).then(|| rest.collect())
}

/// Checks whether two paths overlap as `check` compares them, with the names of `source` as globs.
pub fn overlaps(
    source: &Path,
    target: &Path,
) -> bool {
    let names = |path: &Path| lowercase(split(&path.to_string_lossy()));
    begins(&names(source), &names(target))
}

/// Checks whether one list of names begins the other, with the names of `source` as globs.
pub(super) fn begins(
    source: &[String],
    target: &[String],
) -> bool {
    for (read, written) in source
        .iter()
        .zip(target)
    {
        if read == "**" {
            return true;
        }
        let matches =
            Pattern::new(read).map_or(read == written, |pattern| pattern.matches(written));
        if !matches {
            return false;
        }
    }
    true
}

/// Returns the names of a path as written, split at `/` and `\`, leaving out empty names and `.`.
fn split(text: &str) -> Vec<String> {
    text.split(['/', '\\'])
        .filter(|name| !name.is_empty() && *name != ".")
        .map(str::to_owned)
        .collect()
}

/// Returns `names` without case.
fn lowercase(names: Vec<String>) -> Vec<String> {
    names
        .iter()
        .map(|name| name.to_lowercase())
        .collect()
}
