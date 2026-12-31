//! The demo of a release, `demo/fan_hall.json`, in a window: what a note says to press is pressed,
//! and what the note says comes of it is seen.

use std::fs;
use std::path::Path;

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use polaroid_edit::List;
use polaroid_gui::{Command, Message};
use serde_json::Value;

use super::Result;
use super::window::Window;

/// The demo, as the tests find it from the directory of the crate.
const DEMO: &str = "../demo/fan_hall.json";

/// Returns what the note `id` of the demo says, as its Typst.
fn said(id: &str) -> Result<String> {
    let demo: Value = serde_json::from_str(&fs::read_to_string(DEMO)?)?;
    let note = demo
        .get("nodes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|node| {
            node.get("id")
                .and_then(Value::as_str)
                == Some(id)
        })
        .ok_or("the demo has this note")?;
    let said = note
        .pointer("/args/typst")
        .and_then(Value::as_str)
        .ok_or("a note says something")?;
    Ok(said.to_owned())
}

/// Returns the demo in a window, opened by a person with no directory of their own: the plugin
/// `utils` is not found, which the notes played here do not need.
fn demo() -> Window {
    Window::open(
        Path::new(DEMO),
        Err("no user".to_owned()),
        Path::new(env!("CARGO_TARGET_TMPDIR")),
    )
}

#[test]
fn in_the_demo_f1_turns_help_on_as_the_welcome_says() -> Result {
    assert!(said("welcome")?.contains("`F1` turns Help on"));
    let mut window = demo();
    assert!(
        !window
            .editor()
            .is_on(Command::Help)
    );
    window.key(Key::Named(Named::F1), None);
    assert!(
        window
            .editor()
            .is_on(Command::Help)
    );
    Ok(())
}

#[test]
fn in_the_demo_a_double_press_on_raw_leads_inside_and_alt_with_the_arrow_up_leads_out_as_note_3_says()
-> Result {
    let note = said("step_3")?;
    assert!(note.contains("A double press on `raw` shows the nodes inside"));
    assert!(note.contains("`Alt+ArrowUp` leads out again"));
    let mut window = demo();
    let raw = window
        .editor()
        .shown()
        .cards
        .values()
        .find(|card| card.id.to_string() == "raw")
        .ok_or("the demo has a card of `raw`")?
        .bounds;
    let raw = window
        .onto(raw)
        .center();
    window.double_click(raw);
    assert_ne!(
        window
            .editor()
            .shown()
            .list,
        List::File
    );
    window.hold(Modifiers::ALT);
    window.key(Key::Named(Named::ArrowUp), None);
    window.hold(Modifiers::default());
    assert_eq!(
        window
            .editor()
            .shown()
            .list,
        List::File
    );
    Ok(())
}

#[test]
fn in_the_demo_names_hides_the_sidebar_and_shows_it_again_as_note_2_says() -> Result {
    let note = said("step_2")?;
    assert!(note.contains("*Names* (`Ctrl+B`) hides the sidebar and shows it again"));
    let mut window = demo();
    window.hold(Modifiers::COMMAND);
    for is_shown in [false, true] {
        window.key(Key::Character("b".into()), None);
        assert_eq!(
            window
                .editor()
                .is_on(Command::Names),
            is_shown
        );
    }
    Ok(())
}

#[test]
fn ctrl_enter_runs_the_demo_as_its_first_note_says() -> Result {
    assert!(said("step_1")?.contains("`Ctrl+Enter`"));
    let mut window = demo();
    window.hold(Modifiers::COMMAND);
    window.key(Key::Named(Named::Enter), None);
    let run = format!("{:?}", Message::Command(Command::Run));
    assert!(
        window
            .told()
            .contains(&run)
    );
    Ok(())
}
