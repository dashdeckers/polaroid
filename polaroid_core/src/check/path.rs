//! The names of a path as check compares them, why a target is refused, and when two overlap.

use std::path::Path;

use glob::Pattern;

use crate::registry::Writes;

/// Returns the names of a path, without case, or why it is refused as a target.
pub(super) fn parts(
    path: &Path,
    is_sink: bool,
) -> Result<Vec<String>, String> {
    let text = path.to_string_lossy();
    let is_scheme = |scheme: &str| {
        scheme.len() > 1
            && scheme.starts_with(|first: char| first.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
    };
    if is_sink
        && text
            .split_once("://")
            .is_some_and(|(scheme, _)| is_scheme(scheme))
    {
        return Err(format!("the target `{text}` is no path on this machine"));
    }
    let mut parts: Vec<String> = Vec::new();
    for name in text
        .split(['/', '\\'])
        .filter(|name| !name.is_empty() && *name != ".")
    {
        if name == ".."
            && parts
                .iter()
                .any(|part| part != "..")
        {
            return Err(format!(
                "the target `{text}` steps out with `..` after a name"
            ));
        }
        parts.push(name.to_lowercase());
    }
    Ok(parts)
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

/// Checks whether a block writes through a sink, whose file Polars opens.
pub(super) fn is_sink(writes: &Writes) -> bool {
    matches!(writes, Writes::Sink(_))
}
