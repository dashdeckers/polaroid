//! The files: New, Reset, Load and Save, and the title of the window.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use polaroid_core::Document;
use polaroid_gui::sidebar::Message::{Entered, Typed};
use polaroid_gui::{Command, Deed, Editor, Message, Mode, Status};
use polaroid_iced::View;
use polaroid_work::Ask;
use serde_json::{Value, json};

use crate::entry::tell;
use crate::iced_tests::kit::{focused, simulator};
use crate::mode::{click, says, take};
use crate::open::{is_whole, windowed};
use crate::run::{file, ran, table, written};
use crate::sidebar::named;
use crate::{Result, answered, document, dragged, limit, opened, questions, rows};

/// Returns a place for the file `name` of a test, in a folder of its own that is empty.
pub(crate) fn place(name: &str) -> Result<PathBuf> {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("gui-file-{name}"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder)?;
    Ok(folder.join("pipeline.json"))
}

/// Returns an editor on `file()` written in a folder for the test `name`, and where it is.
pub(crate) fn at(name: &str) -> Result<(Editor, PathBuf)> {
    let path = place(name)?;
    let document = document(file())?;
    document.save(&path)?;
    let (editor, _) = Editor::open(document, Some(path.clone()), Vec::new());
    Ok((editor, path))
}

/// Returns the title of the file at `path`, with `mark` after its name.
pub(crate) fn titled(
    path: &Path,
    mark: &str,
) -> Result<String> {
    let name = path
        .file_name()
        .ok_or("no name")?;
    let folder = path
        .parent()
        .ok_or("no folder")?;
    Ok(format!("{}{mark} — {}", name.display(), folder.display()))
}

#[test]
fn new_opens_an_empty_file_with_no_place_and_new_workers_are_asked_to_open_it() -> Result {
    let (mut editor, _) = opened(file())?;
    dragged(&mut editor, (600.0, 500.0), (570.0, 480.0));
    assert_ne!(editor.board(), View::default());
    let asks = click(&mut editor, "New")?;
    assert_eq!(editor.board(), View::default());
    let open = Ask::Open {
        file: None,
        allow: Vec::new(),
    };
    assert_eq!(asks.first(), Some(&open));
    assert!(matches!(
        asks[..],
        [
            _,
            Ask::Check { revision: 1, .. }
        ]
    ));
    assert_eq!(
        editor
            .shown()
            .cards
            .len(),
        0
    );
    assert_eq!(editor.title(), "untitled*");
    Ok(())
}

#[test]
fn a_node_with_no_place_is_given_one_as_its_file_is_opened_and_the_file_on_disk_stays_as_it_is()
-> Result {
    let path = place("placed")?;
    let fields = json!({ "nodes": [
        rows("a", json!({})),
        limit("b", json!("a/frame"), json!({ "tags": ["hot"] })),
    ] });
    document(fields)?.save(&path)?;
    let written = fs::read_to_string(&path)?;
    let read = Arc::new(Document::load(&path)?);
    let (mut editor, _) = Editor::open(read, Some(path.clone()), Vec::new());
    let uis = |document: &Document| -> Vec<Value> {
        document
            .nodes
            .iter()
            .map(|node| node.ui.clone())
            .collect()
    };
    let given = [
        json!({ "x": 20, "y": 20 }),
        json!({ "tags": ["hot"], "x": 272, "y": 20 }),
    ];
    assert_eq!(uis(editor.document()), given);
    assert!(
        !editor
            .title()
            .contains('*')
    );
    // there is no step to go back
    editor.update(Message::Command(Command::Undo));
    assert_eq!(uis(editor.document()), given);
    assert_eq!(fs::read_to_string(&path)?, written);
    // the first save after an edit writes the places
    let few = editor.shown().cards[1].put("/args/n", Some(json!(1)));
    editor.update(Message::Edit(few));
    editor.update(Message::Command(Command::Save));
    assert_eq!(uis(&Document::load(&path)?), given);
    Ok(())
}

#[test]
fn a_file_that_is_loaded_is_opened_in_place_of_the_one_shown() -> Result {
    let path = place("loaded")?;
    let one = json!({ "nodes": [crate::rows("alone", json!({}))] });
    document(one)?.save(&path)?;
    let (mut editor, _) = opened(file())?;
    take(&mut editor, 1);
    let asks = questions(editor.update(Message::Loaded(Some(path.clone()))));
    let open = Ask::Open {
        file: Some(path.clone()),
        allow: Vec::new(),
    };
    assert_eq!(asks.first(), Some(&open));
    assert_eq!(
        editor
            .shown()
            .cards
            .len(),
        1
    );
    assert_eq!(editor.title(), titled(&path, "")?);
    // no file was picked
    assert_eq!(editor.update(Message::Loaded(None)), []);
    assert_eq!(
        editor
            .shown()
            .cards
            .len(),
        1
    );
    Ok(())
}

#[test]
fn a_file_that_is_opened_gives_its_nodes_keys_that_no_card_of_the_file_before_it_has() -> Result {
    let path = place("keys")?;
    let file = json!({ "nodes": [crate::rows("alone", crate::laid().0)] });
    document(file.clone())?.save(&path)?;
    let ((before, _), (mut editor, _)) = (opened(file.clone())?, opened(file)?);
    let mut window = simulator(before.view());
    window.click("alone")?;
    assert_eq!(focused(&mut window), 1);
    editor.update(Message::Loaded(Some(path)));
    let mut window = window.rebuild(editor.view());
    window.find("alone")?;
    assert_eq!(focused(&mut window), 0);
    let mut keys = before
        .shown()
        .cards
        .keys();
    assert!(!keys.any(|key| {
        editor
            .shown()
            .cards
            .contains_key(key)
    }));
    Ok(())
}

#[test]
fn another_file_begins_a_log_of_its_own_and_reset_goes_on_with_the_same() -> Result {
    let (mut editor, path) = at("log")?;
    let begins = |editor: &mut Editor, message| {
        editor
            .update(message)
            .contains(&Deed::Begin)
    };
    take(&mut editor, 1);
    assert!(!begins(&mut editor, Message::Command(Command::Reset)));
    assert!(!begins(&mut editor, Message::Loaded(None)));
    assert!(begins(&mut editor, Message::Loaded(Some(path))));
    assert!(begins(&mut editor, Message::Command(Command::New)));
    // a step back brings the file before, in the session that goes on
    assert!(!begins(&mut editor, Message::Command(Command::Undo)));
    Ok(())
}

#[test]
fn a_file_that_does_not_read_is_said_and_what_is_open_stays() -> Result {
    let path = place("unread")?;
    fs::write(&path, "{ \"nodes\": [")?;
    let (mut editor, _) = opened(file())?;
    assert_eq!(editor.update(Message::Loaded(Some(path.clone()))), []);
    assert_eq!(
        editor
            .shown()
            .cards
            .len(),
        2
    );
    let why = "line 1, column 12: EOF while parsing a list";
    assert!(says(&editor, &format!("{}, {why}", path.display())));
    Ok(())
}

#[test]
fn save_takes_no_press_until_the_file_is_changed_and_writes_it_then() -> Result {
    let (mut editor, path) = at("saved")?;
    assert_eq!(editor.title(), titled(&path, "")?);
    click(&mut editor, "Save")?;
    assert_eq!(&Document::load(&path)?, &*document(file())?);

    take(&mut editor, 1);
    assert_eq!(editor.title(), titled(&path, "*")?);
    click(&mut editor, "Save")?;
    assert_eq!(editor.title(), titled(&path, "")?);
    assert_eq!(&Document::load(&path)?, &**editor.document());
    assert_ne!(&Document::load(&path)?, &*document(file())?);
    Ok(())
}

#[test]
fn a_file_that_cannot_be_written_says_why_and_stays_unsaved() -> Result {
    let (mut editor, path) = at("unwritten")?;
    take(&mut editor, 1);
    // a folder lies where the file was
    fs::remove_file(&path)?;
    fs::create_dir(&path)?;
    click(&mut editor, "Save")?;
    assert_eq!(editor.title(), titled(&path, "*")?);
    assert!(says(
        &editor,
        &format!("{}: Is a directory (os error 21)", path.display())
    ));
    Ok(())
}

#[test]
fn a_file_with_no_place_is_named_by_its_first_save_and_what_was_run_stays() -> Result {
    let path = place("named")?;
    let (mut editor, _) = opened(file())?;
    click(&mut editor, "New")?;
    assert!(!editor.is_named());
    // the program asks the system where, and nothing is written until it is told
    assert_eq!(click(&mut editor, "Save")?, []);
    assert_eq!(editor.update(Message::Named(None)), []);
    assert!(!editor.is_named());

    let asks = questions(editor.update(Message::Named(Some(path.clone()))));
    let open = Ask::Open {
        file: Some(path.clone()),
        allow: Vec::new(),
    };
    assert_eq!(asks.first(), Some(&open));
    assert!(matches!(asks[..], [_, Ask::Check { .. }]));
    assert_eq!(editor.title(), titled(&path, "")?);
    assert_eq!(&Document::load(&path)?, &**editor.document());

    let unsaved = "The Run did not finish: the file is not saved yet, so there is no directory to \
                   write into";
    let (mut editor, mut worker) = ran(written(json!(1)))?;
    assert!(says(&editor, unsaved));
    let asks = questions(editor.update(Message::Named(Some(place("kept")?))));
    answered(&mut editor, &mut worker, asks);
    assert!(!says(&editor, unsaved));
    let sound = editor
        .shown()
        .cards
        .values()
        .next();
    assert!(sound.is_some_and(|card| card.status == Status::Ran));
    assert!(
        table(&editor)?
            .rows
            .is_some()
    );
    // its writer was refused, and has a place now
    editor.update(Message::Mode(Mode::Delay));
    assert_eq!(editor.waits(), Some((Duration::from_secs(3), 0)));
    Ok(())
}

#[test]
fn the_title_of_the_window_says_the_folder_of_the_file_after_its_name() -> Result {
    let folders = Path::new(env!("CARGO_TARGET_TMPDIR"));
    for name in ["north", "south"] {
        let (editor, _) = at(name)?;
        let folder = folders.join(format!("gui-file-{name}"));
        assert_eq!(
            editor.title(),
            format!("pipeline.json — {}", folder.display())
        );
    }
    // a bare name starts where the program does
    let (editor, _) = Editor::open(document(file())?, Some("bare.json".into()), Vec::new());
    let here = std::env::current_dir()?;
    assert_eq!(editor.title(), format!("bare.json* — {}", here.display()));
    Ok(())
}

#[test]
fn a_first_save_that_fails_leaves_the_file_with_no_place() -> Result {
    let path = place("refused")?;
    let (mut editor, _) = opened(file())?;
    click(&mut editor, "New")?;
    let nowhere = path.with_file_name("nowhere/pipeline.json");
    assert_eq!(editor.update(Message::Named(Some(nowhere.clone()))), []);
    let why = "No such file or directory (os error 2)";
    assert!(says(&editor, &format!("{}: {why}", nowhere.display())));
    assert!(!editor.is_named());
    assert_eq!(editor.output(), None);
    assert_eq!(editor.title(), "untitled*");

    let asks = questions(editor.update(Message::Named(Some(path.clone()))));
    let open = Ask::Open {
        file: Some(path.clone()),
        allow: Vec::new(),
    };
    assert_eq!(asks.first(), Some(&open));
    assert_eq!(&Document::load(&path)?, &**editor.document());
    Ok(())
}

#[test]
fn a_file_that_is_not_there_yet_is_unsaved_until_save_writes_it() -> Result {
    let path = place("absent")?;
    let (mut editor, _) = Editor::open(document(file())?, Some(path.clone()), Vec::new());
    assert_eq!(editor.title(), titled(&path, "*")?);
    assert_eq!(click(&mut editor, "Save")?, []);
    assert_eq!(&Document::load(&path)?, &**editor.document());
    assert_eq!(editor.title(), titled(&path, "")?);
    Ok(())
}

#[test]
fn a_file_is_shown_with_all_its_cards_as_it_is_opened_and_fit_shows_them_again() -> Result {
    let far = |x| {
        json!({ "nodes": [
            rows("near", json!({ "x": 20, "y": 20 })),
            rows("far", json!({ "x": x, "y": 1500 })),
        ] })
    };
    let mut window = windowed("whole", far(3000))?;
    let whole = window
        .editor()
        .board();
    assert!(is_whole(&mut window));
    window.wheel(5.0);
    assert!(!is_whole(&mut window));
    window.command(Command::Fit);
    assert_eq!(
        window
            .editor()
            .board(),
        whole
    );

    let path = place("whole-loaded")?;
    document(far(-3000))?.save(&path)?;
    window.load(&path);
    assert!(
        window
            .editor()
            .board()
            != whole
            && is_whole(&mut window)
    );

    // an empty canvas stands at its corner, and stays there as the first cards come
    for command in [
        Command::SelectAll,
        Command::Copy,
        Command::New,
        Command::Paste,
    ] {
        window.command(command);
    }
    assert_eq!(
        window
            .editor()
            .board(),
        View::default()
    );
    assert_eq!(window.document()["nodes"][0]["ui"]["x"], 3060.0);
    Ok(())
}

#[test]
fn reset_opens_the_file_again_as_it_lies_on_disk_and_undo_brings_back_what_was_not_saved() -> Result
{
    let (mut editor, path) = at("reset")?;
    take(&mut editor, 1);
    dragged(&mut editor, (600.0, 500.0), (570.0, 480.0));
    let left = editor.board();
    let asks = click(&mut editor, "Reset")?;
    assert_eq!(editor.board(), left);
    let open = Ask::Open {
        file: Some(path.clone()),
        allow: Vec::new(),
    };
    assert_eq!(asks.first(), Some(&open));
    let taken = |editor: &Editor| {
        editor
            .document()
            .nodes[1]
            .args["n"]
            .clone()
    };
    assert_eq!(taken(&editor), 2);
    editor.update(Message::Command(Command::Undo));
    assert_eq!(taken(&editor), 1);
    assert_eq!(editor.title(), titled(&path, "*")?);
    editor.update(Message::Command(Command::Redo));
    assert_eq!(taken(&editor), 2);
    // a file with no place has none to go to
    click(&mut editor, "New")?;
    assert!(
        editor
            .title()
            .ends_with('*')
            && !editor.takes(Command::Reset)
    );
    Ok(())
}

#[test]
fn reset_takes_a_press_on_a_saved_file_too_and_reads_what_another_program_wrote() -> Result {
    let (mut editor, path) = at("outside")?;
    let other = document(json!({ "nodes": [crate::rows("alone", json!({ "x": 20, "y": 20 }))] }))?;
    other.save(&path)?;
    let asks = click(&mut editor, "Reset")?;
    let open = Ask::Open {
        file: Some(path.clone()),
        allow: Vec::new(),
    };
    assert_eq!(asks.first(), Some(&open));
    assert_eq!(editor.document(), &other);

    fs::remove_file(&path)?;
    assert_eq!(click(&mut editor, "Reset")?, []);
    let why = "No such file or directory (os error 2)";
    assert!(says(&editor, &format!("{}: {why}", path.display())));
    assert_eq!(editor.document(), &other);
    Ok(())
}

#[test]
fn another_file_starts_in_manual_and_keeps_what_else_is_the_windows_own() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    editor.update(Message::Mode(Mode::Delay));
    editor.update(Message::Wait(5));
    editor.update(Message::Command(Command::Scheme));
    click(&mut editor, "New")?;
    assert!(says(&editor, "Every 3.5s"));
    assert!(says(&editor, "Check") && !says(&editor, "Manual"));
    assert!(polaroid_iced::theme::Scheme::of(&editor.theme()).is_dark);
    // a file that is only looked at is not run
    let (_, path) = at("mode")?;
    editor.update(Message::Mode(Mode::Delay));
    let asks = questions(editor.update(Message::Loaded(Some(path))));
    answered(&mut editor, &mut worker, asks);
    assert_eq!(editor.waits(), None);
    // a name that is typed is none for the entry that the next file calls the same
    let path = place("typed")?;
    document(named())?.save(&path)?;
    tell(&mut editor, Typed("wide".into(), "broad".to_owned()));
    editor.update(Message::Loaded(Some(path)));
    tell(&mut editor, Entered("wide".into()));
    assert!(
        editor
            .document()
            .expressions
            .contains_key("wide")
    );
    Ok(())
}
