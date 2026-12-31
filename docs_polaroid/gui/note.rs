//! A note: its Typst set as a sheet where it lies closed, and a card with its form laid open.

use iced::advanced::widget::operation::focusable::focus;
use iced::keyboard::key::Named;
use iced::{Color, Size};
use polaroid_gui::sheet::{PAD, markup, set};
use polaroid_gui::tags::PALETTE;
use polaroid_gui::{Card, Command, Deed, Editor, Message, Status};
use polaroid_iced::View;
use polaroid_iced::theme::{LIGHT, light, spacing};
use polaroid_work::Worker;
use serde_json::{Value, json};

use crate::iced_tests::kit::{is_alike, shot, simulator};
use crate::tags::right;
use crate::{Result, SOUND, after, answered, at_sound, document, opened, press, questions};

/// Returns a file of one note of `typst`, 300 points wide.
fn file(typst: &str) -> Value {
    let args = json!({ "typst": typst, "width": 300 });
    let ui = at_sound(json!({}));
    json!({ "nodes": [{ "id": "why", "block": "note", "inputs": [], "args": args, "ui": ui }] })
}

/// Returns the editor of a note of `typst` once a worker answered, and what opening it returned.
fn open(typst: &str) -> Result<(Editor, Vec<Deed>)> {
    let (mut editor, deeds) = Editor::open(document(file(typst))?, None, Vec::new());
    // with the sidebar hidden and the canvas at its corner, as `opened` has them
    editor.update(Message::Command(Command::Names));
    editor.update(Message::View(View::default()));
    let mut worker = Worker::new(polaroid_builtins::blocks(), Err("no user".to_owned()));
    answered(&mut editor, &mut worker, questions(deeds.clone()));
    Ok((editor, deeds))
}

/// Sets each sheet that `deeds` ask for, as the program does on a thread: returns how many.
fn sheets(
    editor: &mut Editor,
    deeds: Vec<Deed>,
) -> usize {
    let sets = deeds
        .into_iter()
        .filter_map(|deed| match deed {
            Deed::Set(markup) => Some(markup),
            _ => None,
        });
    sets.map(|markup| {
        let sheet = set(&markup);
        editor.update(Message::Sheet(markup, sheet))
    })
    .count()
}

/// Returns the card of the note of `editor`.
fn note(editor: &Editor) -> Result<&Card> {
    let cards = &editor.shown().cards;
    Ok(cards
        .values()
        .next()
        .ok_or("the file has a note")?)
}

#[test]
fn a_note_is_added_laid_open_with_the_focus_in_its_text() -> Result {
    let (mut editor, _) = opened(json!({ "nodes": [] }))?;
    right(&mut editor, (100.0, 100.0))?;
    let mut window = simulator(editor.view());
    // the fifth list of the menu, and its one line
    for key in [Named::ArrowDown; 5] {
        window.tap_key(key);
    }
    window.tap_key(Named::ArrowRight);
    window.tap_key(Named::Enter);
    let told: Vec<Message> = window
        .into_messages()
        .collect();
    let mut focused = None;
    for message in told {
        let asked = editor
            .update(message)
            .into_iter()
            .find_map(|deed| match deed {
                Deed::Focus(id) => Some(id),
                _ => None,
            });
        focused = asked.or(focused);
    }
    assert!(note(&editor)?.is_open);
    let field = focused.ok_or("a field is to have the focus")?;
    after(&mut editor, |window| {
        window.operate(&mut focus::<()>(field));
        window.typewrite("task list");
        Ok(())
    })?;
    let node = &editor
        .document()
        .nodes[0];
    assert_eq!(node.args, json!({ "typst": "task list" }));
    Ok(())
}

#[test]
fn a_note_that_lies_closed_is_its_typst_set_once_as_a_sheet_as_tall_as_that_makes_it() -> Result {
    let typst = "= Why\nThese rows are *made up*, and `n` counts them.\n- one\n- two";
    let (mut editor, deeds) = open(typst)?;
    let sheet = |editor: &Editor| {
        Ok::<_, Box<dyn std::error::Error>>(
            note(editor)?
                .sheet
                .clone(),
        )
    };
    let unset = sheet(&editor)?.ok_or("a note that lies closed is a sheet")?;
    assert_eq!((unset.width, &unset.set), (300.0, &None));
    assert!(
        unset
            .markup
            .ends_with(typst)
    );
    assert_eq!(sheets(&mut editor, deeds), 1);
    // it is set once, however much the editor is told meanwhile
    let deeds = editor.update(Message::Loaded(None));
    assert_eq!(sheets(&mut editor, deeds), 0);
    let tall = match sheet(&editor)?.and_then(|sheet| sheet.set) {
        Some(Ok(picture)) => picture.tall(),
        other => return Err(format!("the sheet is not set: {other:?}").into()),
    };
    let size = Size::new(300.0 + 2.0 * PAD, 300.0 * tall + 2.0 * PAD);
    assert_eq!(
        note(&editor)?
            .bounds
            .size(),
        size
    );
    after(&mut editor, |window| {
        shot(window, &light(), "gui-note")?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn a_word_too_long_for_a_line_of_a_note_is_broken_where_the_line_ends() -> Result {
    let tall = |typst: &str| set(&markup(typst, 300.0, &LIGHT)).map(|picture| picture.tall());
    let line = tall("documentation")?;
    let name = "vibration_measurements_of_the_left_bearing_of_fan_17.parquet";
    // as a word, as code, and as an item of a list
    for typst in [
        name.to_owned(),
        format!("`{name}`"),
        format!("- {name}"),
    ] {
        assert!(tall(&typst)? > 1.3 * line, "{typst}");
    }
    // a word wider than half the note, so each of the three has a line of its own
    let fits = "vibration_measurements ".repeat(3);
    assert!(tall(&fits)? > 2.5 * line);
    Ok(())
}

#[test]
fn a_note_whose_typst_is_refused_is_faulty_and_says_the_line_and_the_column() -> Result {
    let (mut editor, deeds) = open("Some words.\nand #nope( more")?;
    sheets(&mut editor, deeds);
    let why = "line 2, column 10: unclosed delimiter";
    let card = note(&editor)?;
    assert_eq!(
        (
            card.status,
            card.wrong
                .as_deref()
        ),
        (Status::Faulty, Some(why))
    );
    let open = card.set("/ui/open", true);
    editor.update(Message::Edit(open));
    // laid open, it says so under the field of its text
    after(&mut editor, |window| {
        let field = window
            .find("typst")?
            .bounds();
        assert!(
            window
                .find(why)?
                .bounds()
                .y
                > field.y
        );
        Ok(())
    })?;
    Ok(())
}

#[test]
fn a_note_that_lies_closed_is_tagged_at_a_right_press_on_its_sheet_and_shows_a_dot_for_each_tag()
-> Result {
    let (mut editor, deeds) = open("Some words.")?;
    sheets(&mut editor, deeds);
    right(&mut editor, (SOUND.0 + 40.0, SOUND.1 + 30.0))?;
    after(&mut editor, |window| {
        window.click("new tag")?;
        window.typewrite("hot");
        window.tap_key(Named::Enter);
        Ok(())
    })?;
    press(&mut editor, &[(600.0, 500.0)]);
    let node = &editor
        .document()
        .nodes[0];
    assert_eq!(node.ui["tags"], json!(["hot"]));
    let size = note(&editor)?
        .bounds
        .size();
    // the middle of a dot 8 points wide
    let inset = spacing::XS + 4.0;
    after(&mut editor, |window| {
        let drawn = shot(window, &light(), "gui-note-tagged")?;
        let dot = drawn.at(SOUND.0 + size.width - inset, SOUND.1 + size.height - inset);
        assert!(is_alike(dot, Color::from_packed_rgb8(PALETTE[0])));
        Ok(())
    })?;
    Ok(())
}

#[test]
fn a_note_laid_open_is_a_card_with_its_form_and_closed_again_the_sheet_that_was_set() -> Result {
    let (mut editor, deeds) = open("Some words.")?;
    sheets(&mut editor, deeds);
    let open = note(&editor)?.set("/ui/open", true);
    let opened = editor.update(Message::Edit(open));
    let card = note(&editor)?;
    assert!(card.is_open);
    after(&mut editor, |window| {
        window.find("typst")?;
        Ok(())
    })?;
    // its sheet is held while it lies open, so closed it is not set again
    assert_eq!(sheets(&mut editor, opened), 0);
    let close = note(&editor)?.set("/ui/open", false);
    let closed = editor.update(Message::Edit(close));
    assert_eq!(sheets(&mut editor, closed), 0);
    Ok(())
}

#[test]
fn a_note_that_a_step_back_brings_with_its_file_is_set_again() -> Result {
    let (mut editor, deeds) = open("Some words.")?;
    sheets(&mut editor, deeds);
    editor.update(Message::Command(Command::New));
    let deeds = editor.update(Message::Command(Command::Undo));
    assert_eq!(sheets(&mut editor, deeds), 1);
    assert!(matches!(
        note(&editor)?
            .sheet
            .as_ref()
            .map(|sheet| &sheet.set),
        Some(Some(Ok(_)))
    ));
    Ok(())
}

#[test]
fn a_sheet_is_set_again_in_the_colours_of_the_other_scheme() -> Result {
    let (mut editor, deeds) = open("Some words.")?;
    sheets(&mut editor, deeds);
    let light = note(&editor)?
        .sheet
        .clone();
    let deeds = editor.update(Message::Command(Command::Scheme));
    let dark = note(&editor)?
        .sheet
        .clone();
    assert!(light.map(|sheet| sheet.markup) != dark.map(|sheet| sheet.markup));
    assert_eq!(sheets(&mut editor, deeds), 1);
    Ok(())
}

#[test]
fn a_note_loads_no_file_and_says_so() -> Result {
    let set = set(&markup("#image(\"plot.png\")", 300.0, &LIGHT));
    let wrong = set
        .err()
        .ok_or("the note is refused")?;
    assert!(
        wrong.ends_with("failed to load file (a text loads no files)"),
        "{wrong}"
    );
    Ok(())
}
