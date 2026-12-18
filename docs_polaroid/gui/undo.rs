//! Undo and redo: a step back in the edits, and forward again.

use iced::event::Status;
use iced::keyboard::key::{NativeCode, Physical};
use iced::{Event, keyboard};
use polaroid_core::Document;
use polaroid_edit::{Edit, List};
use polaroid_gui::{Command, Editor, Key, Message, Undo};
use polaroid_work::Ask;
use serde_json::json;

use crate::form::{args, laid_open};
use crate::mode::take;
use crate::run::file;
use crate::{Result, after, document, opened, simulator};

const UNDO: Message = Message::Command(Command::Undo);
const REDO: Message = Message::Command(Command::Redo);

/// Returns the keys of the cards `editor` shows, in their order.
fn keys(editor: &Editor) -> Vec<Key> {
    editor
        .shown()
        .cards
        .keys()
        .copied()
        .collect()
}

/// Returns how many rows the limit of `file()` takes in `editor` now.
fn taken(editor: &Editor) -> &serde_json::Value {
    &editor
        .document()
        .nodes[1]
        .args["n"]
}

/// Returns a press of the keys of a step back, as a window hands it to what it shows.
fn step_back() -> Event {
    let key = keyboard::Key::Character("z".into());
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: Physical::Unidentified(NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::COMMAND,
        repeat: false,
        text: None,
    })
}

/// Keeps the frame of the limit of `file()` in `editor`, or lets it go.
fn keep(
    editor: &mut Editor,
    is_kept: bool,
) -> Result {
    let frame = "few/frame"
        .to_owned()
        .try_into()?;
    editor.update(Message::Edit(Edit::Keep(frame, is_kept)));
    Ok(())
}

#[test]
fn undo_brings_back_the_file_before_the_newest_edit_and_redo_the_edit_again() -> Result {
    let (mut editor, _) = opened(file())?;
    let first: Document = (**editor.document()).clone();
    take(&mut editor, 1);
    keep(&mut editor, false)?;
    let last: Document = (**editor.document()).clone();

    editor.update(UNDO);
    assert_eq!(
        editor
            .document()
            .keep
            .len(),
        2
    );
    assert_eq!(taken(&editor), 1);
    editor.update(UNDO);
    assert_eq!(**editor.document(), first);
    // there is nothing before the file as it was opened
    editor.update(UNDO);
    assert_eq!(**editor.document(), first);

    editor.update(REDO);
    editor.update(REDO);
    editor.update(REDO);
    assert_eq!(**editor.document(), last);
    Ok(())
}

#[test]
fn the_file_that_undo_brings_back_is_checked_anew() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    let asks = take(&mut editor, 1);
    crate::answered(&mut editor, &mut worker, asks);
    let asks = editor.update(UNDO);
    assert_eq!(
        asks,
        [Ask::Check {
            revision: 2,
            document: document(file())?,
            shown: editor
                .document()
                .nodes
                .iter()
                .map(|node| node.id.clone())
                .collect(),
        }]
    );
    Ok(())
}

#[test]
fn edits_that_put_at_one_place_one_after_the_other_are_one_step() -> Result {
    let (mut editor, _) = opened(file())?;
    for rows in 3..9 {
        take(&mut editor, rows);
    }
    editor.update(UNDO);
    assert_eq!(taken(&editor), 2);
    editor.update(REDO);
    assert_eq!(taken(&editor), 8);

    // an edit elsewhere between them parts the steps
    keep(&mut editor, false)?;
    take(&mut editor, 9);
    editor.update(UNDO);
    assert_eq!(taken(&editor), 8);
    Ok(())
}

#[test]
fn a_press_of_the_button_or_of_enter_ends_the_step_though_the_next_edit_puts_at_its_place() -> Result
{
    let (mut editor, _) = opened(file())?;
    take(&mut editor, 3);
    take(&mut editor, 4);
    editor.update(Message::Pressed);
    take(&mut editor, 5);
    take(&mut editor, 6);

    editor.update(UNDO);
    assert_eq!(taken(&editor), 4);
    editor.update(UNDO);
    assert_eq!(taken(&editor), 2);
    Ok(())
}

#[test]
fn undo_and_redo_are_the_editors_while_a_field_has_the_focus_and_the_field_shows_the_file_again()
-> Result {
    let (mut editor, _) = laid_open("with_row_index", json!({ "offset": 3 }))?;
    after(&mut editor, |simulator| {
        simulator.click("3")?;
        simulator.typewrite("1");
        // the field takes no step back of its own, so the key is left for the command
        assert_eq!(simulator.simulate([step_back()]), [Status::Ignored]);
        Ok(())
    })?;
    assert_ne!(args(&editor)["offset"], 3);

    editor.update(UNDO);
    assert_eq!(args(&editor)["offset"], 3);
    let mut undone = simulator(editor.view());
    undone.find("3")?;
    Ok(())
}

#[test]
fn a_field_that_writes_nothing_to_the_file_keeps_its_own_steps_back() -> Result {
    let (mut editor, _) = laid_open("with_row_index", json!({ "offset": 3 }))?;
    editor.update(Message::Command(Command::Names));
    after(&mut editor, |simulator| {
        simulator.click("search")?;
        simulator.typewrite("ab");
        // the search takes the key for itself, so no command is told of it
        assert_eq!(simulator.simulate([step_back()]), [Status::Captured]);
        Ok(())
    })?;
    Ok(())
}

#[test]
fn an_edit_after_an_undo_forgets_what_was_undone() -> Result {
    let (mut editor, _) = opened(file())?;
    take(&mut editor, 1);
    editor.update(UNDO);
    keep(&mut editor, false)?;
    editor.update(REDO);
    assert_eq!(taken(&editor), 2);
    assert_eq!(
        editor
            .document()
            .keep
            .len(),
        1
    );
    Ok(())
}

#[test]
fn undoing_back_to_what_was_saved_makes_the_file_saved_again() -> Result {
    let (mut editor, _) = crate::file::at("undone")?;
    take(&mut editor, 1);
    assert_eq!(editor.title(), "pipeline.json*");
    editor.update(UNDO);
    assert_eq!(editor.title(), "pipeline.json");
    editor.update(REDO);
    assert_eq!(editor.title(), "pipeline.json*");
    Ok(())
}

#[test]
fn a_node_that_undo_brings_back_is_the_card_it_was() -> Result {
    let (mut editor, _) = opened(file())?;
    let before = keys(&editor);
    editor.update(Message::Edit(Edit::Remove(List::File, vec![0])));
    assert_eq!(keys(&editor), before[1..]);
    editor.update(UNDO);
    assert_eq!(keys(&editor), before);

    // a node added anew is another card, though the one before it is back
    let again = json!({ "id": "again", "block": "limit" });
    let added = Edit::Add(List::File, vec![serde_json::from_value(again)?]);
    editor.update(Message::Edit(added));
    assert!(!before.contains(&keys(&editor)[2]));
    Ok(())
}

#[test]
fn the_newest_two_hundred_steps_are_kept() -> Result {
    let (mut editor, _) = opened(file())?;
    for step in 0..=Undo::MOST {
        keep(&mut editor, step % 2 == 1)?;
    }
    for _ in 0..=Undo::MOST {
        editor.update(UNDO);
    }
    // the first of the edits is the one that is not taken back
    assert_eq!(Undo::MOST, 200);
    assert_eq!(
        editor
            .document()
            .keep
            .len(),
        1
    );
    Ok(())
}
