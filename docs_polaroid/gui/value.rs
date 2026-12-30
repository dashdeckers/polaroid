//! An open entry of the sidebar: the form of a value, and who uses the entry.

use polaroid_gui::sidebar::{self, List};
use polaroid_gui::{Command, Editor, Message};
use polaroid_iced::theme::{LIGHT, light};
use polaroid_work::Ask;
use serde_json::{Value, json};

use crate::chip::middle;
use crate::entry::{line, tell, used};
use crate::iced_tests::kit::{drag, is_alike, moved, shot, simulator};
use crate::mode::says;
use crate::sidebar::{listed, named};
use crate::{BAR, Result, after, opened};

/// Lays the entry `name` of `editor` open.
fn open(
    editor: &mut Editor,
    name: &str,
) {
    tell(editor, sidebar::Message::Toggle(name.into()));
}

/// Returns what the value `name` of the file of `editor` holds.
fn held(
    editor: &Editor,
    name: &str,
) -> Value {
    editor
        .document()
        .values[name]
        .clone()
}

#[test]
fn an_open_value_is_a_form_of_what_it_holds_and_what_is_typed_there_is_written() -> Result {
    // told by a worker, and its sidebar shown again, which the tests' opener hides
    let (mut editor, mut worker) = crate::opened(named())?;
    editor.update(Message::Command(Command::Names));
    assert!(!says(&editor, "used by nothing"));
    open(&mut editor, "most");
    assert!(says(&editor, "used by nothing"));
    let sized = sidebar::Message::Edit(List::Values.put(&"most".into(), Some(json!(46))));
    let asks = editor.update(Message::Sidebar(sized));
    crate::answered(&mut editor, &mut worker, asks);
    let asks = after(&mut editor, |simulator| {
        simulator.click("46")?;
        simulator.typewrite("1");
        Ok(())
    })?;
    // the digit went in where the press put the cursor
    assert!(
        [
            json!(146),
            json!(416),
            json!(461)
        ]
        .contains(&held(&editor, "most"))
    );
    assert!(matches!(asks.as_slice(), [Ask::Check { revision: 2, .. }]));
    // all that was put at the one place is one step of undo
    editor.update(Message::Command(Command::Undo));
    assert_eq!(held(&editor, "most"), json!(3));
    Ok(())
}

#[test]
fn a_new_value_holds_null_and_becomes_what_is_typed_into_it_as_json() -> Result {
    let mut editor = listed()?;
    tell(&mut editor, sidebar::Message::Add(List::Values));
    let under = (150.0, line(&editor, "value")? + 32.0);
    after(&mut editor, |simulator| {
        drag(simulator, under, &[], true);
        simulator.typewrite("7");
        Ok(())
    })?;
    assert_eq!(held(&editor, "value"), json!(7));
    Ok(())
}

#[test]
fn a_value_that_is_a_list_has_a_line_for_each_item() -> Result {
    let mut editor = listed()?;
    let sized = sidebar::Message::Edit(List::Values.put(&"most".into(), Some(json!([4, 5]))));
    tell(&mut editor, sized);
    open(&mut editor, "most");
    assert!(says(&editor, "4") && says(&editor, "5"));
    Ok(())
}

#[test]
fn an_open_entry_says_who_uses_it_each_once() -> Result {
    let mut editor = used()?;
    open(&mut editor, "wide");
    assert!(says(&editor, "used by twice"));
    open(&mut editor, "wide");
    open(&mut editor, "most");
    assert!(says(&editor, "used by nothing"));
    Ok(())
}

#[test]
fn a_use_inside_a_group_is_a_use_by_the_group() -> Result {
    let uses = |id: &str| {
        let args = json!({ "n": { "$value": "most" } });
        json!({ "id": id, "block": "limit", "args": args })
    };
    let mut file = crate::carry::file();
    file["nodes"][1]["block"] = json!("outer");
    file["nodes"][1]["args"] = json!({});
    file["groups"] = json!({
        "trim": { "nodes": [uses("kept"), uses("first")] },
        "outer": { "nodes": [{ "id": "inner", "block": "trim" }] },
    });
    let (mut editor, _) = opened(file)?;
    let most = middle(&editor, "most");
    after(&mut editor, |simulator| {
        moved(simulator, most);
        Ok(())
    })?;
    // a little outside the left edge of each open card: that of the group, and one beside it
    let drawn = shot(&mut simulator(editor.view()), &light(), "gui-group-users")?;
    let ringed = |x| is_alike(drawn.at(x, 120.0 + BAR), LIGHT.primary.color);
    assert_eq!([16.0, 406.0].map(ringed), [true, false]);
    open(&mut editor, "most");
    assert!(says(&editor, "used by trim"));
    Ok(())
}

#[test]
fn an_open_value_and_an_open_expression_are_pictured() -> Result {
    let mut editor = used()?;
    let table = json!({ "low": 1, "high": [2.5, 4], "on": true });
    tell(
        &mut editor,
        sidebar::Message::Edit(List::Values.put(&"least".into(), Some(table))),
    );
    open(&mut editor, "wide");
    open(&mut editor, "most");
    open(&mut editor, "least");
    shot(&mut simulator(editor.view()), &light(), "gui-values")?;
    Ok(())
}
