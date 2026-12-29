//! What the editor asks its workers of itself: a check of the newest file, the rows of a frame.

use std::sync::Arc;

use polaroid_work::Ask;

use super::Editor;
use crate::paths;
use crate::told::PAGE;
use crate::toolbar::Stage;

impl Editor {
    /// Checks whether the newest check held is of the file as it stands.
    pub(super) fn is_checked(&self) -> bool {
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

    /// Returns a check of the file as it stands, unless it is the one asked last. One that is out
    /// of another file is ended by it, also where a step back brought a file whose check is held.
    pub(super) fn ask(&mut self) -> Option<Ask> {
        let is_asked = match self.checking {
            Some(asked) => asked == self.revision,
            // a check that is held with none asked was handed in, and none is out
            None => self.is_checked(),
        };
        if is_asked {
            return None;
        }
        self.checking = Some(self.revision);
        Some(Ask::Check {
            revision: self.revision,
            document: Arc::clone(&self.document),
            // any card, in a group card too, may be opened to show what its node reads and gives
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
