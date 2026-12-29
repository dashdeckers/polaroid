//! The worker: one question in, its answers out, on whatever thread or process runs it.

use std::path::PathBuf;

use polaroid_core::registry::Entry;
use polaroid_core::{Kernels, Registry};
use polaroid_session::Session;
use polaroid_trust::User;

use crate::answer::Answer;
use crate::ask::Ask;
use crate::collector::Collected;
use crate::known::Known;
use crate::reader::Reader;

/// A worker: the blocks and the plugins of the file opened, and the rows it collected.
pub struct Worker {
    pub(crate) blocks: Vec<Entry>,
    pub(crate) user: Result<User, String>,
    pub(crate) registry: Registry,
    pub(crate) kernels: Kernels,
    /// The file opened: a relative source starts beside it, and a Run takes its output directory.
    pub(crate) file: Option<PathBuf>,
    /// What was told of the file opened; none before the first.
    pub(crate) known: Option<Known>,
    pub(crate) session: Session,
    pub(crate) collected: Collected,
    pub(crate) reader: Reader,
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
            file: None,
            known: None,
            session: Session::default(),
            collected: Collected::default(),
            reader: Reader::default(),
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
            Ask::Open { file, allow } => self.open(file, &allow),
            Ask::Check {
                revision,
                document,
                shown,
            } => Answer::Checked(self.check(revision, &document, &shown)),
            Ask::Collect {
                revision,
                document,
                frames,
                facts,
                writers,
                is_handed_over,
            } => self.collect(revision, &document, &frames, facts, writers, is_handed_over),
            Ask::Rows { frame, from, len } => self
                .reader
                .rows(frame, from, len),
            Ask::Copy {
                frame,
                rows,
                columns,
            } => self
                .reader
                .copy(&frame, rows, &columns),
            Ask::Locate => self.located(),
            Ask::Picture {
                frame,
                column,
                row,
                view,
                size,
            } => self.picture(frame, &column, row, view, size),
        });
    }
}
