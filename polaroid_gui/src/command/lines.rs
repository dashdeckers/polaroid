//! The one table of the commands: for each its name, its shortcut and what Help says of it.

use super::Command;

impl Command {
    /// Returns its line of the table: its name, its shortcut or nothing, and what Help says.
    pub(super) fn line(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Command::New => (
                "New",
                "Ctrl+N",
                "Starts an empty pipeline in place of this one, in a file that its first Save \
                 names. Undo brings this one back.",
            ),
            Command::Reset => (
                "Reset",
                "",
                "Opens the pipeline again as its file on disk has it. Undo brings back what was \
                 not saved.",
            ),
            Command::Load => (
                "Load",
                "Ctrl+O",
                "Opens the pipeline of another file in place of this one. Undo brings this one \
                 back.",
            ),
            Command::Save => (
                "Save",
                "Ctrl+S",
                "Writes the pipeline to its file, if it was changed since.",
            ),
            Command::Undo => (
                "Undo",
                "Ctrl+Z",
                "Takes back the newest change of the pipeline.",
            ),
            Command::Redo => (
                "Redo",
                "Ctrl+Shift+Z or Ctrl+Y",
                "Makes again the change that Undo took back last.",
            ),
            Command::Run => (
                "Run",
                "Ctrl+Enter",
                "Manual: a Check follows a change, and no Run. This reads Check until the file \
                 is checked, and then Run, which computes the frames the file keeps and, while \
                 the file has no fault, writes its files.",
            ),
            Command::Stop => (
                "Stop",
                "Ctrl+.",
                "Stops the Run that is under way, and the mode is Manual then. All that the \
                 runner held goes with it; a Check that is out goes on.",
            ),
            Command::Clear => (
                "Clear",
                "",
                "Lets go of all that the runner holds, which takes this much memory. The mode is \
                 Manual then, so nothing is computed again until you ask.",
            ),
            Command::Fit => (
                "Fit",
                "Home",
                "Shows every card of the pipeline, wherever they lie.",
            ),
            Command::Names => (
                "Names",
                "Ctrl+B",
                "Shows or hides the sidebar on the left, which lists the expressions, functions, \
                 values and groups of the file. Drag its edge to resize it.",
            ),
            Command::Help => (
                "Help",
                "F1",
                "While Help is on, everything says what it is for when the cursor rests on it. \
                 Press Help again to turn that off.",
            ),
            Command::Scheme => (
                "Scheme",
                "",
                "Switches the editor between its light and its dark colours, for this session. \
                 The file is not changed.",
            ),
            Command::Delete => (
                "Delete",
                "Delete",
                "Removes the selected cards. A step of one input and one output hands on what \
                 it read. Selected chips are taken off the canvas.",
            ),
            Command::SelectAll => ("Select all", "Ctrl+A", "Selects every card and chip."),
            Command::Group => (
                "Group",
                "Ctrl+G",
                "Makes a group of the selected cards, and leaves one card of it in their place.",
            ),
            Command::Ungroup => (
                "Ungroup",
                "Ctrl+Shift+G",
                "Puts the nodes of the selected card's group in its place. The group stays in the \
                 file.",
            ),
            Command::OpenClose => (
                "Open or close",
                "Enter",
                "Lays the selected cards open, or closes them if the first of them is open.",
            ),
            Command::Keep => (
                "Keep",
                "K",
                "Keeps the frames the selected cards show, or lets them go if the first is kept.",
            ),
            Command::Leave => (
                "Leave",
                "Alt+ArrowUp",
                "Shows what the group shown is used on: the canvas a step out of it.",
            ),
            Command::Copy => (
                "Copy",
                "Ctrl+C",
                "Puts the selected cards on the clipboard, with the expressions, values and \
                 groups they name, and on the system's clipboard as the text of a file.",
            ),
            Command::Cut => (
                "Cut",
                "Ctrl+X",
                "Puts the selected cards on the clipboard, and removes them from the canvas.",
            ),
            Command::Paste => (
                "Paste",
                "Ctrl+V",
                "Adds the cards of the clipboard's entry that is lit in the sidebar, under ids \
                 that are free, and selects them. Pasted where they were copied, while that \
                 file stays open, they read what the originals read. In another file, a name \
                 they bring that the file has for something else comes in under a free name.",
            ),
            Command::StopHere => (
                "Stop here",
                "S",
                "Leaves the selected cards and all below them out of a Run, or takes the stop off \
                 again if the first has one.",
            ),
        }
    }
}
