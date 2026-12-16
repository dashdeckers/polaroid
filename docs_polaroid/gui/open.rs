//! A card laid open: its head, and the lines of its inputs and its outputs.

use iced::Point;
use iced::keyboard::key::Named;
use polaroid_core::FrameId;
use polaroid_gui::theme::tile::{GAP, PAD};
use polaroid_gui::{Command, Editor, Message};
use polaroid_iced::theme::{control, light};
use polaroid_work::Ask;
use serde_json::{Value, json};

use crate::form::laid_open;
use crate::iced_tests::kit::{drag, focused, shot, simulator};
use crate::{BAR, Result, SOUND, after, laid, limit, opened, press, rows};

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
fn a_press_takes_the_focus_from_every_field_it_is_not_on() -> Result {
    let (mut editor, _) = laid_open("with_row_index", json!({ "name": "row", "offset": 3 }))?;
    editor.update(Message::Command(Command::Names));
    // in a card either way round, and between a card and the sidebar
    after(&mut editor, |simulator| {
        for pressed in [
            "3", "row", "3", "search", "row",
        ] {
            simulator.click(pressed)?;
            assert_eq!(focused(simulator), 1, "after a press on {pressed}");
        }
        Ok(())
    })?;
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
    let below = json!({ "x": SOUND.0, "y": SOUND.1 - BAR + 220.0, "open": true, "h": 240 });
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
