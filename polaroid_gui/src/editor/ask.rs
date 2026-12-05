//! What the editor asks its workers: a check of the newest file, a whole Run, the rows of a frame.

use std::collections::HashSet;
use std::sync::Arc;

use polaroid_core::{Document, NodeId};
use polaroid_work::{Ask, Want};

use super::Editor;
use crate::told::PAGE;
use crate::toolbar::Stage;

impl Editor {
    /// Checks whether the newest check held is of the file as it stands.
    fn is_checked(&self) -> bool {
        self.told
            .check
            .as_ref()
            .is_some_and(|check| check.revision == self.revision)
    }

    /// Returns what the button of the bar reads now.
    pub(super) fn stage(&self) -> Stage {
        match (self.is_collecting, self.is_checked()) {
            (true, _) => Stage::Stop,
            (false, true) => Stage::Run,
            (false, false) => Stage::Check,
        }
    }

    /// Returns a check of the file as it stands, unless one is out or the newest held is of it.
    pub(super) fn ask(&mut self) -> Option<Ask> {
        if self.is_checked() || self.is_checking {
            return None;
        }
        self.is_checking = true;
        Some(Ask::Check {
            revision: self.revision,
            document: Arc::clone(&self.document),
            // an open card shows what its node reads and gives, and any card may be laid open
            shown: self
                .document
                .nodes
                .iter()
                .map(|node| node.id.clone())
                .collect(),
        })
    }

    /// Returns a whole Run of the file, once it is checked and while none is out: every kept
    /// frame and every writer, but those of a node that is stopped or reads one that is.
    pub(super) fn run(&mut self) -> Option<Ask> {
        let check = self
            .told
            .check
            .as_ref()
            .filter(|_| self.stage() == Stage::Run)?;
        let document = &self.document;
        let stopped = stopped(document);
        let frames = document
            .keep
            .iter()
            .filter(|frame| !stopped.contains(&frame.node))
            .map(|frame| Want {
                frame: frame.clone(),
                without: Vec::new(),
            });
        let writers = check
            .writers
            .iter()
            .filter(|writer| !stopped.contains(writer));
        let collect = Ask::Collect {
            revision: self.revision,
            document: Arc::clone(document),
            frames: frames.collect(),
            facts: Vec::new(),
            writers: writers
                .cloned()
                .collect(),
            is_handed_over: false,
        };
        self.is_collecting = true;
        Some(collect)
    }

    /// Returns the first rows of each frame that the newest collect gave.
    pub(super) fn pages(&self) -> Vec<Ask> {
        let frames = self
            .told
            .collected
            .iter()
            .flat_map(|collected| &collected.frames);
        frames
            .filter(|(_, gave)| gave.is_ok())
            .map(|(frame, _)| Ask::Rows {
                frame: frame.clone(),
                from: 0,
                len: PAGE,
            })
            .collect()
    }
}

/// Returns the nodes of `document` that a Run leaves out: those stopped, and all that read them.
fn stopped(document: &Document) -> HashSet<NodeId> {
    let is_stopped = |node: &&polaroid_core::Node| node.ui["stopped"] == true;
    let mut stopped: HashSet<NodeId> = document
        .nodes
        .iter()
        .filter(is_stopped)
        .map(|node| node.id.clone())
        .collect();
    // the nodes of a file stand in any order, so this is done until no more is found
    loop {
        let below: Vec<NodeId> = document
            .nodes
            .iter()
            .filter(|node| !stopped.contains(&node.id))
            .filter(|node| {
                node.inputs
                    .iter()
                    .flatten()
                    .any(|frame| stopped.contains(&frame.node))
            })
            .map(|node| node.id.clone())
            .collect();
        if below.is_empty() {
            return stopped;
        }
        stopped.extend(below);
    }
}
