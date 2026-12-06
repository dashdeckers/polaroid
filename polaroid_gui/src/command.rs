//! The commands: what a person tells the editor to do, each with its shortcut and its help.

use iced::keyboard::{Key, Modifiers};

/// What a person tells the editor to do: each is one line of the one table, in `line`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    New,
    Load,
    Save,
    Undo,
    Redo,
    /// Manual's button, whatever it reads: Check until the file is checked, and Run then.
    Run,
    Stop,
    Clear,
    Reload,
    /// Every card is brought into view.
    Fit,
    Help,
    /// The window is light where it was dark, or dark.
    Scheme,
}

impl Command {
    /// Every command, in the order Help lists the shortcuts.
    pub const ALL: [Command; 12] = [
        Command::New,
        Command::Load,
        Command::Save,
        Command::Undo,
        Command::Redo,
        Command::Run,
        Command::Stop,
        Command::Clear,
        Command::Reload,
        Command::Fit,
        Command::Help,
        Command::Scheme,
    ];

    /// Returns its line of the table: its name, its shortcut or nothing, and what Help says.
    fn line(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Command::New => (
                "New",
                "Ctrl+N",
                "Starts an empty pipeline in place of this one, in a file that its first Save \
                 names. Changes that are not saved are lost.",
            ),
            Command::Load => (
                "Load",
                "Ctrl+O",
                "Opens the pipeline of another file in place of this one. Changes that are not \
                 saved are lost.",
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
                "Ctrl+Shift+Z",
                "Makes again the change that Undo took back last.",
            ),
            Command::Run => (
                "Run",
                "Ctrl+Enter",
                "Manual: a Check follows a change, and no Run. While this reads Check, it asks \
                 for the Check again; once the file is checked it reads Run, which computes the \
                 frames the file keeps and writes its files.",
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
                "Lets go of all that the runner holds, which takes this much memory. Nothing is \
                 computed again until the mode next asks.",
            ),
            Command::Reload => (
                "Reload",
                "",
                "Runs everything again from the files on disk, whatever the runner held before.",
            ),
            Command::Fit => (
                "Fit",
                "Home",
                "Shows every card of the pipeline, wherever they lie.",
            ),
            Command::Help => (
                "Help",
                "F1",
                "\
A pipeline is a chain of nodes, each a card: it reads the frames of the cards wired into it, and \
gives one on, or several by name. Drag from a dot on the right of a card to a dot on the left of \
another to wire them, and right-click that dot to unwire it. Drag the background to pan, and \
scroll to zoom; scroll with Ctrl to pan down, and with Shift too to pan across. A card is its \
tile until a double-click on it, or its arrow, lays it open, and the same closes it. Drag a card \
to move it, and an open one by its corner to resize it.

While Help is on, everything says what it is for when the cursor rests on it. Press Help again \
to turn that off.",
            ),
            Command::Scheme => (
                "Scheme",
                "",
                "Switches the editor between its light and its dark colours, for this session. \
                 The file is not changed.",
            ),
        }
    }

    /// Returns its name, which its button reads.
    pub fn name(self) -> &'static str {
        self.line().0
    }

    /// Returns what Help says of it.
    pub fn says(self) -> &'static str {
        self.line().2
    }

    /// Returns the shortcuts as Help lists them: a line for each command that has one.
    pub fn keys() -> String {
        let keys: Vec<_> = Command::ALL
            .into_iter()
            .map(Command::line)
            .filter(|(_, key, _)| !key.is_empty())
            .map(|(name, key, _)| format!("{key}: {name}"))
            .collect();
        keys.join("\n")
    }

    /// Returns the command whose shortcut is `key` pressed with `modifiers`, if there is one.
    pub fn of(
        key: &Key,
        modifiers: Modifiers,
    ) -> Option<Command> {
        let key = match key.as_ref() {
            Key::Character(key) => key.to_uppercase(),
            Key::Named(key) => format!("{key:?}"),
            Key::Unidentified => return None,
        };
        // written as the table writes a shortcut, so the table is all there is to match
        let held: String = [
            (modifiers.command(), "Ctrl+"),
            (modifiers.alt(), "Alt+"),
            (modifiers.shift(), "Shift+"),
        ]
        .into_iter()
        .filter_map(|(is_held, held)| is_held.then_some(held))
        .collect();
        Command::ALL
            .into_iter()
            .find(|command| command.line().1 == format!("{held}{key}"))
    }
}
