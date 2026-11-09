//! The names of a path as check compares them, why a target is refused, and when two overlap.

use std::path::Path;

use glob::Pattern;

/// The name of the output folder beside the pipeline file, which holds every target.
pub const OUTPUT_FOLDER: &str = "out";

/// Returns the names of a target, without case, or why it is refused.
pub(super) fn target(path: &Path) -> Result<Vec<String>, String> {
    let text = path.to_string_lossy();
    let names = names(&text);
    let wrong = if text.contains(':') {
        "has a `:`"
    } else if text.starts_with(['/', '\\']) {
        "is absolute"
    } else if names.contains(&"..".to_owned()) {
        "has a `..`"
    } else if names.is_empty() {
        "names nothing"
    } else {
        return Ok(names);
    };
    Err(format!(
        "the target `{text}` {wrong}, and must be a relative path in the output folder"
    ))
}

/// Returns the names of a source after the output folder, if it is a relative path into it.
pub(super) fn source(path: &Path) -> Option<Vec<String>> {
    let text = path.to_string_lossy();
    let names = names(&text);
    let (first, rest) = names.split_first()?;
    (first == OUTPUT_FOLDER && !text.starts_with(['/', '\\'])).then(|| rest.to_vec())
}

/// Checks whether a source and a target overlap: the names of one begin the other, as globs.
pub(super) fn overlap(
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

/// Returns the names of a path without case, leaving out empty names and `.`.
fn names(text: &str) -> Vec<String> {
    text.split(['/', '\\'])
        .filter(|name| !name.is_empty() && *name != ".")
        .map(str::to_lowercase)
        .collect()
}
