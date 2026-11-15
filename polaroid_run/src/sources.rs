//! Files read that the run writes, compared by their real paths before anything is created.

use std::path::{Component, Path, PathBuf};

use glob::Pattern;
use polaroid_core::{Fault, FrameId, NodeId, Pipeline, Stage, Writing, globbed, overlaps};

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
        for (source, glob) in sources {
            let pattern = pattern(pipeline.pipeline_directory(), source, *glob);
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

/// Returns `source` read from `directory`, its part before any glob made real, and escaped.
fn pattern(
    directory: &Path,
    source: &Path,
    glob: bool,
) -> PathBuf {
    let parts = source.components();
    let plain = |part: &Component| !glob || !globbed(part.as_ref());
    let rest: PathBuf = parts
        .clone()
        .skip_while(plain)
        .collect();
    let plain: PathBuf = parts
        .take_while(plain)
        .collect();
    let plain = directory.join(plain);
    let plain = real(&plain).unwrap_or(plain);
    PathBuf::from(Pattern::escape(&plain.to_string_lossy())).join(rest)
}
