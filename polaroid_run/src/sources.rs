//! Files read that the run writes, compared by their real paths before anything is created.

use std::path::{Path, PathBuf};

use glob::Pattern;
use polaroid_core::{
    Fault,
    FrameId,
    NodeId,
    Pipeline,
    Stage,
    Writing,
    globbed,
    overlaps,
    read_from,
};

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
            let pattern = pattern(pipeline.pipeline_directory(), source);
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

/// Returns `source` read from `directory`, its part before the first glob made real and escaped.
fn pattern(
    directory: &Path,
    source: &Path,
) -> PathBuf {
    let parts = source.components();
    let plain: PathBuf = parts
        .clone()
        .take_while(|part| !globbed(part.as_ref()))
        .collect();
    let rest: PathBuf = parts
        .skip_while(|part| !globbed(part.as_ref()))
        .collect();
    let plain = read_from(directory, &plain);
    let plain = real(&plain).unwrap_or(plain);
    PathBuf::from(Pattern::escape(&plain.to_string_lossy())).join(rest)
}
