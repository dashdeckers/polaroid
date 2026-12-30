//! The commands: what a person tells the editor to do, each with its shortcut and its help.

mod lines;

use iced::keyboard::{Key, Modifiers};

/// What a person tells the editor to do: each is one line of the one table, in `line`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    New,
    /// The file is opened again as it lies on disk.
    Reset,
    Load,
    Save,
    Undo,
    Redo,
    /// Manual's button, whatever it reads: Check until the file is checked, and Run then.
    Run,
    Stop,
    Clear,
    /// Every card is brought into view.
    Fit,
    /// The sidebar is shown, or hidden.
    Names,
    Help,
    /// The window is light where it was dark, or dark.
    Scheme,
    /// The selected cards are removed, and the selected chips taken off the canvas.
    Delete,
    SelectAll,
    /// The selected cards become a group, and one card of it.
    Group,
    /// The one selected card of a group becomes the nodes of its group.
    Ungroup,
    /// The selected cards are laid open, or closed where the first of them is open.
    OpenClose,
    /// The frames the selected cards show are kept, or let go where the first is kept.
    Keep,
    /// The selected cards are left out of a Run, or taken in where the first is left out.
    StopHere,
    /// The canvas shows what the group shown is used on: a step out of it.
    Leave,
    /// The selected cards go onto the clipboard, with the names they need.
    Copy,
    /// The selected cards go onto the clipboard, and off the canvas.
    Cut,
    /// What the chosen entry of the clipboard holds is added to the canvas.
    Paste,
}

impl Command {
    /// Every command, in the order Help lists the shortcuts.
    pub const ALL: [Command; 24] = [
        Command::New,
        Command::Reset,
        Command::Load,
        Command::Save,
        Command::Undo,
        Command::Redo,
        Command::Run,
        Command::Stop,
        Command::Clear,
        Command::Fit,
        Command::Names,
        Command::Help,
        Command::Scheme,
        Command::Delete,
        Command::SelectAll,
        Command::Group,
        Command::Ungroup,
        Command::OpenClose,
        Command::Keep,
        Command::StopHere,
        Command::Leave,
        Command::Copy,
        Command::Cut,
        Command::Paste,
    ];

    /// Returns its name, which its button reads.
    pub fn name(self) -> &'static str {
        self.line().0
    }

    /// Returns its shortcut as the table writes it, or nothing where it has none.
    pub fn key(self) -> &'static str {
        self.line().1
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

    /// Returns whether `key` pressed with `modifiers` is the window's own in a field that writes the
    /// file too, which is not handed it: a step back or forward, which it would tell as an edit
    /// anew, and Run, which it would take for Enter.
    pub fn is_reserved(
        key: &Key,
        modifiers: Modifiers,
    ) -> bool {
        let command = Command::of(key, modifiers, true);
        matches!(command, Some(Command::Undo | Command::Redo | Command::Run))
    }

    /// Returns the command whose shortcut is `key` pressed with `modifiers`, if there is one.
    /// While `is_typing`, with the focus in a field or on a table, a key that a field has for its
    /// text is none.
    pub fn of(
        key: &Key,
        modifiers: Modifiers,
        is_typing: bool,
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
        let pressed = format!("{held}{key}");
        // a field writes, selects or moves with these, also where it leaves one alone
        let is_text = matches!(
            pressed.as_str(),
            "Delete" | "Enter" | "Home" | "K" | "S" | "Ctrl+A" | "Ctrl+C" | "Ctrl+X" | "Ctrl+V"
        );
        Command::ALL
            .into_iter()
            .find(|command| {
                command
                    .key()
                    .split(" or ")
                    .any(|key| key == pressed)
                    && !(is_typing && is_text)
            })
    }
}
