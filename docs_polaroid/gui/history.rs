//! The history of a file: its checkpoints in the panel, set, gone to, named and deleted.

use std::path::PathBuf;
use std::sync::Arc;

use iced::event::Status;
use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use polaroid_core::{Document, Name};
use polaroid_edit::Edit;
use polaroid_gui::history::{self, lines};
use polaroid_gui::{Command, Editor, Message};
use polaroid_history::History;
use polaroid_iced::theme::{control, extent, light, spacing};
use polaroid_work::{Ask, Worker};

use crate::iced_tests::kit::{WINDOW, pressed, shot, simulator};
use crate::mode::{click, says, take};
use crate::run::file;
use crate::sidebar::named;
use crate::{BAR, Result, SOUND, after, answered, document, opened, press};

/// What the clock reads whenever these tests set a checkpoint.
const TIME: &str = "2026-12-22 15:04:31";

const NOTHING: &str = "Nothing changed since the checkpoint here.";

const KEPT: &str = "kept before going elsewhere";

/// Returns an editor on `file()` in a folder for the test `name`, the history shown in place of the
/// sidebar, and where the file is.
fn at(name: &str) -> Result<(Editor, PathBuf)> {
    let (mut editor, path) = crate::file::at(&format!("history-{name}"))?;
    editor.update(Message::Command(Command::Names));
    editor.update(Message::Command(Command::History));
    editor.dated(TIME.to_owned());
    Ok((editor, path))
}

/// Types `text` into the field of `editor` that reads `label`.
fn types(
    editor: &mut Editor,
    label: &str,
    text: &str,
) -> Result {
    after(editor, |window| {
        window.click(label)?;
        window.typewrite(text);
        Ok(())
    })?;
    Ok(())
}

/// Types `text` into the field of `editor` that reads `label`, and presses Enter.
fn enter(
    editor: &mut Editor,
    label: &str,
    text: &str,
) -> Result {
    types(editor, label, text)?;
    after(editor, |window| {
        window.click(text)?;
        window.tap_key(Named::Enter);
        Ok(())
    })?;
    Ok(())
}

/// Sets a checkpoint of `editor` that says `message`, of the limit at this many rows, and returns
/// the pipeline.
fn set(
    editor: &mut Editor,
    message: &str,
    rows: u64,
) -> Result<Arc<Document>> {
    take(editor, rows);
    enter(editor, "What changed?", message)?;
    Ok(Arc::clone(editor.document()))
}

/// Presses the checkpoint of `message` and then `button`, and returns what `editor` asks then.
fn does(
    editor: &mut Editor,
    message: &str,
    button: &str,
) -> Result<Vec<Ask>> {
    click(editor, message)?;
    click(editor, button)
}

#[test]
fn the_button_at_the_end_of_the_bar_shows_the_history_on_the_right_and_hides_it_again() -> Result {
    let (mut editor, _) = opened(file())?;
    let button = (WINDOW.width - spacing::S - control::M / 2.0, BAR / 2.0);
    assert!(!says(&editor, "Set checkpoint"));
    press(&mut editor, &[button]);
    let set = simulator(editor.view())
        .find("Set checkpoint")?
        .bounds();
    assert!(set.x > WINDOW.width - extent::XL);
    press(&mut editor, &[button]);
    assert!(!says(&editor, "Set checkpoint"));
    Ok(())
}

#[test]
fn a_file_with_no_place_has_to_be_saved_before_it_has_a_history() -> Result {
    let (mut editor, _) = opened(file())?;
    editor.update(Message::Command(Command::History));
    let why = "Save the pipeline first: its history lies beside its file.";
    assert!(says(&editor, why));
    types(&mut editor, "What changed?", "first version")?;
    let (_, path) = at("place")?;
    editor.update(Message::Named(Some(path)));
    assert!(!says(&editor, why));
    click(&mut editor, "Set checkpoint")?;
    assert!(says(&editor, "first version") && says(&editor, NOTHING));
    // where the dialog was open twice, the last place counts
    let (_, last) = at("last-place")?;
    editor.update(Message::Named(Some(last)));
    assert!(!says(&editor, "first version"));
    Ok(())
}

#[test]
fn a_checkpoint_keeps_the_pipeline_with_what_was_typed_and_saves_the_file() -> Result {
    let (mut editor, path) = at("set")?;
    let one = set(&mut editor, "less wobble", 1)?;
    for read in [
        "less wobble",
        TIME,
        "here",
        "main",
        NOTHING,
    ] {
        assert!(says(&editor, read), "{read}");
    }
    assert_eq!(editor.title(), "pipeline.json");
    assert_eq!(Document::load(&path)?, *one);
    // Enter pressed twice, before the window is drawn again, sets one
    editor.update(Message::History(history::Message::Set));
    assert!(!says(&editor, "no message"));
    // the next window that opens the file stands on it
    let history = History::open(&path)?;
    let here = history
        .here()
        .ok_or("the window rested there")?;
    assert_eq!(history.document(here)?, *one);
    take(&mut editor, 2);
    assert!(says(&editor, "It goes on the branch main."));
    click(&mut editor, "Set checkpoint")?;
    assert!(says(&editor, "no message"));
    Ok(())
}

#[test]
fn once_a_checkpoint_is_set_the_field_is_empty_and_the_next_text_is_typed_into_it() -> Result {
    let ((empty, _), (mut typed, _), (mut emptied, _)) =
        (at("empty")?, at("typed")?, at("emptied")?);
    typed.update(Message::History(history::Message::Typed("one".to_owned())));
    set(&mut emptied, "one", 1)?;
    let mut window = simulator(empty.view());
    window.click("What changed?")?;
    window.typewrite("one");
    // what is selected in the text that goes is not of the one that comes
    window.simulate([pressed(
        Named::Home,
        Modifiers::SHIFT,
    )]);
    window
        .drain()
        .for_each(drop);
    let mut window = window
        .rebuild(typed.view())
        .rebuild(emptied.view());
    window.typewrite("two");
    let told = window
        .into_messages()
        .last();
    let next = Message::History(history::Message::Typed("two".to_owned()));
    assert_eq!(told, Some(next));
    Ok(())
}

#[test]
fn going_to_a_checkpoint_shows_the_pipeline_as_it_was_and_the_file_changes_with_save() -> Result {
    let (mut editor, path) = at("go")?;
    let mut worker = Worker::new(polaroid_builtins::blocks(), Err("no user".to_owned()));
    let one = set(&mut editor, "one", 1)?;
    let two = set(&mut editor, "two", 2)?;
    let asks = editor.update(Message::Command(Command::Run));
    answered(&mut editor, &mut worker, asks);
    let keys = Vec::from_iter(
        editor
            .shown()
            .cards
            .keys()
            .copied(),
    );
    let asks = does(&mut editor, "one", "Go there")?;
    assert_eq!(**editor.document(), *one);
    // new cards, so nothing that was laid open or selected before is theirs
    let cards = &editor.shown().cards;
    assert!(
        keys.iter()
            .all(|key| !cards.contains_key(key))
    );
    assert!(
        asks.iter()
            .any(|ask| matches!(ask, Ask::Check { document, .. } if *document == one))
    );
    assert_eq!(Document::load(&path)?, *two);
    editor.update(Message::Command(Command::Save));
    assert_eq!(Document::load(&path)?, *one);
    Ok(())
}

#[test]
fn what_no_checkpoint_has_is_kept_as_one_before_the_window_goes_elsewhere() -> Result {
    let (mut editor, path) = at("kept")?;
    set(&mut editor, "one", 1)?;
    let two = set(&mut editor, "two", 2)?;
    take(&mut editor, 3);
    let work = Arc::clone(editor.document());
    does(&mut editor, "one", "Go there")?;
    // the file is not written, as nobody saved it
    assert_eq!(Document::load(&path)?, *two);
    does(&mut editor, KEPT, "Go there")?;
    assert_eq!(**editor.document(), *work);
    // where something is typed that says what it is
    take(&mut editor, 4);
    types(&mut editor, "What changed?", "a wider band")?;
    does(&mut editor, "one", "Go there")?;
    assert!(says(&editor, "a wider band") && says(&editor, "What changed?"));
    // and what a checkpoint had that another window deleted is in none
    let mut other = History::open(&path)?;
    let here = other
        .checkpoints()?
        .pop()
        .ok_or("four were set")?;
    other.delete(here.id)?;
    does(&mut editor, "two", "Go there")?;
    let kept = other
        .checkpoints()?
        .iter()
        .filter(|checkpoint| checkpoint.message == KEPT)
        .count();
    assert_eq!(kept, 2);
    Ok(())
}

#[test]
fn going_back_to_the_checkpoint_here_takes_back_what_changed_since_and_keeps_that_too() -> Result {
    let (mut editor, _) = at("back")?;
    let one = set(&mut editor, "one", 1)?;
    assert_eq!(does(&mut editor, "one", "Go there")?, []);
    take(&mut editor, 2);
    click(&mut editor, "Go there")?;
    assert_eq!(**editor.document(), *one);
    assert!(says(&editor, KEPT));
    Ok(())
}

#[test]
fn a_card_laid_open_to_look_at_is_not_kept_as_a_checkpoint() -> Result {
    let (mut editor, _) = at("look")?;
    set(&mut editor, "one", 1)?;
    let two = set(&mut editor, "two", 2)?;
    does(&mut editor, "one", "Go there")?;
    let plate = (SOUND.0 + 40.0, SOUND.1 + 40.0);
    press(&mut editor, &[plate, plate]);
    assert!(!says(&editor, NOTHING));
    does(&mut editor, "two", "Go there")?;
    assert_eq!(**editor.document(), *two);
    assert!(!says(&editor, KEPT));
    Ok(())
}

#[test]
fn a_change_of_the_order_alone_is_kept_too() -> Result {
    let (mut editor, path) = at("order")?;
    document(named())?.save(&path)?;
    editor.update(Message::Loaded(Some(path)));
    enter(&mut editor, "What changed?", "one")?;
    assert!(says(&editor, NOTHING));
    editor.update(Message::Edit(Edit::Order(Name::from("least"), 0)));
    assert!(!says(&editor, NOTHING));
    does(&mut editor, "one", "Go there")?;
    assert!(says(&editor, KEPT));
    Ok(())
}

#[test]
fn undo_after_going_to_a_checkpoint_brings_back_where_the_window_stood_too() -> Result {
    let (mut editor, _) = at("undo")?;
    let one = set(&mut editor, "one", 1)?;
    let two = set(&mut editor, "two", 2)?;
    does(&mut editor, "one", "Go there")?;
    editor.update(Message::Command(Command::Undo));
    assert_eq!(*editor.document(), two);
    assert!(says(&editor, NOTHING));
    editor.update(Message::Command(Command::Redo));
    assert_eq!(**editor.document(), *one);
    assert!(says(&editor, NOTHING));
    take(&mut editor, 3);
    assert!(says(&editor, "It begins a new branch."));
    Ok(())
}

#[test]
fn after_undo_back_to_the_pipeline_of_the_checkpoint_here_nothing_changed_since() -> Result {
    let (mut editor, _) = at("same")?;
    set(&mut editor, "one", 1)?;
    // the program tells of the Enter that set it, which ends a step of undo
    editor.update(Message::Pressed);
    take(&mut editor, 2);
    // the history is read anew while the two differ
    editor.update(Message::Command(Command::History));
    editor.update(Message::Command(Command::History));
    assert!(!says(&editor, NOTHING));
    editor.update(Message::Command(Command::Undo));
    assert!(says(&editor, NOTHING));
    Ok(())
}

#[test]
fn going_to_the_checkpoint_that_undo_led_back_to_keeps_no_other_one() -> Result {
    let (mut editor, path) = at("led-back")?;
    let one = set(&mut editor, "one", 1)?;
    editor.update(Message::Pressed);
    set(&mut editor, "two", 2)?;
    editor.update(Message::Command(Command::Undo));
    assert_eq!(*editor.document(), one);
    does(&mut editor, "one", "Go there")?;
    let list = History::open(&path)?.checkpoints()?;
    assert_eq!(list.len(), 2);
    Ok(())
}

#[test]
fn undo_back_to_a_checkpoint_that_was_deleted_stands_on_the_one_under_it() -> Result {
    let (mut editor, _) = at("undone")?;
    set(&mut editor, "one", 1)?;
    set(&mut editor, "two", 2)?;
    take(&mut editor, 3);
    let work = Arc::clone(editor.document());
    does(&mut editor, "one", "Go there")?;
    does(&mut editor, KEPT, "Delete")?;
    click(&mut editor, "Delete")?;
    editor.update(Message::Command(Command::Undo));
    assert_eq!(*editor.document(), work);
    assert!(says(&editor, "It goes on the branch main."));
    Ok(())
}

#[test]
fn undo_and_run_are_the_editors_while_a_field_of_the_history_has_the_focus() -> Result {
    let (mut editor, _) = at("keys")?;
    after(&mut editor, |window| {
        window.click("What changed?")?;
        window.typewrite("one");
        for key in [
            Key::Character("z".into()),
            Key::Named(Named::Enter),
        ] {
            // no field takes the keys for itself, so the window is told of them
            assert_eq!(
                window.simulate([pressed(
                    key,
                    Modifiers::COMMAND
                )]),
                [Status::Ignored]
            );
        }
        Ok(())
    })?;
    Ok(())
}

#[test]
fn a_branch_and_a_label_are_named_in_a_field_and_enter_or_the_button_puts_them_on() -> Result {
    let (mut editor, _) = at("named")?;
    set(&mut editor, "one", 1)?;
    does(&mut editor, "one", "New branch")?;
    enter(&mut editor, "Name of the new branch", "trial")?;
    click(&mut editor, "Label")?;
    click(&mut editor, "Cancel")?;
    click(&mut editor, "Label")?;
    types(&mut editor, "Name of the label", "sent")?;
    click(&mut editor, "Label")?;
    assert!(says(&editor, "trial") && says(&editor, "sent"));
    take(&mut editor, 2);
    assert!(says(&editor, "It goes on the branch trial."));
    Ok(())
}

#[test]
fn why_a_name_is_refused_is_said_in_the_panel_and_the_name_stays_to_be_changed() -> Result {
    let (mut editor, _) = at("refused")?;
    set(&mut editor, "one", 1)?;
    does(&mut editor, "one", "New branch")?;
    enter(&mut editor, "Name of the new branch", "main ")?;
    let why = "the name `main` is taken";
    assert!(says(&editor, why) && says(&editor, "main "));
    click(&mut editor, "Cancel")?;
    assert!(!says(&editor, why));
    Ok(())
}

#[test]
fn a_checkpoint_or_a_name_is_deleted_by_a_second_press_alone() -> Result {
    let (mut editor, _) = at("delete")?;
    for (rows, message) in (0..).zip(["one", "two", "three"]) {
        set(&mut editor, message, rows)?;
    }
    let asked = "Delete this checkpoint for good?";
    does(&mut editor, "two", "Delete")?;
    assert!(says(&editor, asked));
    // what was asked of one is not asked of another
    click(&mut editor, "three")?;
    assert!(!says(&editor, asked));
    does(&mut editor, "two", "Delete")?;
    click(&mut editor, "Cancel")?;
    assert!(says(&editor, "two"));
    click(&mut editor, "Delete")?;
    click(&mut editor, "Delete")?;
    assert!(!says(&editor, "two") && says(&editor, "one") && says(&editor, "three"));
    Ok(())
}

#[test]
fn another_file_shows_its_own_history_where_that_of_this_one_is_shown() -> Result {
    let (mut editor, _) = at("this")?;
    set(&mut editor, "one", 1)?;
    let (_, other) = at("other")?;
    editor.update(Message::Loaded(Some(other)));
    assert!(says(&editor, "Set checkpoint") && !says(&editor, "one"));
    Ok(())
}

#[test]
fn what_another_window_set_is_there_when_the_history_is_shown_again() -> Result {
    let (mut editor, path) = at("again")?;
    let mut other = History::open(&path)?;
    other.set(editor.document(), "from elsewhere", TIME)?;
    assert!(!says(&editor, "from elsewhere"));
    editor.update(Message::Command(Command::History));
    editor.update(Message::Command(Command::History));
    assert!(says(&editor, "from elsewhere"));
    Ok(())
}

#[test]
fn what_another_window_deleted_is_said_to_be_gone_and_leaves_the_list_once_it_is_asked_for()
-> Result {
    let (mut editor, path) = at("gone")?;
    set(&mut editor, "one", 1)?;
    set(&mut editor, "two", 2)?;
    let mut other = History::open(&path)?;
    let list = other.checkpoints()?;
    let one = list
        .last()
        .ok_or("two were set")?;
    other.delete(one.id)?;
    does(&mut editor, "one", "Go there")?;
    assert!(says(
        &editor,
        "this checkpoint is not in the history any more"
    ));
    assert!(says(&editor, "two") && !says(&editor, "one"));
    Ok(())
}

#[test]
fn a_long_message_leaves_room_for_the_list_and_for_what_can_be_done() -> Result {
    let (mut editor, _) = at("long")?;
    let long = ["less wobble"; 200].join(" ");
    set(&mut editor, &long, 1)?;
    click(&mut editor, &long)?;
    let delete = simulator(editor.view())
        .find("Delete")?
        .bounds();
    assert!(delete.y + delete.height < WINDOW.height);
    // the row in the list still takes a press, which lets it go
    click(&mut editor, &long)?;
    assert!(!says(&editor, "Delete"));
    Ok(())
}

#[test]
fn the_first_line_keeps_the_first_lane_and_a_branch_leaves_it_to_the_right() -> Result {
    let (mut editor, path) = at("graph")?;
    set(&mut editor, "one", 1)?;
    set(&mut editor, "two", 2)?;
    does(&mut editor, "one", "Go there")?;
    set(&mut editor, "three", 3)?;
    let mut history = History::open(&path)?;
    let drawn = lines(&history.checkpoints()?, history.here());
    assert_eq!(
        Vec::from_iter(drawn.lines()),
        [
            "  ◉",
            "  │",
            "  │",
            "● │",
            "├─╯",
            "│",
            "●",
            "",
            ""
        ]
    );
    Ok(())
}

#[test]
fn a_file_with_its_history_shown_is_pictured() -> Result {
    let (mut editor, _) = at("picture")?;
    set(&mut editor, "first version", 1)?;
    set(&mut editor, "rows of the fan alone", 2)?;
    set(&mut editor, "less wobble", 3)?;
    does(&mut editor, "rows of the fan alone", "Label")?;
    enter(&mut editor, "Name of the label", "sent")?;
    click(&mut editor, "Go there")?;
    set(&mut editor, "a wider band", 4)?;
    shot(&mut simulator(editor.view()), &light(), "gui-history")?;
    Ok(())
}
