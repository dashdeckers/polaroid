//! Files read that the run writes, compared by their real paths before anything is created.

use std::ffi::OsStr;
use std::path::{self, Path, PathBuf};

use glob::Pattern;
use polaroid_core::{Fault, FrameId, NodeId, Pipeline, Stage, Writing, overlaps};

use crate::output::{Output, real};

/// Refuses the run if a node above `frames` or a writer reads a target of `writings` or inside one.
pub(crate) fn clashes(
    pipeline: &Pipeline,
    frames: &[FrameId],
    writings: &[Writing],
    output: &Output,
) -> Result<(), Fault> {
    let ids: Vec<NodeId> = frames
        .iter()
        .chain(
            writings
                .iter()
                .map(|writing| &writing.frame),
        )
        .map(|frame| frame.node.clone())
        .collect();
    let readers = pipeline.upstream(&ids);
    for id in pipeline
        .order()
        .iter()
        .filter(|id| readers.contains(*id))
    {
        let sources = pipeline
            .block(id)
            .map(|block| block.reads())
            .unwrap_or_default();
        for source in sources {
            let pattern = pattern(source);
            let written = writings
                .iter()
                .find(|writing| {
                    overlaps(
                        &pattern,
                        &output
                            .directory()
                            .join(writing.target),
                    )
                });
            if let Some(writing) = written {
                let why = format!(
                    "reads `{}`, which `{}` writes as `{}`",
                    source.display(),
                    writing.frame.node,
                    writing
                        .target
                        .display()
                );
                return Err(Fault {
                    node: Some(id.clone()),
                    ..Fault::new(Stage::Run, why)
                });
            }
        }
    }
    Ok(())
}

/// Returns `source` with its part before the first glob made real and escaped, and the rest as is.
fn pattern(source: &Path) -> PathBuf {
    let glob = |name: &OsStr| {
        name.to_string_lossy()
            .contains(['*', '?', '['])
    };
    let absolute = path::absolute(source).unwrap_or_else(|_| source.to_path_buf());
    let parts = absolute.components();
    let plain: PathBuf = parts
        .clone()
        .take_while(|part| !glob(part.as_os_str()))
        .collect();
    let rest: PathBuf = parts
        .skip_while(|part| !glob(part.as_os_str()))
        .collect();
    let plain = real(&plain).unwrap_or(plain);
    PathBuf::from(Pattern::escape(&plain.to_string_lossy())).join(rest)
}
