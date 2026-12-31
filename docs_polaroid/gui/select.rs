//! The selection: cards that are pressed, moved together, and what a command makes of them.

use std::time::Duration;

use iced::keyboard::key::Named;
use iced::keyboard::{self, Modifiers};
use iced::mouse::ScrollDelta;
use iced::{Event, Point, Vector};
use polaroid_gui::clipboard::Message as Clip;
use polaroid_gui::theme::tile;
use polaroid_gui::{Command, Editor, Lies, Message};
use polaroid_iced::theme::light;
use serde_json::{Value, json};

use crate::chain::seen;
use crate::form::laid_open;
use crate::gallery::checked;
use crate::iced_tests::kit::{drag, frame, now, shot, simulator};
use crate::tags::{enter, right};
use crate::{BAR, Result, SOUND, after, dragged, limit, opened, press, rows};

/// Returns a table `a`, a limit `b` of it and a limit `c` of that, in a row 200 apart.
fn file() -> Value {
    let lies = |nth: i64| json!({ "x": 20 + 200 * nth, "y": 20 });
    json!({ "nodes": [
        rows("a", lies(0)),
        limit("b", json!("a/frame"), lies(1)),
        limit("c", json!("b/frame"), lies(2)),
    ] })
}

/// Returns a point of the window on the plate of the tile at `nth` of the row.
fn on(nth: usize) -> (f32, f32) {
    (60.0 + 200.0 * nth as f32, 60.0 + BAR)
}

/// Returns what tells a window that Shift is held from now.
pub(crate) fn shift() -> [Event; 1] {
    [Event::Keyboard(
        keyboard::Event::ModifiersChanged(Modifiers::SHIFT),
    )]
}

/// Returns an editor of the row with the tiles at `picked` selected: each pressed with Shift.
fn picking(picked: &[usize]) -> Result<Editor> {
    let (mut editor, _) = opened(file())?;
    for &nth in picked {
        after(&mut editor, |simulator| {
            simulator.simulate(shift());
            drag(simulator, on(nth), &[], true);
            Ok(())
        })?;
    }
    Ok(editor)
}

/// Returns the ids of the selected cards of `editor`, in the order their nodes stand.
fn selected(editor: &Editor) -> Vec<&str> {
    editor
        .shown()
        .cards
        .iter()
        .filter(|(key, _)| {
            editor
                .selected()
                .contains(&Lies::Card(**key))
        })
        .map(|(_, card)| card.id.as_str())
        .collect()
}

/// Returns the id and the place of each card of `editor`.
fn lie(editor: &Editor) -> Vec<(&str, Point)> {
    editor
        .shown()
        .cards
        .values()
        .map(|card| {
            (
                card.id.as_str(),
                card.bounds
                    .position(),
            )
        })
        .collect()
}

/// Tells `editor` each of `commands`.
fn tell(
    editor: &mut Editor,
    commands: &[Command],
) {
    for command in commands {
        editor.update(Message::Command(*command));
    }
}

/// Returns whether a notch of the wheel at `at` in the window of `editor` tells another view.
fn zooms(
    editor: &Editor,
    at: (f32, f32),
) -> bool {
    let mut simulator = simulator(editor.view());
    simulator.point_at(Point::from(at));
    simulator.scroll(ScrollDelta::Lines { x: 0.0, y: 1.0 });
    let start = now();
    simulator.simulate([
        frame(start),
        frame(start + Duration::from_secs(1)),
    ]);
    simulator
        .into_messages()
        .any(|message| matches!(message, Message::View(_)))
}

#[test]
fn a_press_in_the_form_of_an_open_card_selects_the_card() -> Result {
    let args = json!({ "name": "row", "offset": 3 });
    let (mut editor, _) = laid_open("with_row_index", args)?;
    after(&mut editor, |simulator| {
        simulator.click("3")?;
        Ok(())
    })?;
    assert_eq!(selected(&editor), ["open"]);
    // the field takes the press, so Shift does not let the card go
    after(&mut editor, |simulator| {
        simulator.simulate(shift());
        simulator.click("3")?;
        Ok(())
    })?;
    assert_eq!(selected(&editor), ["open"]);
    Ok(())
}

#[test]
fn the_wheel_over_the_lines_of_an_open_card_is_the_cards_while_it_is_selected_and_the_canvass_else()
-> Result {
    let (mut editor, _) = laid_open("limit", json!({ "n": 2 }))?;
    let head = (SOUND.0 + 30.0, SOUND.1 + 30.0);
    // what the block says of itself is the first of the lines, which are all in view
    let line = seen(&editor, "Keeps the first `n` rows.")?;
    assert!(zooms(&editor, line));
    press(&mut editor, &[head]);
    assert!(!zooms(&editor, line));
    assert!(zooms(&editor, head));

    // a figure has the wheel also where none is drawn yet
    let (mut editor, _) = checked()?;
    press(&mut editor, &[head]);
    let figure = seen(
        &editor,
        "No figure yet: a Run gives the rows it is drawn of.",
    )?;
    assert!(!zooms(&editor, figure));
    Ok(())
}

#[test]
fn the_cards_pressed_with_shift_are_selected_and_go_along_with_one_of_them_that_is_dragged()
-> Result {
    let mut editor = picking(&[0, 1])?;
    assert_eq!(selected(&editor), ["a", "b"]);
    let (x, y) = on(0);
    dragged(&mut editor, (x, y), (x + 30.0, y + 40.0));
    let lie_now = [
        ("a", Point::new(50.0, 60.0)),
        ("b", Point::new(250.0, 60.0)),
        ("c", Point::new(420.0, 20.0)),
    ];
    assert_eq!(lie(&editor), lie_now);
    assert_eq!(selected(&editor), ["a", "b"]);
    // a card that is not selected goes alone
    let (x, y) = on(2);
    dragged(&mut editor, (x, y), (x, y + 100.0));
    assert_eq!(lie(&editor)[..2], lie_now[..2]);
    tell(&mut editor, &[Command::SelectAll]);
    assert_eq!(selected(&editor), ["a", "b", "c"]);
    Ok(())
}

#[test]
fn two_cards_at_the_very_same_place_are_two_cards() -> Result {
    let mut file = file();
    file["nodes"][2] = limit("c", json!("a/frame"), json!({ "x": 220, "y": 20 }));
    let (mut editor, _) = opened(file)?;
    // the wire of the one on top is let go at its input, and that of the other stays
    right(&mut editor, (220.0, 90.0 + BAR))?;
    let nodes = &editor
        .document()
        .nodes;
    let reads = serde_json::to_value([
        &nodes[1].inputs,
        &nodes[2].inputs,
    ])?;
    assert_eq!(reads, json!([["a/frame"], []]));
    let (x, y) = on(1);
    dragged(&mut editor, (x, y), (x, y + 200.0));
    let lie_now = [
        ("b", Point::new(220.0, 20.0)),
        ("c", Point::new(220.0, 220.0)),
    ];
    assert_eq!(lie(&editor)[1..], lie_now);
    // back at the one place, both are selected, and deleted
    tell(
        &mut editor,
        &[
            Command::Undo,
            Command::SelectAll,
        ],
    );
    assert_eq!(lie(&editor)[2], ("c", Point::new(220.0, 20.0)));
    assert_eq!(selected(&editor), ["a", "b", "c"]);
    tell(&mut editor, &[Command::Delete]);
    assert!(
        editor
            .shown()
            .cards
            .is_empty()
    );
    Ok(())
}

#[test]
fn group_leaves_one_card_of_a_new_group_selected_ungroup_its_nodes_and_delete_none() -> Result {
    let mut editor = picking(&[0, 1])?;
    assert!(!editor.takes(Command::Ungroup));
    tell(&mut editor, &[Command::Group]);
    assert_eq!(selected(&editor), ["group_1"]);
    assert_eq!(
        editor
            .document()
            .groups["group"]
            .nodes
            .len(),
        3
    );
    // what read a node of the group reads its card
    let after = editor.document();
    let reads = serde_json::to_value(&after.nodes[1].inputs)?;
    assert_eq!(reads, json!(["group_1/out_1"]));
    tell(&mut editor, &[Command::Ungroup]);
    assert_eq!(selected(&editor), ["a", "b"]);
    tell(&mut editor, &[Command::Delete]);
    let left: Vec<_> = lie(&editor)
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    assert_eq!(left, ["c"]);
    // with no card selected, no command of the selected is taken
    for command in [
        Command::Delete,
        Command::Group,
        Command::OpenClose,
        Command::Keep,
        Command::StopHere,
    ] {
        assert!(!editor.takes(command), "{command:?}");
    }
    Ok(())
}

#[test]
fn what_an_edit_brings_goes_a_step_on_while_its_corner_lies_on_that_of_a_card() -> Result {
    let mut editor = picking(&[1])?;
    editor.update(Message::Clipboard(Clip::Copy("10:00".to_owned(), false)));
    tell(&mut editor, &[Command::Paste, Command::Paste]);
    let pasted = lie(&editor);
    let ((_, first), (second, at)) = (pasted[3], pasted[4]);
    assert_eq!(at - first, Vector::new(tile::STEP, tile::STEP));
    // what came last is selected alone
    assert_eq!(selected(&editor), [second]);

    // `c` is put where `b` stood, and what comes out of the group goes on together
    let mut editor = picking(&[0, 1])?;
    tell(&mut editor, &[Command::Group]);
    dragged(&mut editor, on(2), on(1));
    editor.update(Message::Selected(Vec::new()));
    after(&mut editor, |window| {
        window.simulate(shift());
        drag(window, on(0), &[], true);
        Ok(())
    })?;
    tell(&mut editor, &[Command::Ungroup]);
    let lie_now = [
        ("a", Point::new(60.0, 60.0)),
        ("b", Point::new(260.0, 60.0)),
        ("c", Point::new(220.0, 20.0)),
    ];
    assert_eq!(lie(&editor), lie_now);
    Ok(())
}

#[test]
fn the_selected_cards_are_opened_kept_and_stopped_together_as_the_first_of_them_is_not() -> Result {
    let mut editor = picking(&[0, 1])?;
    // the first is kept and the second is not: both are let go, and then both are kept
    tell(&mut editor, &[Command::Keep]);
    tell(
        &mut editor,
        &[
            Command::OpenClose,
            Command::StopHere,
        ],
    );
    let cards = &editor.shown().cards;
    let stand: Vec<_> = cards
        .values()
        .map(|card| (card.is_open, card.is_stopped))
        .collect();
    assert_eq!(
        stand,
        [
            (true, true),
            (true, true),
            (false, false)
        ]
    );
    let kept = |editor: &Editor| {
        editor
            .document()
            .keep
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    };
    assert_eq!(kept(&editor), ["a/frame", "b/frame"]);
    tell(&mut editor, &[Command::Keep]);
    assert_eq!(kept(&editor), [""; 0]);
    Ok(())
}

#[test]
fn the_menu_lists_the_commands_of_the_selected_cards_last_with_their_shortcuts() -> Result {
    let mut editor = picking(&[0, 1])?;
    // on a selected card, under its plate: it has the menu as the background has it
    let (x, y) = on(1);
    right(&mut editor, (x, y + 65.0))?;
    let mut window = simulator(editor.view());
    // the last list, and the second line of it
    let group = [
        Named::ArrowUp,
        Named::ArrowRight,
        Named::ArrowDown,
    ];
    for key in group {
        window.tap_key(key);
    }
    shot(&mut window, &light(), "gui-selection")?;
    window.tap_key(Named::Enter);
    let told: Vec<Message> = window
        .into_messages()
        .collect();
    for message in told {
        editor.update(message);
    }
    assert_eq!(selected(&editor), ["group_1"]);
    Ok(())
}

#[test]
fn a_press_beside_what_lies_open_closes_it_and_does_nothing_else() -> Result {
    let mut editor = picking(&[0, 1])?;
    let beside = (600.0, 500.0);
    // the menu of the glass, a picker of tags, and the menu of the canvas
    press(&mut editor, &[(774.0, 574.0)]);
    press(&mut editor, &[beside]);
    assert_eq!(selected(&editor), ["a", "b"]);
    for at in [on(0), (100.0, 500.0)] {
        right(&mut editor, at)?;
        press(&mut editor, &[beside]);
        assert_eq!(selected(&editor), ["a", "b"]);
    }
    // each is closed, so the next press is the canvas' own
    press(&mut editor, &[beside]);
    assert!(selected(&editor).is_empty());
    Ok(())
}

#[test]
fn the_picker_stays_with_the_card_it_was_opened_for_and_closes_with_it() -> Result {
    let tags = |editor: &Editor| -> Vec<Value> {
        let nodes = &editor
            .document()
            .nodes;
        nodes
            .iter()
            .map(|node| node.ui["tags"].clone())
            .collect()
    };
    let mut editor = picking(&[0])?;
    right(&mut editor, on(1))?;
    editor.update(Message::Command(Command::Delete));
    enter(&mut editor, "hot");
    assert_eq!(tags(&editor), [json!(["hot"]), Value::Null]);
    let mut editor = picking(&[1])?;
    right(&mut editor, on(1))?;
    editor.update(Message::Command(Command::Delete));
    enter(&mut editor, "hot");
    assert_eq!(tags(&editor), [Value::Null, Value::Null]);
    Ok(())
}
