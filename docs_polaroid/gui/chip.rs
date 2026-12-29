//! Chips: the entries of the sidebar that the file places on the canvas.

use iced::Point;
use iced::keyboard::key::Named;
use polaroid_gui::theme::tile;
use polaroid_gui::{Command, Editor, Message, tags};
use polaroid_iced::theme::{LIGHT, extent, light, spacing};
use serde_json::{Value, json};

use crate::iced_tests::kit::{drag, is_alike, moved, shot, simulator};
use crate::sidebar::named;
use crate::tags::right;
use crate::{BAR, Result, after, dragged, limit, opened, press, shown};

/// Returns the file of names with two of them placed on the canvas, and one it does not name.
pub(crate) fn placed() -> Value {
    let mut placed = named();
    // under the cards, and what the value holds stands nowhere else in the window
    placed["values"]["most"] = json!(7);
    placed["ui"]["chips"] = json!({
        "wide": { "x": 400, "y": 350 },
        "most": { "x": 40, "y": 350 },
        "gone": { "x": 400, "y": 410 },
    });
    placed
}

/// Returns the middle of the chip of `name` in the window of `editor`, whose sidebar is hidden.
pub(crate) fn middle(
    editor: &Editor,
    name: &str,
) -> (f32, f32) {
    let middle = editor.shown().chips[name]
        .bounds
        .center();
    (middle.x, middle.y + BAR)
}

#[test]
fn an_expression_and_a_value_the_file_places_lie_on_the_canvas_as_chips() -> Result {
    let shown = shown(placed())?;
    let chips: Vec<_> = shown
        .chips
        .iter()
        .map(|(name, chip)| {
            (
                name.as_str(),
                chip.bounds
                    .position(),
                chip.is_value,
            )
        })
        .collect();
    // a place under a name the file does not have is no chip
    let lie = [
        ("wide", Point::new(400.0, 350.0), false),
        ("most", Point::new(40.0, 350.0), true),
    ];
    assert_eq!(chips, lie);
    assert_eq!(shown.chips["wide"].text, r#"pl.col("n")"#);
    assert_eq!(shown.chips["most"].text, "7");
    Ok(())
}

#[test]
fn a_chip_is_as_wide_as_what_it_shows_and_no_wider_than_a_tile() -> Result {
    let mut placed = placed();
    placed["values"]["most"] = json!("a text that is far too long to be shown whole on a chip");
    let shown = shown(placed)?;
    let wide = |name: &str| {
        shown.chips[name]
            .bounds
            .width
    };
    assert!(wide("wide") < wide("most"));
    assert_eq!(wide("most"), tile::SIZE.width);
    Ok(())
}

#[test]
fn a_value_chip_shows_its_name_and_what_it_holds_and_an_expression_its_name_alone() -> Result {
    let (editor, _) = opened(placed())?;
    let mut simulator = simulator(editor.view());
    for seen in ["wide", "most", "7"] {
        simulator.find(seen)?;
    }
    assert!(
        simulator
            .find(r#"pl.col("n")"#)
            .is_err()
    );
    shot(&mut simulator, &light(), "gui-chips")?;
    Ok(())
}

#[test]
fn a_double_press_on_a_chip_lays_its_entry_open_on_the_canvas_where_it_is_edited() -> Result {
    let (mut editor, _) = opened(placed())?;
    let most = middle(&editor, "most");
    press(&mut editor, &[most, most]);
    // the sidebar stays hidden, and what the canvas shows is the entry's own form
    after(&mut editor, |simulator| {
        simulator.click("7")?;
        simulator.typewrite("1");
        Ok(())
    })?;
    assert!(
        [json!(17), json!(71)].contains(
            &editor
                .document()
                .values["most"]
        )
    );
    shot(&mut simulator(editor.view()), &light(), "gui-chip-open")?;
    Ok(())
}

#[test]
fn a_selected_chip_goes_along_with_a_card_that_is_dragged_and_delete_takes_it_off_the_canvas()
-> Result {
    let (mut editor, _) = opened(placed())?;
    let nodes = editor
        .document()
        .nodes
        .len();
    editor.update(Message::Command(Command::SelectAll));
    dragged(&mut editor, (60.0, 60.0 + BAR), (90.0, 100.0 + BAR));
    let chips = &editor.document().ui["chips"];
    assert_eq!(chips["wide"], json!({ "x": 430, "y": 390 }));
    assert_eq!(chips["most"], json!({ "x": 70, "y": 390 }));

    // the background, and then the chip alone
    let most = middle(&editor, "most");
    press(&mut editor, &[(300.0, 500.0)]);
    press(&mut editor, &[most]);
    editor.update(Message::Command(Command::Delete));
    assert!(
        !editor
            .shown()
            .chips
            .contains_key("most")
    );
    let document = editor.document();
    assert_eq!(document.values["most"], json!(7));
    assert_eq!(document.nodes.len(), nodes);

    // of two without a name, a node reads the one
    let mut few = limit("few", Value::Null, json!({ "x": 20, "y": 20 }));
    few["args"]["n"] = json!({ "$value": "read" });
    let (mut editor, _) = opened(json!({
        "nodes": [few],
        "values": { "read": 2, "free": 3 },
        "ui": {
            "unnamed": ["read", "free"],
            "chips": { "read": { "x": 40, "y": 350 }, "free": { "x": 400, "y": 350 } },
        },
    }))?;
    let (read, free) = (middle(&editor, "read"), middle(&editor, "free"));
    for at in [read, free] {
        press(&mut editor, &[at]);
        editor.update(Message::Command(Command::Delete));
    }
    assert!(
        editor
            .shown()
            .chips
            .is_empty()
    );
    let values = &editor
        .document()
        .values;
    assert!(values.contains_key("read") && !values.contains_key("free"));
    Ok(())
}

#[test]
fn the_cards_that_use_the_chip_the_cursor_is_on_are_ringed_itself_or_through_a_name() -> Result {
    let mut used = crate::carry::file();
    used["nodes"][1]["args"]["n"] = json!({ "$value": "most" });
    used["expressions"]["wide"] = json!({ "Alias": [{ "$value": "most" }, "wide"] });
    let (mut editor, _) = opened(used)?;
    // a little outside the left edge of each card: the limit, the table under it, the filter
    let edges = [
        (16.0, 120.0),
        (16.0, 380.0),
        (406.0, 120.0),
    ];
    let ringed = |editor: &Editor, name: &str| -> Result<Vec<bool>> {
        let drawn = shot(&mut simulator(editor.view()), &light(), name)?;
        let is_ringed = |(x, y): (f32, f32)| is_alike(drawn.at(x, y + BAR), LIGHT.primary.color);
        Ok(Vec::from(edges.map(is_ringed)))
    };
    assert_eq!(ringed(&editor, "gui-chip-alone")?, [false, false, false]);
    let most = middle(&editor, "most");
    after(&mut editor, |simulator| {
        moved(simulator, most);
        Ok(())
    })?;
    assert_eq!(ringed(&editor, "gui-chip-users")?, [true, false, true]);
    Ok(())
}

#[test]
fn a_right_press_on_a_chip_opens_the_picker_of_its_name() -> Result {
    let (mut editor, _) = opened(placed())?;
    let (x, y) = middle(&editor, "most");
    // the sidebar moves the chip, and shows the entry of the same name
    editor.update(Message::Command(Command::Names));
    let x = x + extent::XL + 1.0;
    right(&mut editor, (x, y))?;
    editor.update(Message::Tags(tags::Message::Typed("hot".to_owned())));
    // a press into the field and Enter there
    after(&mut editor, |simulator| {
        drag(simulator, (x + 2.0 * spacing::S, y + spacing::S), &[], true);
        simulator.tap_key(Named::Enter);
        Ok(())
    })?;
    assert_eq!(editor.document().ui["tags"], json!({ "most": ["hot"] }));
    Ok(())
}
