//! The sidebar: what the file names, in four lists, and a search over them.

use polaroid_core::Document;
use polaroid_gui::sidebar::List;
use polaroid_gui::{Command, Editor, Message};
use polaroid_iced::theme::{extent, light};
use serde_json::{Value, json};

use crate::iced_tests::kit::{shot, simulator};
use crate::mode::{click, says};
use crate::run::file;
use crate::{Result, document, press};

/// Returns a file that names two expressions, a function, two values and a group.
pub(crate) fn named() -> Value {
    let mut named = file();
    named["expressions"] = json!({
        "wide": { "Column": "n" },
        "scaled": { "Column": { "$arg": "column" } },
        "Wide open": { "Column": "m" },
    });
    named["values"] = json!({ "most": 3, "least": 1 });
    named["groups"] = json!({ "trim": { "nodes": [] } });
    named
}

/// Returns an editor on `named()` as a window opens with it, the sidebar shown.
pub(crate) fn listed() -> Result<Editor> {
    let (editor, _) = Editor::open(document(named())?, None, Vec::new());
    Ok(editor)
}

/// Returns the names `list` lists of the file `fields`.
fn names(
    fields: Value,
    list: List,
) -> Result<Vec<String>> {
    Ok(listed_in(&*document(fields)?, list))
}

/// Returns the names `list` lists of `document`.
pub(crate) fn listed_in(
    document: &Document,
    list: List,
) -> Vec<String> {
    list.names(document)
        .into_iter()
        .map(ToString::to_string)
        .collect()
}

/// Types `query` into the search of `editor`.
pub(crate) fn search(
    editor: &mut Editor,
    query: &str,
) {
    let typed = polaroid_gui::sidebar::Message::Search(query.to_owned());
    editor.update(Message::Sidebar(typed));
}

#[test]
fn the_sidebar_lists_what_the_file_names_in_four_lists_in_the_order_of_the_file() -> Result {
    assert_eq!(names(named(), List::Expressions)?, ["wide", "Wide open"]);
    assert_eq!(names(named(), List::Values)?, ["most", "least"]);
    assert_eq!(names(named(), List::Groups)?, ["trim"]);
    let editor = listed()?;
    for title in [
        "Expressions",
        "Functions",
        "Values",
        "Groups",
        "wide",
        "most",
        "trim",
    ] {
        assert!(says(&editor, title), "{title}");
    }
    Ok(())
}

#[test]
fn an_expression_with_a_hole_is_listed_as_a_function_and_not_as_an_expression() -> Result {
    assert_eq!(names(named(), List::Functions)?, ["scaled"]);
    Ok(())
}

#[test]
fn what_no_person_named_is_not_listed() -> Result {
    let mut named = named();
    named["ui"] = json!({ "unnamed": ["wide", "least"] });
    assert_eq!(names(named.clone(), List::Expressions)?, ["Wide open"]);
    assert_eq!(names(named, List::Values)?, ["most"]);
    Ok(())
}

#[test]
fn the_search_narrows_every_list_to_what_has_every_word_in_either_case() -> Result {
    let mut editor = listed()?;
    search(&mut editor, "OPEN wi");
    assert!(says(&editor, "Wide open"));
    for gone in [
        "wide", "scaled", "most", "trim",
    ] {
        assert!(!says(&editor, gone), "{gone}");
    }
    // the titles stay, and an empty search lists everything again
    assert!(says(&editor, "Values"));
    search(&mut editor, "");
    assert!(says(&editor, "trim"));
    Ok(())
}

#[test]
fn names_hides_the_sidebar_and_shows_it_again_and_the_canvas_has_its_room() -> Result {
    let mut editor = listed()?;
    let canvas = |editor: &Editor| -> Result<f32> {
        Ok(simulator(editor.view())
            .find("sound")?
            .bounds()
            .x)
    };
    let beside = canvas(&editor)?;
    assert_eq!(click(&mut editor, "Names")?, []);
    assert!(!says(&editor, "Expressions"));
    assert_eq!(beside - canvas(&editor)?, extent::XL + 1.0);
    editor.update(Message::Command(Command::Names));
    assert!(says(&editor, "Expressions"));
    Ok(())
}

#[test]
fn the_plus_of_a_list_stays_where_it_is_however_long_the_lists_grow() -> Result {
    let mut editor = listed()?;
    // the first plus is that of the expressions
    let plus = simulator(editor.view())
        .find("+")?
        .bounds()
        .center();
    let before = listed_in(editor.document(), List::Expressions).len();
    // each entry added lies open, so these are taller than the window
    for _ in 0..12 {
        press(&mut editor, &[(plus.x, plus.y)]);
    }
    let after = listed_in(editor.document(), List::Expressions).len();
    assert_eq!(after, before + 12);
    Ok(())
}

#[test]
fn another_file_keeps_the_sidebar_as_it_is_shown_or_hidden() -> Result {
    let mut editor = listed()?;
    editor.update(Message::Command(Command::Names));
    editor.update(Message::Command(Command::New));
    assert!(!says(&editor, "Expressions"));
    Ok(())
}

#[test]
fn a_file_with_its_names_listed_is_pictured() -> Result {
    let (mut editor, mut worker) = crate::opened(named())?;
    editor.update(Message::Command(Command::Names));
    let asks = editor.update(Message::Command(Command::Run));
    crate::answered(&mut editor, &mut worker, asks);
    shot(&mut simulator(editor.view()), &light(), "gui-sidebar")?;
    Ok(())
}
