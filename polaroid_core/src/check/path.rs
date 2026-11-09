//! Paths as check compares them: why a target or an output folder is refused, and when two overlap.

use std::path::Path;

use glob::Pattern;

/// The name of polaroid's own folder, which no target or output folder may begin with.
pub const POLAROID_FOLDER: &str = ".polaroid";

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
    inside(path, "the target", "the output folder")
}

/// Returns the names of the output folder, without case, or why it is refused.
pub(super) fn output(path: &Path) -> Result<Vec<String>, String> {
    inside(path, "the output folder", "the pipeline's folder")
}

/// Returns the names of `path` without case, or why it is not a relative path in `folder`.
fn inside(
    path: &Path,
    what: &str,
    folder: &str,
) -> Result<Vec<String>, String> {
    let text = path.to_string_lossy();
    let names = relative(path).map_err(|wrong| {
        format!("{what} `{text}` {wrong}, and must be a relative path in {folder}")
    })?;
    let names = lowercase(names);
    match names.first() {
        Some(first) if first == POLAROID_FOLDER => Err(format!(
            "{what} `{text}` is inside `{POLAROID_FOLDER}`, polaroid's own folder"
        )),
        _ => Ok(names),
    }
}

/// Returns the names of a relative source after the names of `output`, if it begins with them.
pub(super) fn source(
    path: &Path,
    output: &[String],
) -> Option<Vec<String>> {
    let text = path.to_string_lossy();
    let names = lowercase(split(&text));
    let rest = names.strip_prefix(output)?;
    (!text.starts_with(['/', '\\'])).then(|| rest.to_vec())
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
