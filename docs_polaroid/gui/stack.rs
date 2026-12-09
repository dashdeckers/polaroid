//! Stacks: cards of one block and args at the very same place, drawn and edited as one.

use std::time::Duration;

use polaroid_gui::{Command, Editor, Message};
use polaroid_iced::theme::light;
use serde_json::{Value, json};

use crate::iced_tests::kit::{drag, frame, left, now, shot};
use crate::select::shift;
use crate::{BAR, Result, after, dragged, limit, opened, rows};

/// Returns where the tile at `nth` of a row lies, 200 apart.
fn lies(nth: i64) -> Value {
    json!({ "x": 20 + 200 * nth, "y": 20 })
}

/// Returns a point of the window on the plate of the tile at `nth` of the row, under where the
/// badge of a stack is.
fn on(nth: usize) -> (f32, f32) {
    (60.0 + 200.0 * nth as f32, 80.0 + BAR)
}

/// Returns a table `a` and two limits of it of one kind, `b` at 1 of the row and `c` at `nth`.
fn file(nth: i64) -> Value {
    json!({ "nodes": [
        rows("a", lies(0)),
        limit("b", json!("a/frame"), lies(1)),
        limit("c", json!("a/frame"), lies(nth)),
    ] })
}

/// Returns the stacks of `editor`, each as the ids of its cards from the one on top on.
fn stacks(editor: &Editor) -> Vec<Vec<&str>> {
    let shown = editor.shown();
    let ids = |stack: &Vec<_>| {
        stack
            .iter()
            .map(|key| {
                shown.cards[key]
                    .id
                    .as_str()
            })
            .collect()
    };
    shown
        .stacks
        .values()
        .map(ids)
        .collect()
}

/// Returns what the `ui` of each node of `editor` says at `key`.
fn ui<'a>(
    editor: &'a Editor,
    key: &str,
) -> Vec<&'a Value> {
    editor
        .document()
        .nodes
        .iter()
        .map(|node| &node.ui[key])
        .collect()
}

/// Drags the tile at `from` of the row onto the one at `to`, rests it there, and lets it go.
fn rest(
    editor: &mut Editor,
    from: usize,
    to: usize,
) -> Result {
    after(editor, |window| {
        drag(window, on(from), &[on(to)], false);
        let start = now();
        window.simulate([
            frame(start),
            frame(start + Duration::from_millis(500)),
            left(false),
        ]);
        Ok(())
    })?;
    Ok(())
}

/// Tells `editor` each of `commands` of the stack at 1 of the row, which is pressed with Shift.
fn tell(
    editor: &mut Editor,
    commands: &[Command],
) -> Result {
    after(editor, |window| {
        window.simulate(shift());
        drag(window, on(1), &[], true);
        Ok(())
    })?;
    for command in commands {
        editor.update(Message::Command(*command));
    }
    Ok(())
}

#[test]
fn a_card_rested_on_one_of_its_kind_and_let_go_there_lies_on_it_as_a_stack_with_a_badge() -> Result
{
    let (mut editor, _) = opened(file(2))?;
    assert_eq!(stacks(&editor), [[""; 0]; 0]);
    rest(&mut editor, 2, 1)?;
    assert_eq!(
        ui(&editor, "x"),
        [
            &json!(20),
            &json!(220),
            &json!(220)
        ]
    );
    assert_eq!(stacks(&editor), [["c", "b"]]);
    after(&mut editor, |window| {
        shot(window, &light(), "gui-stack")?;
        window.find("2 cards")?;
        window.find("c")?;
        Ok(())
    })?;
    // a table is not of the kind of a limit, so it is moved there and no more
    rest(&mut editor, 0, 1)?;
    assert_eq!(ui(&editor, "x"), [&json!(220); 3]);
    assert_eq!(stacks(&editor), [["c", "b"]]);
    Ok(())
}

#[test]
fn a_move_an_open_and_an_edit_of_the_args_go_to_every_card_of_a_stack() -> Result {
    let (mut editor, _) = opened(file(1))?;
    assert_eq!(stacks(&editor), [["b", "c"]]);
    let (x, y) = on(1);
    dragged(&mut editor, (x, y), (x - 50.0, y + 100.0));
    assert_eq!(ui(&editor, "x")[1..], [&json!(170), &json!(170)]);
    assert_eq!(ui(&editor, "y")[1..], [&json!(120), &json!(120)]);
    dragged(&mut editor, (x - 50.0, y + 100.0), (x, y));
    tell(&mut editor, &[Command::OpenClose])?;
    assert_eq!(ui(&editor, "open")[1..], [&json!(true), &json!(true)]);
    let top = &editor.shown().cards[1];
    let edits = [
        top.put("/args/n", Some(json!(7))),
        top.put("/ui/w", Some(json!(500))),
    ];
    for edit in edits {
        editor.update(Message::Edit(edit));
    }
    let nodes = &editor
        .document()
        .nodes;
    assert_eq!(
        (&nodes[1].args, &nodes[2].args),
        (&json!({ "n": 7 }), &json!({ "n": 7 }))
    );
    assert_eq!(ui(&editor, "w")[1..], [&json!(500), &json!(500)]);
    assert_eq!(stacks(&editor), [["b", "c"]]);
    Ok(())
}

#[test]
fn a_stop_and_a_delete_go_to_the_card_on_top_of_a_stack_alone() -> Result {
    let (mut editor, _) = opened(file(1))?;
    tell(&mut editor, &[Command::StopHere])?;
    assert_eq!(ui(&editor, "stopped")[1..], [&json!(true), &Value::Null]);
    // the selection is the stack still, and of it Delete takes the card on top
    editor.update(Message::Command(Command::Delete));
    let left: Vec<_> = editor
        .document()
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(left, ["a", "c"]);
    assert_eq!(stacks(&editor), [[""; 0]; 0]);
    Ok(())
}

#[test]
fn a_press_on_the_badge_brings_the_next_card_up_and_a_double_press_lays_the_cards_apart() -> Result
{
    let (mut editor, _) = opened(file(1))?;
    after(&mut editor, |window| {
        window.click("2 cards")?;
        Ok(())
    })?;
    assert_eq!(stacks(&editor), [["c", "b"]]);
    after(&mut editor, |window| {
        window.click("2 cards")?;
        window.click("2 cards")?;
        Ok(())
    })?;
    assert_eq!(stacks(&editor), [[""; 0]; 0]);
    // the one that was on top lies where the stack was, and each next a step right and below
    assert_eq!(ui(&editor, "x")[1..], [&json!(260), &json!(220)]);
    assert_eq!(ui(&editor, "y")[1..], [&json!(60), &json!(20)]);
    Ok(())
}
