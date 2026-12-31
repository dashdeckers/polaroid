//! The entries of the sidebar: added, laid open, renamed, deleted, sorted and dragged.

use iced::keyboard::key::Named;
use polaroid_gui::carry::Message::Back;
use polaroid_gui::sidebar::{self, List};
use polaroid_gui::{Command, Editor, Message};
use polaroid_iced::theme::light;
use serde_json::{Value, json};

use crate::carry::{carried, lifted};
use crate::chain::seen;
use crate::iced_tests::kit::{left, moved, shot, simulator};
use crate::mode::{click, says};
use crate::sidebar::{listed, listed_in, named, search};
use crate::{Result, after, document, opened, press};

/// How far from the left of the window the grip, the arrow and the cross of a line are.
pub(crate) const GRIP: f32 = 24.0;
pub(crate) const ARROW: f32 = 52.0;
pub(crate) const CROSS: f32 = 296.0;

/// Returns how high the middle of the line of `name` is in the window of `editor`.
pub(crate) fn line(
    editor: &Editor,
    name: &str,
) -> Result<f32> {
    Ok(simulator(editor.view())
        .find(name)?
        .bounds()
        .center_y())
}

/// Tells `editor` what happened in its sidebar.
pub(crate) fn tell(
    editor: &mut Editor,
    message: sidebar::Message,
) {
    editor.update(Message::Sidebar(message));
}

/// Checks whether the name of `name` is in a field of `editor`, which takes a letter typed there.
fn is_open(
    editor: &mut Editor,
    name: &str,
) -> Result<bool> {
    after(editor, |simulator| {
        simulator.click(name)?;
        simulator.typewrite("x");
        Ok(())
    })?;
    let is_typed = !says(editor, name);
    tell(editor, sidebar::Message::Left);
    Ok(is_typed)
}

/// Drags the grip of the line of `name` onto the line of `onto`, the window drawn anew between.
fn carry(
    editor: &mut Editor,
    name: &str,
    onto: &str,
) -> Result {
    let (from, to) = (line(editor, name)?, line(editor, onto)?);
    carried(editor, (GRIP, from), (100.0, to))?;
    Ok(())
}

/// Returns an editor on `named()` with an expression more, which names `wide`.
pub(crate) fn used() -> Result<Editor> {
    let mut named = named();
    named["expressions"]["twice"] = json!({ "$expr": "wide" });
    let (editor, _) = Editor::open(document(named)?, None, Vec::new());
    Ok(editor)
}

#[test]
fn the_plus_of_a_list_adds_an_empty_entry_under_a_free_name_and_lays_it_open() -> Result {
    let mut editor = listed()?;
    tell(&mut editor, sidebar::Message::Add(List::Values));
    tell(&mut editor, sidebar::Message::Add(List::Values));
    let document = editor.document();
    assert_eq!(
        listed_in(document, List::Values),
        [
            "most", "least", "value", "value_2"
        ]
    );
    assert_eq!(document.values["value_2"], Value::Null);
    // laid open, its name is in a field: a letter typed there and Enter rename it
    after(&mut editor, |simulator| {
        simulator.click("value_2")?;
        simulator.typewrite("x");
        simulator.tap_key(Named::Enter);
        Ok(())
    })?;
    let values = listed_in(editor.document(), List::Values);
    assert!(
        values[3].contains('x') && values[3].len() == 8,
        "{values:?}"
    );
    Ok(())
}

#[test]
fn a_name_let_go_on_an_empty_entry_is_what_the_entry_refers_to() -> Result {
    let mut editor = listed()?;
    tell(&mut editor, sidebar::Message::Add(List::Expressions));
    let (wide, empty) = (line(&editor, "wide")?, seen(&editor, "pl.…")?);
    carried(&mut editor, (GRIP, wide), empty)?;
    let document = editor.document();
    assert_eq!(
        document.expressions["expression"],
        json!({ "$expr": "wide" })
    );
    assert_eq!(
        listed_in(document, List::Expressions),
        [
            "wide",
            "Wide open",
            "expression"
        ]
    );
    Ok(())
}

#[test]
fn the_functions_and_the_groups_have_no_plus() -> Result {
    let mut editor = listed()?;
    let before = editor
        .document()
        .clone();
    tell(&mut editor, sidebar::Message::Add(List::Functions));
    tell(&mut editor, sidebar::Message::Add(List::Groups));
    assert_eq!(editor.document(), &before);
    Ok(())
}

#[test]
fn the_arrow_of_an_entry_lays_it_open_and_closes_it_and_so_does_a_double_press_on_its_name()
-> Result {
    let mut editor = listed()?;
    let most = line(&editor, "most")?;
    assert!(!is_open(&mut editor, "most")?);
    press(&mut editor, &[(ARROW, most)]);
    assert!(is_open(&mut editor, "most")?);
    press(&mut editor, &[(ARROW, most)]);
    assert!(!is_open(&mut editor, "most")?);
    press(&mut editor, &[(150.0, most), (150.0, most)]);
    assert!(is_open(&mut editor, "most")?);
    Ok(())
}

#[test]
fn an_entry_laid_open_is_kept_in_the_file_so_a_rename_and_an_undo_leave_it_open() -> Result {
    let mut editor = used()?;
    let wide = line(&editor, "wide")?;
    press(&mut editor, &[(ARROW, wide)]);
    assert_eq!(editor.document().ui["open"], json!({ "wide": true }));
    after(&mut editor, |simulator| {
        simulator.click("wide")?;
        simulator.typewrite("x");
        simulator.tap_key(Named::Enter);
        Ok(())
    })?;
    let renamed = &listed_in(editor.document(), List::Expressions)[0];
    assert_ne!(renamed, "wide");
    assert_eq!(editor.document().ui["open"], json!({ renamed: true }));
    editor.update(Message::Command(Command::Undo));
    assert!(is_open(&mut editor, "wide")?);
    Ok(())
}

#[test]
fn a_name_typed_and_entered_renames_the_entry_wherever_it_is_used() -> Result {
    let mut editor = used()?;
    let typed = |text: &str| sidebar::Message::Typed("wide".into(), text.to_owned());
    tell(&mut editor, typed("broad"));
    assert!(
        editor
            .document()
            .expressions
            .contains_key("wide")
    );
    tell(&mut editor, sidebar::Message::Entered("wide".into()));
    let expressions = &editor
        .document()
        .expressions;
    assert_eq!(
        listed_in(editor.document(), List::Expressions),
        ["broad", "Wide open", "twice"]
    );
    assert_eq!(expressions["twice"], json!({ "$expr": "broad" }));
    Ok(())
}

#[test]
fn a_name_that_is_refused_stays_in_its_field_with_the_reason_at_the_foot_and_leaving_the_field_drops_it()
-> Result {
    let typed = |name: &str, text: &str| sidebar::Message::Typed(name.into(), text.to_owned());
    let entered = |name: &str| sidebar::Message::Entered(name.into());
    let mut editor = used()?;
    tell(&mut editor, sidebar::Message::Toggle("wide".into()));
    let before = editor
        .document()
        .clone();
    for (refused, why) in [
        ("", "a name is empty"),
        ("most", "two things are called `most`"),
        ("scaled", "two things are called `scaled`"),
        ("trim", "two things are called `trim`"),
    ] {
        tell(&mut editor, typed("wide", refused));
        tell(&mut editor, entered("wide"));
        assert_eq!(editor.document(), &before, "{refused}");
        assert!(says(&editor, why) && !says(&editor, "wide"), "{refused}");
        tell(&mut editor, sidebar::Message::Left);
        assert!(!says(&editor, why) && says(&editor, "wide"), "{refused}");
    }
    tell(&mut editor, typed("wide", "broad"));
    tell(&mut editor, sidebar::Message::Left);
    tell(&mut editor, entered("wide"));
    assert_eq!(editor.document(), &before);
    // the blocks are known here, and a group is called as none of them
    let (mut editor, _) = opened(named())?;
    editor.update(Message::Command(Command::Names));
    tell(&mut editor, typed("trim", "limit"));
    tell(&mut editor, entered("trim"));
    assert!(says(&editor, "the group `limit` has the name of a block"));
    assert_eq!(listed_in(editor.document(), List::Groups), ["trim"]);
    Ok(())
}

#[test]
fn the_cross_of_an_entry_deletes_it_and_undo_brings_it_back() -> Result {
    let mut editor = listed()?;
    let least = line(&editor, "least")?;
    press(&mut editor, &[(CROSS, least)]);
    assert_eq!(listed_in(editor.document(), List::Values), ["most"]);
    editor.update(Message::Command(Command::Undo));
    assert_eq!(
        listed_in(editor.document(), List::Values),
        ["most", "least"]
    );
    Ok(())
}

#[test]
fn a_list_is_in_the_order_of_the_file_or_by_name_which_the_file_keeps() -> Result {
    let mut editor = listed()?;
    tell(&mut editor, sidebar::Message::Add(List::Expressions));
    assert!(line(&editor, "expression")? > line(&editor, "Wide open")?);
    assert_eq!(click(&mut editor, "file")?, []);
    assert_eq!(
        editor.document().ui["sorted"],
        json!({ "expressions": true })
    );
    assert!(line(&editor, "expression")? < line(&editor, "wide")?);
    click(&mut editor, "a–z")?;
    assert_eq!(
        editor
            .document()
            .ui
            .pointer("/sorted/expressions"),
        None
    );
    assert!(line(&editor, "expression")? > line(&editor, "Wide open")?);
    Ok(())
}

#[test]
fn an_entry_dragged_by_its_grip_onto_another_line_takes_its_place_in_the_file() -> Result {
    let mut editor = listed()?;
    carry(&mut editor, "most", "least")?;
    assert_eq!(
        listed_in(editor.document(), List::Values),
        ["least", "most"]
    );
    carry(&mut editor, "most", "least")?;
    assert_eq!(
        listed_in(editor.document(), List::Values),
        ["most", "least"]
    );
    // onto a line of another list, or let go where it was, it stays
    carry(&mut editor, "most", "trim")?;
    carry(&mut editor, "least", "trim")?;
    carry(&mut editor, "most", "most")?;
    assert_eq!(
        listed_in(editor.document(), List::Values),
        ["most", "least"]
    );
    Ok(())
}

#[test]
fn an_entry_that_was_let_go_elsewhere_or_sent_back_moves_in_no_list() -> Result {
    let mut editor = listed()?;
    let (most, least) = (line(&editor, "most")?, line(&editor, "least")?);
    carried(&mut editor, (GRIP, most), (700.0, 500.0))?;
    press(&mut editor, &[(ARROW, least)]);
    assert_eq!(
        listed_in(editor.document(), List::Values),
        ["most", "least"]
    );
    lifted(&mut editor, (GRIP, most), (100.0, least))?;
    editor.update(Message::Carry(Back));
    after(&mut editor, |simulator| {
        moved(simulator, (100.0, least));
        simulator.simulate([left(false)]);
        Ok(())
    })?;
    assert_eq!(
        listed_in(editor.document(), List::Values),
        ["most", "least"]
    );
    Ok(())
}

#[test]
fn no_entry_is_dragged_in_a_list_by_name_or_while_something_is_searched() -> Result {
    let mut editor = listed()?;
    search(&mut editor, "s");
    carry(&mut editor, "most", "least")?;
    assert_eq!(
        listed_in(editor.document(), List::Values),
        ["most", "least"]
    );
    search(&mut editor, "");
    let sorted = json!({ "values": true });
    let mut named = named();
    named["ui"] = json!({ "sorted": sorted });
    let (mut editor, _) = Editor::open(document(named)?, None, Vec::new());
    carry(&mut editor, "most", "least")?;
    assert_eq!(
        listed_in(editor.document(), List::Values),
        ["most", "least"]
    );
    Ok(())
}

#[test]
fn an_entry_laid_open_and_one_whose_name_is_typed_anew_are_pictured() -> Result {
    let mut editor = listed()?;
    tell(&mut editor, sidebar::Message::Toggle("wide".into()));
    tell(&mut editor, sidebar::Message::Toggle("most".into()));
    tell(
        &mut editor,
        sidebar::Message::Typed("most".into(), "at most".to_owned()),
    );
    shot(&mut simulator(editor.view()), &light(), "gui-entries")?;
    Ok(())
}
