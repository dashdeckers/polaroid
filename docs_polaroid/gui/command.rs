//! The commands: the one table of what a person tells the editor to do.

use std::collections::HashSet;

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use iced_test::Simulator;
use polaroid_gui::theme::tile::PAD;
use polaroid_gui::{Command, Deed, Editor, Lies, Message, card};
use polaroid_work::Ask;
use serde_json::json;

use crate::form::laid_open;
use crate::iced_tests::kit::{drag, pressed, simulator};
use crate::mode::{collects, says};
use crate::run::{file, ran};
use crate::{BAR, Result, after, document, opened, questions};

/// Returns the key that types `letter`.
fn letter(letter: &str) -> Key {
    Key::Character(letter.into())
}

/// Selects the first card of `editor`.
fn select_first(editor: &mut Editor) -> Result {
    let first = editor
        .shown()
        .cards
        .keys()
        .next()
        .copied()
        .map(Lies::Card);
    editor.update(Message::Selected(vec![first.ok_or("the file has a card")?]));
    Ok(())
}

/// Returns the commands that `window` told.
fn commands(window: Simulator<'_, Message>) -> Vec<Command> {
    window
        .into_messages()
        .filter_map(|message| match message {
            Message::Command(command) => Some(command),
            _ => None,
        })
        .collect()
}

/// Does `command` in `editor` as a press or a shortcut does, and returns what is asked.
fn tell(
    editor: &mut Editor,
    command: Command,
) -> Vec<Ask> {
    questions(editor.update(Message::Command(command)))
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
        (ctrl, letter("y"), Command::Redo),
        (ctrl, Key::Named(Named::Enter), Command::Run),
        (ctrl, letter("."), Command::Stop),
        (Modifiers::empty(), Key::Named(Named::Home), Command::Fit),
        (Modifiers::empty(), Key::Named(Named::F1), Command::Help),
    ];
    for (modifiers, key, command) in shortcuts {
        assert_eq!(
            Command::of(&key, modifiers, false),
            Some(command),
            "{key:?}"
        );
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
        assert_eq!(Command::of(&key, modifiers, false), None, "{key:?}");
    }
}

#[test]
fn a_key_that_a_field_has_for_its_text_is_no_command_while_a_field_or_a_table_has_the_focus()
-> Result {
    let (none, ctrl, shift) = (Modifiers::empty(), Modifiers::CTRL, Modifiers::SHIFT);
    let of_text = [
        (none, Named::Delete.into()),
        (none, Named::Enter.into()),
        (none, Named::Home.into()),
        (none, letter("k")),
        (none, letter("s")),
        (ctrl, letter("a")),
        (ctrl, letter("c")),
        (ctrl, letter("x")),
        (ctrl, letter("v")),
    ];
    for (held, key) in of_text {
        assert!(Command::of(&key, held, false).is_some(), "{key:?}");
        assert_eq!(Command::of(&key, held, true), None, "{key:?}");
    }
    let others = [
        (ctrl, letter("n")),
        (ctrl, letter("o")),
        (ctrl, letter("s")),
        (ctrl, letter("z")),
        (ctrl | shift, letter("z")),
        (ctrl, letter("y")),
        (ctrl, Named::Enter.into()),
        (ctrl, letter(".")),
        (ctrl, letter("b")),
        (none, Named::F1.into()),
        (ctrl, letter("g")),
        (ctrl | shift, letter("g")),
        (Modifiers::ALT, Named::ArrowUp.into()),
    ];
    for (held, key) in others {
        let command = Command::of(&key, held, false);
        assert!(command.is_some(), "{key:?}");
        assert_eq!(Command::of(&key, held, true), command);
    }

    // a card is selected, and nothing is in the field that is typed in
    let (mut editor, _) = laid_open("with_row_index", json!({ "offset": 3 }))?;
    select_first(&mut editor)?;
    let mut window = simulator(editor.view());
    window.click("3")?;
    window.simulate(["x", "c"].map(|key| pressed(letter(key), Modifiers::COMMAND)));
    assert_eq!(commands(window), []);

    let (editor, _) = ran(file())?;
    let card = editor
        .shown()
        .cards
        .values()
        .next()
        .ok_or("the file has a card")?
        .bounds;
    // the table is the last thing in the card
    let table = (card.center_x(), card.y + card.height - PAD - 10.0 + BAR);
    let keys = || {
        [
            pressed(letter("a"), Modifiers::COMMAND),
            pressed(Named::Home, Modifiers::empty()),
        ]
    };
    let mut window = simulator(editor.view());
    drag(&mut window, table, &[], true);
    window.simulate(keys());
    assert_eq!(commands(window), []);
    let mut window = simulator(editor.view());
    drag(&mut window, table, &[], true);
    drag(&mut window, (700.0, 500.0), &[], true);
    window.simulate(keys());
    assert_eq!(
        commands(window),
        [
            Command::SelectAll,
            Command::Fit
        ]
    );
    Ok(())
}

#[test]
fn a_key_is_heard_in_the_window_itself_enter_opens_or_closes_what_is_selected_and_ctrl_enter_runs_the_file_also_from_a_field_of_a_card()
-> Result {
    let (mut editor, _) = laid_open("with_row_index", json!({ "offset": 3 }))?;
    select_first(&mut editor)?;
    after(&mut editor, |simulator| {
        simulator.tap_key(Named::Enter);
        Ok(())
    })?;
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .ui["open"],
        json!(true)
    );

    // the field of an id has an Enter of its own
    let (editor, _) = laid_open("with_row_index", json!({ "offset": 3 }))?;
    let mut window = simulator(editor.view());
    window.click("open")?;
    window.simulate([pressed(
        Named::Enter,
        Modifiers::COMMAND,
    )]);
    let told: Vec<Message> = window
        .into_messages()
        .collect();
    assert!(told.contains(&Message::Command(Command::Run)));
    assert!(
        !told
            .iter()
            .any(|message| matches!(message, Message::Card(_, card::Message::Entered)))
    );
    Ok(())
}

#[test]
fn help_lists_the_shortcut_of_every_command_that_has_one() {
    let listed = "\
Ctrl+N: New
Ctrl+O: Load
Ctrl+S: Save
Ctrl+Z: Undo
Ctrl+Shift+Z or Ctrl+Y: Redo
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
    // nothing is out to stop, held to clear, changed to save, or done to take back
    for command in [
        Command::Stop,
        Command::Clear,
        Command::Save,
        Command::Undo,
        Command::Redo,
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
fn run_runs_once_the_file_is_checked_and_asks_for_nothing_before() -> Result {
    let (mut editor, _) = Editor::open(document(file())?, None, Vec::new());
    assert_eq!(tell(&mut editor, Command::Run), []);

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
    let ends = |editor: &mut Editor, command| {
        editor
            .update(Message::Command(command))
            .contains(&Deed::End)
    };
    let (mut editor, _) = ran(file())?;
    assert!(!ends(&mut editor, Command::Stop) && ends(&mut editor, Command::Clear));
    // nothing is held any more
    assert!(!ends(&mut editor, Command::Clear));

    let (mut editor, _) = opened(file())?;
    assert!(!ends(&mut editor, Command::Stop));
    tell(&mut editor, Command::Run);
    assert!(!ends(&mut editor, Command::Clear) && ends(&mut editor, Command::Stop));
    Ok(())
}

#[test]
fn what_only_the_program_can_do_is_returned_as_a_deed() -> Result {
    let (mut editor, _) = opened(file())?;
    editor.update(Message::Command(Command::SelectAll));
    for (command, deed) in [
        (Command::Load, Deed::Load),
        (Command::Save, Deed::Name),
        (Command::Copy, Deed::Stamp(false)),
        (Command::Cut, Deed::Stamp(true)),
    ] {
        assert_eq!(editor.update(Message::Command(command)), [deed]);
    }
    Ok(())
}
