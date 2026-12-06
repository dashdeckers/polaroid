//! What happens to the editor.

use std::path::PathBuf;
use std::time::Duration;

use polaroid_edit::Edit;
use polaroid_work::Answer;

use super::Mode;
use crate::{Key, card};

/// What happens to the editor: an answer, an edit, or a press on the bar.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// A worker answered, or is lost and why: it could not be started, or its answers ended.
    Told(Result<Answer, String>),
    /// A person changed the file.
    Edit(Edit),
    /// Something happened on the card of this key.
    Card(Key, card::Message),
    /// This mode was chosen on the switch of the bar.
    Mode(Mode),
    /// New was pressed: an empty file with no place on disk is opened in place of this one.
    New,
    /// Load was pressed, which the program asks the system's dialog for a file for.
    Load,
    /// The file picked to load, or none: it is opened in place of this one.
    Loaded(Option<PathBuf>),
    /// Save was pressed: the file is written, or the program asks where to if it has no place.
    Save,
    /// Where a file with no place is to be written, or nowhere.
    Named(Option<PathBuf>),
    /// The newest edit is taken back: the file is as it was before it.
    Undo,
    /// The edit taken back last is made again.
    Redo,
    /// The sun or the moon was pressed: the window is light where it was dark, or dark.
    Scheme,
    /// Help was pressed: everything says what it is for from now on, or no longer.
    Help,
    /// The end of the switch was pressed while it read Check: the check is asked again.
    Check,
    /// The end of the switch was pressed while it read Run.
    Run,
    /// Delay's wait was dragged this many steps longer, or shorter where they are under none.
    Wait(i32),
    /// Delay waited for the file of this revision.
    Waited(u64),
    /// Stop was pressed: the runner is ended with its collect.
    Stop,
    /// Clear was pressed: the runner is ended with all it holds.
    Clear,
    /// Reload was pressed: the runner is ended, and the next one runs the file whole.
    Reload,
}

/// The wait of Delay at every start, the least it is dragged to, and a step of the drag.
pub(super) const DELAY: Duration = Duration::from_secs(3);
pub(super) const LEAST: Duration = Duration::from_millis(500);
pub(super) const STEP: Duration = Duration::from_millis(100);

/// What is said at the foot once a Run was stopped.
pub(super) const STOPPED: &str = "The Run was stopped, and what the runner held is gone.";
