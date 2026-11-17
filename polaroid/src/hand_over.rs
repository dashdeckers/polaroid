//! `hand-over`: the output directory of a file handed over to polaroid, whatever it has in it.

use std::path::Path;

use polaroid_core::{Document, Kernels, Registry};
use polaroid_run::Output;

use crate::opened::opened;
use crate::print::{self, Status};

/// Hands the output directory of `file` over to polaroid, whatever it has in it.
pub fn hand_over(
    file: &Path,
    registry: &Registry,
) -> Status {
    let directory = match Document::load(file)
        .and_then(|document| Output::named(&opened(&document, file, registry, &Kernels::default())))
    {
        Ok(directory) => directory,
        Err(fault) => {
            print::err(&fault.to_string());
            return Status::Faults;
        }
    };
    match Output::hand_over(&directory, file) {
        Ok(output) => {
            print::err(&format!(
                "`{}` is polaroid's now: a run replaces its own targets there and touches nothing \
                 else",
                output
                    .directory()
                    .display()
            ));
            Status::Done
        }
        Err(fault) => {
            print::err(&fault.to_string());
            Status::Failed
        }
    }
}
