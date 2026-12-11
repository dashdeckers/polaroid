//! Copy, cut and paste: the clipboard of a person, its list in the sidebar, and its file.

use std::fs;
use std::path::{Path, PathBuf};

use iced::keyboard::key::Named;
use iced::{Event, mouse};
use polaroid_gui::clipboard::{Clipboard, Entry, FILE, Message as Clip};
use polaroid_gui::{Command, Editor, Message, sidebar};
use polaroid_iced::theme::light;
use serde_json::{Value, json};

use crate::iced_tests::kit::{drag, shot};
use crate::mode::click;
use crate::select::shift;
use crate::tags::right;
use crate::{BAR, Result, after, limit, opened, rows};

/// Returns a table `a`, a limit `b` of it and a limit `c` of that, in a row 200 apart.
fn file() -> Value {
    let lies = |nth: i64| json!({ "x": 20 + 200 * nth, "y": 20 });
    json!({ "nodes": [
        rows("a", lies(0)),
        limit("b", json!("a/frame"), lies(1)),
        limit("c", json!("b/frame"), lies(2)),
    ] })
}

/// Selects the cards at each `nth` of the row of `editor`, and copies or cuts them while the
/// clock reads `time`.
fn copy(
    editor: &mut Editor,
    nth: &[usize],
    time: &str,
    is_cut: bool,
) -> Result {
    editor.update(Message::Selected(Vec::new()));
    // the window is told of each press before the next, which adds to what is selected
    for nth in nth {
        after(editor, |window| {
            window.simulate(shift());
            drag(window, (60.0 + 200.0 * *nth as f32, 80.0 + BAR), &[], true);
            Ok(())
        })?;
    }
    editor.update(Message::Clipboard(Clip::Copy(time.to_owned(), is_cut)));
    Ok(())
}

/// Returns each node of `editor` as its id, what its first input reads, and where it lies.
fn nodes(editor: &Editor) -> Vec<Value> {
    editor
        .document()
        .nodes
        .iter()
        .map(|node| {
            json!([
                node.id,
                node.inputs.first(),
                node.ui["x"],
                node.ui["y"]
            ])
        })
        .collect()
}

/// Returns the ids of the nodes of each entry of the clipboard of `editor`, the newest first.
fn entries(editor: &Editor) -> Vec<Vec<String>> {
    let ids = |entry: &Entry| {
        entry
            .fragment
            .nodes
            .iter()
            .map(|node| node.id.to_string())
            .collect()
    };
    editor
        .clipboard()
        .entries
        .iter()
        .map(ids)
        .collect()
}

#[test]
fn what_was_copied_in_one_file_is_pasted_into_another() -> Result {
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[1], "10:00", false)?;
    click(&mut editor, "New")?;
    assert_eq!(entries(&editor), [["b"]]);
    editor.update(Message::Command(Command::Paste));
    assert_eq!(nodes(&editor), [json!(["b", null, 40.0, 40.0])]);
    Ok(())
}

/// Returns a folder of its own, which is not there yet, for the clipboard of the test `name`.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("gui-clipboard-{name}"));
    let _ = fs::remove_dir_all(&folder);
    folder
}

#[test]
fn paste_adds_the_cards_that_were_copied_under_free_ids_wired_as_they_were_and_selects_them()
-> Result {
    let (mut editor, _) = opened(file())?;
    assert!(!editor.takes(Command::Copy) && !editor.takes(Command::Paste));
    copy(&mut editor, &[1, 2], "10:00", false)?;
    assert_eq!(entries(&editor), [["b", "c"]]);
    editor.update(Message::Command(Command::Paste));
    // their top left lies a step in from the corner of what the canvas shows
    let pasted = [
        json!([
            "limit_1", "a/frame", 40.0, 40.0
        ]),
        json!([
            "limit_2",
            "limit_1/frame",
            240.0,
            40.0
        ]),
    ];
    assert_eq!(nodes(&editor)[3..], pasted);
    let cards = &editor.shown().cards;
    let selected: Vec<_> = editor
        .selected()
        .iter()
        .map(|key| {
            cards[key]
                .id
                .as_str()
        })
        .collect();
    assert_eq!(selected, ["limit_1", "limit_2"]);
    Ok(())
}

#[test]
fn a_cut_takes_the_cards_off_the_canvas_and_onto_the_clipboard() -> Result {
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[2], "10:00", true)?;
    assert_eq!(entries(&editor), [["c"]]);
    assert_eq!(nodes(&editor).len(), 2);
    Ok(())
}

#[test]
fn paste_in_the_menu_adds_the_cards_where_the_menu_was_opened() -> Result {
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[1], "10:00", false)?;
    right(&mut editor, (300.0, 420.0 + BAR))?;
    after(&mut editor, |window| {
        shot(window, &light(), "gui-clipboard-menu")?;
        for key in [
            Named::ArrowDown,
            Named::ArrowRight,
            Named::Enter,
        ] {
            window.tap_key(key);
        }
        Ok(())
    })?;
    assert_eq!(
        nodes(&editor)[3],
        json!([
            "limit_1", "a/frame", 300.0, 420.0
        ])
    );
    Ok(())
}

#[test]
fn the_sidebar_lists_what_was_copied_newest_first_and_the_entry_pressed_is_pasted() -> Result {
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[1], "10:00", false)?;
    copy(&mut editor, &[2], "11:00", false)?;
    assert_eq!(entries(&editor), [["c"], ["b"]]);
    editor.update(Message::Command(Command::Names));
    after(&mut editor, |window| {
        shot(window, &light(), "gui-clipboard")?;
        window.click("10:00")?;
        Ok(())
    })?;
    editor.update(Message::Command(Command::Paste));
    // which is the limit of the table, and not the limit of that
    assert_eq!(nodes(&editor)[3][1], "a/frame");
    // the cross of an entry takes it off, and a right press on the head of the list all
    let clip = |clip| Message::Sidebar(sidebar::Message::Clip(clip));
    editor.update(clip(Clip::Remove(0)));
    assert_eq!(entries(&editor), [["b"]]);
    assert_eq!(
        editor
            .clipboard()
            .chosen,
        0
    );
    after(&mut editor, |window| {
        let position = window
            .find("Clipboard")?
            .bounds()
            .center();
        window.point_at(position);
        window.simulate([
            Event::Mouse(mouse::Event::CursorMoved { position }),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
        ]);
        Ok(())
    })?;
    assert_eq!(entries(&editor), [[""; 0]; 0]);
    assert!(!editor.takes(Command::Paste));
    Ok(())
}

#[test]
fn the_clipboard_is_written_to_a_file_of_the_user_directory_and_read_from_it_again() -> Result {
    let folder = folder("kept");
    assert_eq!(Clipboard::read(&folder)?, []);
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[1], "10:00", false)?;
    let clipboard = editor.clipboard();
    clipboard.write(&folder)?;
    assert_eq!(Clipboard::read(&folder)?, clipboard.entries);
    // what the system's clipboard is given is the entry as the text of a file
    let text: Value = serde_json::from_str(
        &clipboard
            .text()
            .ok_or("nothing was copied")?,
    )?;
    assert_eq!(text["nodes"][0]["id"], "b");
    fs::write(folder.join(FILE), "no entries")?;
    let why = Clipboard::read(&folder).err();
    assert!(why.is_some_and(|why| why.contains("does not read")));
    Ok(())
}
