//! Copy, cut and paste: the clipboard of a person, its list in the sidebar, and its file.

use std::fs;
use std::path::{Path, PathBuf};

use iced::keyboard::Key;
use iced::keyboard::key::Named;
use iced::{Event, mouse};
use polaroid_core::Document;
use polaroid_edit::{Around, List, copied};
use polaroid_gui::clipboard::{Clipboard, Entry, FILE, LIMIT, Message as Clip};
use polaroid_gui::{Command, Deed, Editor, Lies, Message, sidebar};
use polaroid_iced::theme::light;
use serde_json::{Value, json};

use crate::chip::placed;
use crate::entry::CROSS;
use crate::iced_tests::kit::{drag, shot, simulator};
use crate::mode::{click, says};
use crate::open::{middle, windowed};
use crate::select::shift;
use crate::sidebar::search;
use crate::tags::right;
use crate::{BAR, Result, after, document, dragged, limit, opened, press, rows};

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
    let deeds = editor.update(Message::Clipboard(Clip::Copy(time.to_owned(), is_cut)));
    // the program writes what is held, and hands the copy to the system
    assert!(
        matches!(deeds.as_slice(), [Deed::Keep, Deed::Hand(_), ..]),
        "{deeds:?}"
    );
    Ok(())
}

/// Presses the right button on the text `on` in the window of `editor`.
fn right_on(
    editor: &mut Editor,
    on: &str,
) -> Result {
    after(editor, |window| {
        let position = window
            .find(on)?
            .bounds()
            .center();
        window.point_at(position);
        window.simulate([
            Event::Mouse(mouse::Event::CursorMoved { position }),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
        ]);
        Ok(())
    })?;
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
    assert_eq!(nodes(&editor), [json!(["b", null, 40, 40])]);
    Ok(())
}

#[test]
fn a_card_pasted_into_another_file_is_not_wired_to_the_card_there_of_the_id_it_read() -> Result {
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[1], "10:00", false)?;
    // `b` read the table `a`, and what is called `a` in the other file is a limit
    let other = json!({ "nodes": [limit("a", Value::Null, json!({ "x": 20, "y": 20 }))] });
    let path = folder("other").with_extension("json");
    document(other)?.save(&path)?;
    editor.update(Message::Loaded(Some(path)));
    editor.update(Message::Command(Command::Paste));
    assert_eq!(nodes(&editor)[1], json!(["b", null, 40, 40]));
    assert_eq!(editor.shown().wires, []);
    Ok(())
}

/// Returns a folder of its own, which is not there yet, for the clipboard of the test `name`.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("gui-clipboard-{name}"));
    let _ = fs::remove_dir_all(&folder);
    folder
}

#[test]
fn paste_adds_the_cards_that_were_copied_under_free_ids_wired_among_themselves_and_selects_them()
-> Result {
    let (mut editor, _) = opened(file())?;
    assert!(!editor.takes(Command::Copy) && !editor.takes(Command::Paste));
    copy(&mut editor, &[1, 2], "10:00", false)?;
    assert_eq!(entries(&editor), [["b", "c"]]);
    // the canvas is dragged 30 left and 20 up, and their top left lies a step in from its corner
    dragged(&mut editor, (600.0, 400.0), (570.0, 380.0));
    editor.update(Message::Command(Command::Paste));
    let pasted = [
        json!(["b_2", "a/frame", 70, 60]),
        json!(["c_2", "b_2/frame", 270, 60]),
    ];
    assert_eq!(nodes(&editor)[3..], pasted);
    let cards = &editor.shown().cards;
    let selected: Vec<_> = editor
        .selected()
        .iter()
        .filter_map(Lies::key)
        .map(|key| {
            cards[&key]
                .id
                .as_str()
        })
        .collect();
    assert_eq!(selected, ["b_2", "c_2"]);
    Ok(())
}

#[test]
fn cards_whose_file_gives_them_no_place_are_pasted_as_far_from_each_other_as_they_are_seen()
-> Result {
    let (mut editor, _) = opened(json!({ "nodes": [
        rows("a", json!({})),
        limit("b", json!("a/frame"), json!({})),
    ] }))?;
    editor.update(Message::Command(Command::SelectAll));
    editor.update(Message::Clipboard(Clip::Copy("10:00".to_owned(), false)));
    editor.update(Message::Command(Command::Paste));
    let lie: Vec<_> = editor
        .shown()
        .cards
        .values()
        .map(|card| {
            card.bounds
                .position()
        })
        .collect();
    assert_eq!(lie[3] - lie[2], lie[1] - lie[0]);
    // and where the canvas shows them, not in the first column of the file
    assert_ne!(lie[2].x, lie[0].x);
    assert!(nodes(&editor)[2][2].is_number());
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
fn a_cut_leaves_the_selected_chips_where_they_lie() -> Result {
    let (mut editor, _) = opened(placed())?;
    let lay = editor.document().ui["chips"].clone();
    editor.update(Message::Command(Command::SelectAll));
    editor.update(Message::Clipboard(Clip::Copy("10:00".to_owned(), true)));
    assert_eq!(nodes(&editor), [Value::Null; 0]);
    assert_eq!(editor.document().ui["chips"], lay);
    Ok(())
}

#[test]
fn paste_in_the_menu_adds_the_cards_where_the_menu_was_opened() -> Result {
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[1], "10:00", false)?;
    right(&mut editor, (300.0, 420.0 + BAR))?;
    after(&mut editor, |window| {
        shot(window, &light(), "gui-clipboard-menu")?;
        // the list above that of the selected card
        for key in [
            Named::ArrowUp,
            Named::ArrowUp,
            Named::ArrowRight,
            Named::Enter,
        ] {
            window.tap_key(key);
        }
        Ok(())
    })?;
    assert_eq!(nodes(&editor)[3], json!(["b_2", "a/frame", 300, 420]));
    Ok(())
}

#[test]
fn the_sidebar_lists_what_was_copied_newest_first_and_the_entry_pressed_is_pasted() -> Result {
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[0], "10:00", false)?;
    copy(&mut editor, &[2], "11:00", false)?;
    assert_eq!(entries(&editor), [["c"], ["a"]]);
    editor.update(Message::Command(Command::Names));
    after(&mut editor, |window| {
        shot(window, &light(), "gui-clipboard")?;
        window.click("10:00")?;
        Ok(())
    })?;
    editor.update(Message::Command(Command::Paste));
    // which is the table, and not the limit that was copied last
    assert_eq!(nodes(&editor)[3][0], "a_2");
    editor.update(Message::Clipboard(Clip::Remove(0)));
    assert_eq!(entries(&editor), [["a"]]);
    assert_eq!(
        editor
            .clipboard()
            .chosen,
        0
    );
    // a right press on the head takes nothing off
    right_on(&mut editor, "Clipboard")?;
    assert_eq!(entries(&editor), [["a"]]);
    let deeds = editor.update(Message::Clipboard(Clip::Remove(0)));
    assert_eq!(deeds, [Deed::Keep]);
    assert_eq!(entries(&editor), [[""; 0]; 0]);
    assert!(!editor.takes(Command::Paste));
    Ok(())
}

#[test]
fn the_copy_that_paste_adds_is_listed_whatever_is_searched_for() -> Result {
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[0], "10:00", false)?;
    editor.update(Message::Command(Command::Names));
    search(&mut editor, "nothing");
    assert!(says(&editor, "10:00"));
    editor.update(Message::Command(Command::Names));
    copy(&mut editor, &[2], "11:00", false)?;
    editor.update(Message::Command(Command::Names));
    assert!(says(&editor, "11:00") && !says(&editor, "10:00"));
    Ok(())
}

#[test]
fn the_clipboard_holds_the_newest_fifty_entries() -> Result {
    let mut clipboard = Clipboard::default();
    for nth in 0..=LIMIT {
        let time = nth.to_string();
        let file = document(json!({ "nodes": [rows(&time, Value::Null)] }))?;
        let fragment = copied(&file, &Around::default(), &List::File, &[0]);
        clipboard.add(Entry { time, fragment });
    }
    let times: Vec<&str> = clipboard
        .entries
        .iter()
        .map(|entry| entry.time.as_str())
        .collect();
    assert_eq!((times.len(), times[0], times[LIMIT - 1]), (50, "50", "1"));
    Ok(())
}

#[test]
fn an_entry_named_after_a_right_press_is_kept_as_a_group_of_the_file() -> Result {
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[1, 2], "10:00", false)?;
    editor.update(Message::Command(Command::Names));
    right_on(&mut editor, "10:00")?;
    let groups = |editor: &Editor| -> Vec<String> {
        editor
            .document()
            .groups
            .keys()
            .map(ToString::to_string)
            .collect()
    };
    let sidebar = |message| Message::Sidebar(message);
    // the name of a block is another's, and Enter keeps nothing under it
    editor.update(sidebar(sidebar::Message::Name("limit".to_owned())));
    editor.update(sidebar(sidebar::Message::Named));
    assert_eq!(groups(&editor), [""; 0]);
    editor.update(sidebar(sidebar::Message::Name("pair".to_owned())));
    editor.update(sidebar(sidebar::Message::Named));
    assert_eq!(groups(&editor), ["pair"]);
    // the nodes are wired as they were among themselves, and what they read and give are the ends
    let grouped: Vec<Value> = editor
        .document()
        .groups["pair"]
        .nodes
        .iter()
        .map(|node| json!([node.id, node.inputs]))
        .collect();
    assert_eq!(
        grouped,
        [
            json!(["in_1", []]),
            json!(["b", ["in_1/frame"]]),
            json!(["c", ["b/frame"]]),
            json!(["out_1", ["c/frame"]])
        ]
    );
    assert_eq!(entries(&editor), [["b", "c"]]);
    assert_eq!(nodes(&editor).len(), 3);
    Ok(())
}

#[test]
fn what_is_typed_after_a_right_press_on_an_entry_takes_the_place_of_the_name_proposed() -> Result {
    let mut window = windowed("kept-copy", file())?;
    window.command(Command::SelectAll);
    window.command(Command::Copy);
    let time = window
        .editor()
        .clipboard()
        .entries[0]
        .time
        .clone();
    let entry = middle(&mut window, &time, false)?;
    crate::open::right(&mut window, entry);
    window.typewrite("fft");
    window.key(Key::Named(Named::Enter), None);
    let document = window.document();
    let groups: Vec<_> = document["groups"]
        .as_object()
        .ok_or("the file has groups")?
        .keys()
        .collect();
    assert_eq!(groups, ["fft"]);
    Ok(())
}

#[test]
fn the_clipboard_is_written_to_a_file_of_the_user_directory_and_read_from_it_again() -> Result {
    let folder = folder("kept");
    assert_eq!(Clipboard::read(&folder)?, []);
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[1], "10:00", false)?;
    // an entry that is read again is of no file that is open, as after New
    click(&mut editor, "New")?;
    let clipboard = editor.clipboard();
    clipboard.write(&folder)?;
    assert_eq!(Clipboard::read(&folder)?, clipboard.entries);
    fs::write(folder.join(FILE), "no entries")?;
    let why = Clipboard::read(&folder).err();
    assert!(why.is_some_and(|why| why.contains("does not read")));
    Ok(())
}

#[test]
fn where_it_was_copied_a_card_reads_what_its_original_reads_until_another_file_is_opened() -> Result
{
    let last = |editor: &Editor| {
        let nodes = nodes(editor);
        (nodes.len(), nodes[3][0].clone(), nodes[3][1].clone())
    };
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[1], "10:00", false)?;
    let path = folder("home").with_extension("json");
    editor.update(Message::Named(Some(path.clone())));
    editor.update(Message::Command(Command::Paste));
    assert_eq!(last(&editor), (4, json!("b_2"), json!("a/frame")));
    // the same file read again is no other one
    editor.update(Message::Loaded(Some(path.clone())));
    editor.update(Message::Command(Command::Paste));
    assert_eq!(last(&editor), (4, json!("b_2"), json!("a/frame")));
    click(&mut editor, "New")?;
    editor.update(Message::Loaded(Some(path)));
    editor.update(Message::Command(Command::Paste));
    assert_eq!(last(&editor), (4, json!("b_2"), Value::Null));

    // a file that undo opens again is another one too
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[0, 1], "10:00", false)?;
    for command in [Command::New, Command::Paste] {
        editor.update(Message::Command(command));
    }
    editor.update(Message::Selected(vec![Lies::Card(
        editor
            .shown()
            .cards
            .keys()
            .copied()
            .nth(1)
            .ok_or("two cards were pasted")?,
    )]));
    editor.update(Message::Clipboard(Clip::Copy("11:00".to_owned(), false)));
    for command in [
        Command::Undo,
        Command::Undo,
        Command::Paste,
    ] {
        editor.update(Message::Command(command));
    }
    assert_eq!(last(&editor), (4, json!("b_2"), Value::Null));
    Ok(())
}

#[test]
fn the_name_proposed_for_an_entry_is_none_that_the_entry_brings() -> Result {
    let card = json!({ "id": "a", "block": "group", "ui": { "x": 20, "y": 20 } });
    let inner = json!({ "nodes": [rows("t", Value::Null)] });
    let (mut editor, _) = opened(json!({ "nodes": [card], "groups": { "group": inner } }))?;
    copy(&mut editor, &[0], "10:00", false)?;
    click(&mut editor, "New")?;
    editor.update(Message::Command(Command::Names));
    right_on(&mut editor, "10:00")?;
    after(&mut editor, |window| {
        window.click("group_2")?;
        window.tap_key(Named::Enter);
        Ok(())
    })?;
    let document = editor.document();
    let groups: Vec<&str> = document
        .groups
        .keys()
        .map(|name| name.as_str())
        .collect();
    assert_eq!(groups, ["group", "group_2"]);
    Ok(())
}

#[test]
fn an_entry_reads_its_first_three_ids_and_counts_the_rest() -> Result {
    let lies = |nth: usize| json!({ "x": 20 + 200 * nth, "y": 20 });
    let nodes: Vec<Value> = ["a", "b", "c", "d", "e"]
        .iter()
        .enumerate()
        .map(|(nth, id)| rows(id, lies(nth)))
        .collect();
    let (mut editor, _) = opened(json!({ "nodes": nodes }))?;
    copy(&mut editor, &[0, 1, 2], "10:00", false)?;
    editor.update(Message::Command(Command::SelectAll));
    editor.update(Message::Clipboard(Clip::Copy("11:00".to_owned(), false)));
    editor.update(Message::Command(Command::Names));
    assert!(says(&editor, "a, b, c"));
    assert!(says(&editor, "a, b, c + 2"));
    Ok(())
}

#[test]
fn what_is_copied_again_is_listed_once_as_the_newest() -> Result {
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[0], "10:00", false)?;
    copy(&mut editor, &[1], "11:00", false)?;
    copy(&mut editor, &[0], "12:00", false)?;
    assert_eq!(entries(&editor), [["a"], ["b"]]);
    assert_eq!(
        editor
            .clipboard()
            .entries[0]
            .time,
        "12:00"
    );
    Ok(())
}

#[test]
fn the_clipboard_is_folded_onto_the_entry_that_paste_adds() -> Result {
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[0], "10:00", false)?;
    copy(&mut editor, &[1], "11:00", false)?;
    editor.update(Message::Command(Command::Names));
    // the arrow ends the line of the head, over the crosses of the entries
    let head = simulator(editor.view())
        .find("Clipboard")?
        .bounds()
        .center();
    press(&mut editor, &[(CROSS, head.y)]);
    assert!(says(&editor, "11:00") && !says(&editor, "10:00"));
    press(&mut editor, &[(CROSS, head.y)]);
    assert!(says(&editor, "11:00") && says(&editor, "10:00"));
    Ok(())
}

#[test]
fn a_copy_is_handed_to_the_systems_clipboard_as_the_text_of_a_file_that_load_reads() -> Result {
    let (mut editor, _) = opened(file())?;
    copy(&mut editor, &[1], "10:00", false)?;
    let text = editor
        .clipboard()
        .text(editor.document())
        .ok_or("nothing was copied")?;
    let path = folder("text").with_extension("json");
    fs::write(&path, text)?;
    let file = Document::load(&path)?;
    assert_eq!(
        file.nodes[0]
            .id
            .as_str(),
        "b"
    );
    assert_eq!(
        file.polars,
        editor
            .document()
            .polars
    );
    Ok(())
}
