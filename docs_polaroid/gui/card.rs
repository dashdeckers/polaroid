//! A card: the controls of its tile, the card laid open, and the edits the board tells of it.

use iced::{Event, Point, mouse};
use polaroid_gui::theme::card::{LEAST, OPEN};
use polaroid_gui::theme::tile::{GAP, PAD, PLATE, SIZE};
use polaroid_gui::{Editor, Message};
use polaroid_iced::theme::board::GRIP;
use polaroid_iced::theme::{LIGHT, control, light, spacing};
use polaroid_work::Ask;
use serde_json::{Value, json};

use crate::iced_tests::kit::{drag, is_alike, shot, simulator};
use crate::{Result, limit, opened, rows};

/// Where the cards of `file` lie: a table, a limit that waits, and what no block is.
const SOUND: (f32, f32) = (20.0, 20.0);
const LOOSE: (f32, f32) = (300.0, 20.0);
const ODD: (f32, f32) = (20.0, 300.0);

/// Returns a table, a limit that waits for a wire, and a node of what is no block.
fn file(sound: Value) -> Value {
    json!({ "nodes": [
        rows("sound", sound),
        limit("loose", json!(null), json!({ "x": LOOSE.0, "y": LOOSE.1 })),
        { "id": "odd", "block": "no_such_block", "ui": { "x": ODD.0, "y": ODD.1 } },
    ] })
}

/// Returns the `ui` of a card at `SOUND` with `more` in it.
fn at_sound(more: Value) -> Value {
    let mut ui = json!({ "x": SOUND.0, "y": SOUND.1 });
    ui.as_object_mut()
        .into_iter()
        .zip(more.as_object())
        .for_each(|(ui, more)| ui.extend(more.clone()));
    ui
}

/// Returns the middle of the control that is `nth` from the top beside a plate at `corner`.
fn control(
    corner: (f32, f32),
    nth: u8,
) -> (f32, f32) {
    let x = corner.0 + PAD + PLATE.width + GAP + control::S / 2.0;
    let y = corner.1 + PAD + control::S / 2.0 + f32::from(nth) * (control::S + spacing::XXS);
    (x, y)
}

/// Presses the left button at each of `at` in the window of `editor`, and tells it what came.
fn press(
    editor: &mut Editor,
    at: &[(f32, f32)],
) -> Vec<Ask> {
    let mut simulator = simulator(editor.view());
    for &at in at {
        drag(&mut simulator, at, &[], true);
    }
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    told.into_iter()
        .flat_map(|message| editor.update(message))
        .collect()
}

/// Drags the left button from `from` to `to` in the window of `editor`, and tells it what came.
fn dragged(
    editor: &mut Editor,
    from: (f32, f32),
    to: (f32, f32),
) -> Vec<Ask> {
    let mut simulator = simulator(editor.view());
    drag(&mut simulator, from, &[to], true);
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    told.into_iter()
        .flat_map(|message| editor.update(message))
        .collect()
}

#[test]
fn the_arrow_lays_a_tile_open_and_closes_the_open_card_and_nothing_is_asked() -> Result {
    let (mut editor, _) = opened(file(at_sound(json!({}))))?;
    assert_eq!(press(&mut editor, &[control(SOUND, 2)]), []);
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .ui,
        at_sound(json!({ "open": true }))
    );
    // the arrow of the open card stands where that of the tile stood
    assert_eq!(press(&mut editor, &[control(SOUND, 2)]), []);
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .ui,
        at_sound(json!({}))
    );
    Ok(())
}

#[test]
fn a_double_press_lays_a_tile_open_and_closes_the_open_card() -> Result {
    let (mut editor, _) = opened(file(at_sound(json!({}))))?;
    let plate = (SOUND.0 + 40.0, SOUND.1 + 40.0);
    press(&mut editor, &[plate, plate]);
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .ui,
        at_sound(json!({ "open": true }))
    );
    press(&mut editor, &[plate, plate]);
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .ui,
        at_sound(json!({}))
    );
    Ok(())
}

#[test]
fn the_small_table_keeps_the_frame_its_card_shows_and_lets_it_go_and_a_check_follows() -> Result {
    let (mut editor, mut worker) = opened(file(at_sound(json!({}))))?;
    let asks = press(&mut editor, &[control(SOUND, 0)]);
    let kept: Vec<String> = editor
        .document()
        .keep
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(kept, ["sound/frame"]);
    assert!(matches!(asks.as_slice(), [Ask::Check { revision: 1, .. }]));

    crate::answered(&mut editor, &mut worker, asks);
    press(&mut editor, &[control(SOUND, 0)]);
    assert!(
        editor
            .document()
            .keep
            .is_empty()
    );
    Ok(())
}

#[test]
fn the_square_stops_its_node_in_its_ui_alone_so_nothing_is_asked() -> Result {
    let (mut editor, _) = opened(file(at_sound(json!({}))))?;
    assert_eq!(press(&mut editor, &[control(SOUND, 1)]), []);
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .ui,
        at_sound(json!({ "stopped": true }))
    );
    assert_eq!(press(&mut editor, &[control(SOUND, 1)]), []);
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .ui,
        at_sound(json!({}))
    );
    Ok(())
}

#[test]
fn a_node_that_gives_no_frame_has_no_table_and_no_square_and_its_arrow_keeps_its_place() -> Result {
    let (mut editor, _) = opened(file(at_sound(json!({}))))?;
    let before = editor
        .document()
        .clone();
    press(
        &mut editor,
        &[
            control(ODD, 0),
            control(ODD, 1),
        ],
    );
    assert_eq!(editor.document(), &before);

    press(&mut editor, &[control(ODD, 2)]);
    assert_eq!(
        editor
            .document()
            .nodes[2]
            .ui["open"],
        json!(true)
    );
    Ok(())
}

#[test]
fn the_cross_of_an_open_card_removes_its_node_and_unwires_what_read_it() -> Result {
    let mut fields = file(at_sound(json!({ "open": true })));
    fields["nodes"][1]["inputs"] = json!(["sound/frame"]);
    let (mut editor, _) = opened(fields)?;
    let cross = (
        SOUND.0 + OPEN.width - PAD - control::S / 2.0,
        SOUND.1 + PAD + control::S / 2.0,
    );
    let asks = press(&mut editor, &[cross]);

    let nodes = &editor
        .document()
        .nodes;
    let ids: Vec<&str> = nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(ids, ["loose", "odd"]);
    assert_eq!(nodes[0].inputs, []);
    assert!(matches!(asks.as_slice(), [Ask::Check { revision: 1, .. }]));
    Ok(())
}

#[test]
fn an_open_card_is_resized_by_its_grip_in_whole_numbers_to_no_less_than_the_least() -> Result {
    let (mut editor, _) = opened(file(at_sound(json!({ "open": true }))))?;
    let grip = |size: iced::Size| {
        (
            SOUND.0 + size.width - GRIP / 2.0,
            SOUND.1 + size.height - GRIP / 2.0,
        )
    };
    let from = grip(OPEN);
    assert_eq!(
        dragged(&mut editor, from, (from.0 + 40.4, from.1 + 30.3)),
        []
    );
    let (w, h) = (OPEN.width as i64 + 40, OPEN.height as i64 + 30);
    let larger = json!({ "open": true, "w": w, "h": h });
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .ui,
        at_sound(larger)
    );

    let from = grip(iced::Size::new(OPEN.width + 40.0, OPEN.height + 30.0));
    dragged(&mut editor, from, (SOUND.0 + 5.0, SOUND.1 + 5.0));
    let least = json!({ "open": true, "w": LEAST.width as i64, "h": LEAST.height as i64 });
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .ui,
        at_sound(least)
    );
    Ok(())
}

#[test]
fn a_wire_dragged_to_an_input_has_it_read_the_frame_and_a_right_press_on_it_unwires_it() -> Result {
    let (mut editor, mut worker) = opened(file(at_sound(json!({}))))?;
    let output = (SOUND.0 + SIZE.width, SOUND.1 + SIZE.height / 2.0);
    let input = (LOOSE.0, LOOSE.1 + SIZE.height / 2.0);
    let asks = dragged(&mut editor, output, input);
    let reads = |editor: &Editor| -> Vec<Option<String>> {
        editor
            .document()
            .nodes[1]
            .inputs
            .iter()
            .map(|frame| {
                frame
                    .as_ref()
                    .map(ToString::to_string)
            })
            .collect()
    };
    assert_eq!(reads(&editor), [Some("sound/frame".to_owned())]);
    assert!(matches!(asks.as_slice(), [Ask::Check { revision: 1, .. }]));
    crate::answered(&mut editor, &mut worker, asks);

    let mut simulator = simulator(editor.view());
    simulator.point_at(Point::from(input));
    simulator.simulate([Event::Mouse(
        mouse::Event::ButtonPressed(mouse::Button::Right),
    )]);
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    for message in told {
        editor.update(message);
    }
    assert_eq!(reads(&editor), []);
    Ok(())
}

#[test]
fn a_tile_with_a_kept_frame_and_a_stopped_one_and_an_open_card_are_pictured() -> Result {
    let mut fields = file(at_sound(json!({ "stopped": true })));
    fields["keep"] = json!(["sound/frame"]);
    fields["nodes"][1]["ui"]["open"] = json!(true);
    let (editor, _) = opened(fields)?;
    let mut simulator = simulator(editor.view());
    let shot = shot(&mut simulator, &light(), "gui-cards")?;
    // a control that is on is filled: its rim is of the primary colour, a point inside its edge
    let rim = |corner, nth| {
        let (x, y) = control(corner, nth);
        shot.at(x - control::S / 2.0 + 3.0, y)
    };
    let primary = LIGHT.primary.color;
    assert!(is_alike(rim(SOUND, 0), primary));
    assert!(is_alike(rim(SOUND, 1), primary));
    assert!(!is_alike(rim(SOUND, 2), primary));
    assert!(!is_alike(rim(LOOSE, 0), primary));
    Ok(())
}
