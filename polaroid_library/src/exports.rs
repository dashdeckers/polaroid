//! A library's export table, read from its file without running any of its code.

use std::collections::BTreeSet;
use std::fs::File;
use std::path::Path;

use object::read::ReadCache;
use object::{BinaryFormat, Object};

/// The start of every symbol Polars looks up in a library.
pub(crate) const PREFIX: &str = "_polars_plugin_";

/// The symbols every kernel library exports, each with what a library that lacks it is.
const REQUIRED: [(&str, &str); 4] = [
    ("get_version", "is not a Polars plugin"),
    ("get_last_error_message", "is not a Polars plugin"),
    ("describe", "does not describe itself"),
    ("field_describe", "does not describe itself"),
];

/// Returns the symbols of the library at `path` without `PREFIX`, or why it is no kernel library.
pub(crate) fn exports(path: &Path) -> Result<BTreeSet<String>, String> {
    let file = path
        .file_name()
        .unwrap_or_default()
        .display();
    let opened = File::open(path).map_err(|error| format!("`{file}` cannot be read: {error}"))?;
    let cache = ReadCache::new(opened);
    let library = object::File::parse(&cache)
        .map_err(|error| format!("`{file}` is not a library: {error}"))?;
    let exported = library
        .exports()
        .map_err(|error| format!("`{file}` has no export table that reads: {error}"))?;
    let names = exported
        .iter()
        .filter_map(|export| {
            let name = std::str::from_utf8(unmangled(export.name(), library.format())).ok()?;
            name.strip_prefix(PREFIX)
                .map(String::from)
        })
        .collect::<BTreeSet<_>>();
    match REQUIRED
        .iter()
        .find(|(symbol, _)| !names.contains(*symbol))
    {
        Some((symbol, what)) => Err(format!(
            "`{file}` {what}: it does not export `{PREFIX}{symbol}`"
        )),
        None => Ok(names),
    }
}

/// Returns a symbol's name as C spells it; Mach-O puts a `_` before each.
fn unmangled(
    name: &[u8],
    format: BinaryFormat,
) -> &[u8] {
    match format {
        BinaryFormat::MachO => name
            .strip_prefix(b"_")
            .unwrap_or(name),
        _ => name,
    }
}
