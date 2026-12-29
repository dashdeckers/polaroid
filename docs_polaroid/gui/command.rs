//! The commands: the one table of what a person tells the editor to do.

use std::collections::HashSet;

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use polaroid_gui::{Command, Editor, Message};
use polaroid_work::Ask;

use crate::mode::{collects, says};
use crate::run::{file, ran};
use crate::{Result, document, opened};

/// Returns the key that types `letter`.
fn letter(letter: &str) -> Key {
    Key::Character(letter.into())
}

/// Does `command` in `editor` as a press or a shortcut does, and returns what is asked.
fn tell(
    editor: &mut Editor,
    command: Command,
) -> Vec<Ask> {
    editor.update(Message::Command(command))
}

#[test]
fn a_shortcut_is_the_key_of_its_command_whichever_case_the_key_types() {
    let (ctrl, shift) = (Modifiers::CTRL, Modifiers::SHIFT);
    let shortcuts = [
        (ctrl, letter("n"), Command::New),
        (ctrl, letter("o"), Command::Load),
        (ctrl, letter("s"), Command::Save),
        (ctrl, letter("z"), Command::Undo),
        (ctrl | shift, letter("z"), Command::Redo),
        (ctrl | shift, letter("Z"), Command::Redo),
        (ctrl, Key::Named(Named::Enter), Command::Run),
        (ctrl, letter("."), Command::Stop),
        (Modifiers::empty(), Key::Named(Named::Home), Command::Fit),
        (Modifiers::empty(), Key::Named(Named::F1), Command::Help),
    ];
    for (modifiers, key, command) in shortcuts {
        assert_eq!(Command::of(&key, modifiers), Some(command), "{key:?}");
    }
}

#[test]
fn a_key_that_is_no_shortcut_is_no_command() {
    let (ctrl, shift, alt) = (Modifiers::CTRL, Modifiers::SHIFT, Modifiers::ALT);
    let others = [
        (Modifiers::empty(), letter("z")),
        (shift, letter("S")),
        (ctrl | alt, letter("s")),
        (ctrl, letter("q")),
        (ctrl, Key::Named(Named::Home)),
        (Modifiers::empty(), Key::Named(Named::Tab)),
        (ctrl, Key::Unidentified),
    ];
    for (modifiers, key) in others {
        assert_eq!(Command::of(&key, modifiers), None, "{key:?}");
    }
}

#[test]
fn help_lists_the_shortcut_of_every_command_that_has_one() {
    let listed = "\
Ctrl+N: New
Ctrl+O: Load
Ctrl+S: Save
Ctrl+Z: Undo
Ctrl+Shift+Z: Redo
Ctrl+Enter: Run
Ctrl+.: Stop
Home: Fit
Ctrl+B: Names
F1: Help
Delete: Delete
Ctrl+A: Select all
Ctrl+G: Group
Ctrl+Shift+G: Ungroup
Enter: Open or close
K: Keep
S: Stop here
Alt+ArrowUp: Leave
Ctrl+C: Copy
Ctrl+X: Cut
Ctrl+V: Paste";
    assert_eq!(Command::keys(), listed);
}

#[test]
fn every_command_has_a_name_of_its_own_and_says_what_it_is_for() {
    let names: HashSet<_> = Command::ALL
        .into_iter()
        .map(Command::name)
        .collect();
    assert_eq!(names.len(), Command::ALL.len());
    for command in Command::ALL {
        assert!(
            command
                .says()
                .ends_with('.'),
            "{command:?}"
        );
    }
}

#[test]
fn a_command_that_cannot_be_done_now_does_nothing() -> Result {
    let (mut editor, path) = crate::file::at("idle")?;
    // nothing is out to stop, nothing is held to clear, and nothing is changed to save
    for command in [
        Command::Stop,
        Command::Clear,
        Command::Save,
    ] {
        assert!(!editor.takes(command), "{command:?}");
        assert_eq!(tell(&mut editor, command), []);
    }
    assert!(!says(
        &editor,
        "The Run was stopped, and what the runner held is gone."
    ));
    std::fs::remove_file(&path)?;
    tell(&mut editor, Command::Save);
    assert!(!path.exists());
    // a file with no place has none to be read from again
    let (editor, _) = opened(file())?;
    assert!(!editor.takes(Command::Reset));
    Ok(())
}

#[test]
fn run_asks_the_check_again_until_the_file_is_checked_and_runs_it_then() -> Result {
    let (mut editor, _) = Editor::open(document(file())?, None, Vec::new());
    assert!(matches!(
        tell(&mut editor, Command::Run)[..],
        [Ask::Check { revision: 0, .. }]
    ));

    let (mut editor, _) = opened(file())?;
    let asks = tell(&mut editor, Command::Run);
    assert_eq!(collects(&asks), [["sound/frame", "few/frame"]]);
    // while that collect is out there is nothing to run, and Stop is taken
    assert!(!editor.takes(Command::Run));
    assert_eq!(tell(&mut editor, Command::Run), []);
    assert!(editor.takes(Command::Stop));
    Ok(())
}

#[test]
fn stop_and_clear_end_the_runner_only_where_they_are_taken() -> Result {
    let ends = |editor: &Editor| {
        [
            Command::Stop,
            Command::Clear,
            Command::Run,
        ]
        .map(|command| editor.ends(&Message::Command(command)))
    };
    let (editor, _) = ran(file())?;
    assert_eq!(ends(&editor), [false, true, false]);

    let (mut editor, _) = opened(file())?;
    assert_eq!(ends(&editor), [false, false, false]);
    tell(&mut editor, Command::Run);
    assert_eq!(ends(&editor), [true, false, false]);
    Ok(())
}
