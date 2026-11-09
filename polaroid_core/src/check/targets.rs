//! Clashes of files: a node that reads a file another node writes, and two that write one file.

use std::collections::HashSet;
use std::path::Path;

use super::flat::{Flat, Found};
use super::path::{is_sink, overlap, parts};
use super::read::Typed;
use crate::fault::{Fault, Stage};

/// A file of a node: the node's place, the path as written, and the names it is compared by.
type File = (usize, String, Vec<String>);

/// Returns the clashes among the nodes `sound` so far and not skipped; each node shows its first.
pub(super) fn clashes(
    nodes: &[Flat],
    read: &[Typed],
    sound: &HashSet<usize>,
) -> Found {
    let mut sources: Vec<File> = Vec::new();
    let mut targets: Vec<File> = Vec::new();
    for (at, block) in read
        .iter()
        .enumerate()
        .filter(|(at, typed)| sound.contains(at) && !typed.skip)
        .filter_map(|(at, typed)| {
            Some((
                at,
                typed
                    .block
                    .as_ref()?,
            ))
        })
    {
        let file = |path: &Path, is_sink| {
            let names = parts(path, is_sink).ok()?;
            Some((
                at,
                path.display()
                    .to_string(),
                names,
            ))
        };
        sources.extend(
            block
                .reads()
                .iter()
                .filter_map(|source| file(source, false)),
        );
        targets.extend(
            block
                .target()
                .and_then(|(target, writes)| file(target, is_sink(writes))),
        );
    }
    first(nodes, &sources, &targets)
}

/// Returns the first clash of each node: a source and a target that overlap, then two targets.
fn first(
    nodes: &[Flat],
    read: &[File],
    written: &[File],
) -> Found {
    let id = |at: &usize| {
        nodes
            .get(*at)
            .map(|node| node.id.to_string())
            .unwrap_or_default()
    };
    let mut found = Found::new();
    let mut clash = |at: usize, why: String| {
        found
            .entry(at)
            .or_insert_with(|| Fault::new(Stage::Args, why));
    };
    for (writer, target, theirs) in written {
        for (reader, source, names) in read {
            if overlap(names, theirs) {
                let (writer_id, reader_id) = (id(writer), id(reader));
                clash(
                    *reader,
                    format!("reads `{source}`, which `{writer_id}` writes as `{target}`"),
                );
                clash(
                    *writer,
                    format!("its target `{target}` is read by `{reader_id}` as `{source}`"),
                );
            }
        }
    }
    for (at, target, names) in written {
        let other = written
            .iter()
            .find(|(other, _, theirs)| {
                other != at && (theirs.starts_with(names) || names.starts_with(theirs))
            });
        if let Some((other, theirs, _)) = other {
            clash(
                *at,
                format!(
                    "its target `{target}` and the target `{theirs}` of `{}` clash",
                    id(other)
                ),
            );
        }
    }
    found
}
