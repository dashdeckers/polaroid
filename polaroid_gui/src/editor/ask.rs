//! What the editor asks its workers of itself: a check of the newest file, the rows of a frame.

use std::sync::Arc;

use polaroid_work::Ask;

use super::Editor;
use crate::paths;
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
            // an open card shows what its node reads and gives, and any card may be laid open,
            // inside a group card too
            shown: paths(
                &self.document,
                self.told
                    .known
                    .as_ref(),
            ),
        })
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
