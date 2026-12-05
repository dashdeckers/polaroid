//! A card: the controls of its tile, the card laid open, and the edits the board tells of it.

use iced::keyboard::key::Named;
use iced::{Event, Point, mouse};
use iced_test::Simulator;
use polaroid_core::FrameId;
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

/// Returns the `ui` of a card laid open at `SOUND`, and that of a tile right of it.
fn laid() -> (Value, Value) {
    let beside = SOUND.0 + OPEN.width + GAP;
    (
        at_sound(json!({ "open": true })),
        json!({ "x": beside, "y": SOUND.1 }),
    )
}

/// Returns a group of two inputs that gives the two outputs `all` and `one`.
fn pair() -> Value {
    json!({ "nodes": [
        { "id": "left", "block": "input" },
        { "id": "right", "block": "input" },
        { "id": "both", "block": "concat", "inputs": ["left/frame", "right/frame"] },
        { "id": "all", "block": "output", "inputs": ["both/frame"] },
        { "id": "one", "block": "output", "inputs": ["left/frame"] },
    ] })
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

/// Does `act` in the window of `editor`, tells it what came of that, and returns what it asks.
fn after(
    editor: &mut Editor,
    act: impl FnOnce(&mut Simulator<'_, Message>) -> Result,
) -> Result<Vec<Ask>> {
    let mut simulator = simulator(editor.view());
    act(&mut simulator)?;
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    Ok(told
        .into_iter()
        .flat_map(|message| editor.update(message))
        .collect())
}

/// Presses the left button at each of `at` in the window of `editor`, and tells it what came.
fn press(
    editor: &mut Editor,
    at: &[(f32, f32)],
) -> Vec<Ask> {
    let pressed = after(editor, |simulator| {
        for &at in at {
            drag(simulator, at, &[], true);
        }
        Ok(())
    });
    pressed.unwrap_or_default()
}

/// Drags the left button from `from` to `to` in the window of `editor`, and tells it what came.
fn dragged(
    editor: &mut Editor,
    from: (f32, f32),
    to: (f32, f32),
) -> Vec<Ask> {
    let dragged = after(editor, |simulator| {
        drag(simulator, from, &[to], true);
        Ok(())
    });
    dragged.unwrap_or_default()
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

#[test]
fn an_id_typed_is_given_with_enter_and_what_read_its_node_reads_it_still() -> Result {
    let (open, beside) = laid();
    let nodes = json!([
        rows("sound", open),
        limit("reads", json!("sound/frame"), beside)
    ]);
    let (mut editor, _) = opened(json!({ "nodes": nodes }))?;
    let asks = after(&mut editor, |simulator| {
        simulator.click("sound")?;
        simulator.typewrite("x");
        simulator.tap_key(Named::Enter);
        Ok(())
    })?;

    let nodes = &editor
        .document()
        .nodes;
    let id = nodes[0]
        .id
        .to_string();
    // the letter went in where the press put the cursor
    assert_eq!(
        (
            id.len(),
            id.replace('x', "")
                .as_str()
        ),
        (6, "sound")
    );
    assert_eq!(
        nodes[1].inputs,
        [Some(FrameId::new(
            id.as_str().into(),
            "frame"
        ))]
    );
    assert!(matches!(asks.as_slice(), [Ask::Check { revision: 1, .. }]));
    // the field shows the id it gave
    let mut simulator = simulator(editor.view());
    simulator.find(id.as_str())?;
    Ok(())
}

#[test]
fn what_is_typed_for_an_id_stays_in_its_field_and_is_dropped_when_the_field_is_left() -> Result {
    let (open, _) = laid();
    let (mut editor, _) = opened(json!({ "nodes": [rows("sound", open)] }))?;
    let before = editor
        .document()
        .clone();
    // the field is found by the id while it shows it, and pressed there again once it does not
    let mut field = Point::ORIGIN;
    after(&mut editor, |simulator| {
        field = simulator
            .click("sound")?
            .bounds()
            .center();
        simulator.typewrite("x");
        Ok(())
    })?;
    let mut typed = simulator(editor.view());
    assert!(
        typed
            .find("sound")
            .is_err()
    );
    drop(typed);

    after(&mut editor, |simulator| {
        drag(simulator, (field.x, field.y), &[], true);
        // a press on the canvas takes the focus from the field
        drag(simulator, (700.0, 500.0), &[], true);
        Ok(())
    })?;
    assert_eq!(editor.document(), &before);
    let mut left = simulator(editor.view());
    left.find("sound")?;
    Ok(())
}

#[test]
fn the_switch_of_an_open_card_switches_its_node_off_and_on_again() -> Result {
    let (open, _) = laid();
    let (mut editor, mut worker) = opened(json!({ "nodes": [rows("sound", open)] }))?;
    // the switch stands right of the field of the id
    let switch = |editor: &Editor| {
        let id = simulator(editor.view())
            .find("sound")?
            .bounds();
        Ok::<_, Box<dyn std::error::Error>>((id.x + id.width + GAP + 16.0, id.center_y()))
    };
    let at = switch(&editor)?;
    let asks = press(&mut editor, &[at]);
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .enabled,
        json!(false)
    );
    assert!(matches!(asks.as_slice(), [Ask::Check { revision: 1, .. }]));

    crate::answered(&mut editor, &mut worker, asks);
    let at = switch(&editor)?;
    press(&mut editor, &[at]);
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .enabled,
        json!(true)
    );
    Ok(())
}

#[test]
fn an_input_of_an_open_card_picks_the_frame_it_reads_from_those_of_the_other_nodes() -> Result {
    let (open, beside) = laid();
    let nodes = json!([
        limit("loose", json!(null), open),
        rows("sound", beside)
    ]);
    let (mut editor, _) = opened(json!({ "nodes": nodes }))?;
    let asks = after(&mut editor, |simulator| {
        simulator.click("unwired")?;
        // a node reads no frame of its own
        assert!(
            simulator
                .find("loose/frame")
                .is_err()
        );
        simulator.click("sound/frame")?;
        Ok(())
    })?;
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .inputs,
        [Some(FrameId::new(
            "sound".into(),
            "frame"
        ))]
    );
    assert!(matches!(asks.as_slice(), [Ask::Check { revision: 1, .. }]));
    Ok(())
}

#[test]
fn each_of_several_outputs_has_a_line_whose_name_shows_it_and_whose_table_keeps_it() -> Result {
    let (open, _) = laid();
    let (mut editor, _) = opened(json!({
        "groups": { "pair": pair() },
        "nodes": [{ "id": "both", "block": "pair", "ui": open }],
    }))?;
    after(&mut editor, |simulator| {
        simulator.click("one")?;
        Ok(())
    })?;
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .ui["frame"],
        json!("one")
    );

    after(&mut editor, |simulator| {
        let name = simulator
            .find("one")?
            .bounds();
        // the small table of the line stands right of the name
        let table = name.x + name.width + PAD + GAP + control::S / 2.0;
        drag(simulator, (table, name.center_y()), &[], true);
        Ok(())
    })?;
    let kept: Vec<String> = editor
        .document()
        .keep
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(kept, ["both/one"]);
    Ok(())
}

#[test]
fn an_open_card_says_what_its_block_says_of_itself_and_is_pictured() -> Result {
    let (open, beside) = laid();
    let mut open = open;
    open["h"] = json!(200);
    let below = json!({ "x": SOUND.0, "y": SOUND.1 + 220.0, "open": true, "h": 240 });
    let fields = json!({
        "groups": { "pair": pair() },
        "keep": ["both/one"],
        "nodes": [
            limit("loose", json!("sound/frame"), open),
            rows("sound", beside),
            { "id": "both", "block": "pair", "inputs": ["sound/frame"], "ui": below },
        ],
    });
    let (editor, _) = opened(fields)?;
    let mut simulator = simulator(editor.view());
    // what the doc comment of the block says
    simulator.find("Keeps the first `n` rows.")?;
    shot(&mut simulator, &light(), "gui-open")?;
    Ok(())
}
