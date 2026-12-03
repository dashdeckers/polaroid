//! The worker: one question in, its answers out, on whatever thread or process runs it.

use std::path::PathBuf;

use polaroid_core::registry::Entry;
use polaroid_core::{Kernels, Registry};
use polaroid_trust::User;

use crate::answer::Answer;
use crate::ask::Ask;

/// A worker: the blocks and the plugins of the file opened, and where its sources start.
pub struct Worker {
    pub(crate) blocks: Vec<Entry>,
    pub(crate) user: Result<User, String>,
    pub(crate) registry: Registry,
    pub(crate) kernels: Kernels,
    /// The directory a relative source starts at: that of the file opened.
    pub(crate) directory: PathBuf,
}

impl Worker {
    /// Makes a worker over the program's blocks and the user's directories, with no file opened.
    pub fn new(
        blocks: Vec<Entry>,
        user: Result<User, String>,
    ) -> Worker {
        Worker {
            registry: Registry::new(blocks.clone()),
            kernels: Kernels::default(),
            directory: PathBuf::new(),
            blocks,
            user,
        }
    }

    /// Answers one question; `tell` is called once for each answer it has.
    pub fn answer(
        &mut self,
        ask: Ask,
        tell: &mut dyn FnMut(Answer),
    ) {
        tell(match ask {
            Ask::Open { file, allow } => self.open(file.as_deref(), &allow),
            Ask::Check {
                revision,
                document,
                shown,
            } => Answer::Checked(self.check(revision, &document, &shown)),
            Ask::Try { ticket, document } => Answer::Tried {
                ticket,
                faults: self
                    .pipeline(&document)
                    .faults()
                    .cloned()
                    .collect(),
            },
            _ => Answer::Refused("this worker collects nothing yet".to_owned()),
        });
    }
}
