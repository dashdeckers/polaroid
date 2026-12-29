//! What is told once at the foot of the window, and what it goes with.

/// What is told once at the foot of the window, the newest of each kind. All of it goes once the
/// file is changed or saved.
#[derive(Default)]
pub(super) struct Said {
    /// What became of a Run, until the next collect is asked.
    pub(super) run: Option<&'static str>,
    /// Why an edit was refused, until a field is left.
    pub(super) refused: Option<String>,
    /// Why something else could not be done.
    pub(super) failed: Option<String>,
}
