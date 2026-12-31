//! Chips: the entries of the sidebar that the file places on the canvas.

use iced::Point;
use iced::keyboard::key::Named;
use polaroid_gui::theme::tile;
use polaroid_gui::{Command, Editor, Message, tags};
use polaroid_iced::theme::{LIGHT, extent, font, light, size, spacing};
use polaroid_iced::width_of;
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
                chip.held.as_deref(),
            )
        })
        .collect();
    // a place under a name the file does not have is no chip
    let lie = [
        ("wide", Point::new(400.0, 350.0), None),
        ("most", Point::new(40.0, 350.0), Some("7")),
    ];
    assert_eq!(chips, lie);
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
fn a_name_too_long_for_its_chip_is_cut_in_its_middle_and_leaves_a_value_half_of_the_room() -> Result
{
    let (value, expression) = (
        "the_first_and_the_last_of_many_names",
        "a_name_that_is_as_long_as_it",
    );
    let mut placed = placed();
    placed["values"][value] = json!("a text that is far too long to be shown whole on a chip");
    placed["expressions"][expression] = json!({ "Column": "n" });
    placed["ui"]["chips"][value] = json!({ "x": 40, "y": 410 });
    placed["ui"]["chips"][expression] = json!({ "x": 40, "y": 470 });
    let short: Vec<String> = (2..=11)
        .map(|long| "m".repeat(long))
        .collect();
    for (nth, name) in short
        .iter()
        .enumerate()
    {
        placed["expressions"][name] = json!({ "Column": "n" });
        placed["ui"]["chips"][name] = json!({ "x": 600, "y": 40 + 40 * nth });
    }
    let (editor, _) = opened(placed)?;
    let mut simulator = simulator(editor.view());
    let chip = &editor.shown().chips[value];
    let named = simulator
        .find(value)?
        .bounds();
    let held = simulator
        .find(
            chip.held
                .as_deref()
                .unwrap_or_default(),
        )?
        .bounds();
    assert!(named.x + named.width <= held.x);
    assert!(held.x + held.width <= chip.bounds.x + chip.bounds.width);
    // a cut falls between two letters, and what that leaves of the half of a name the value has
    assert!((held.width - named.width).abs() < 2.0 * size::TEXT);
    // a name that has the room is not cut, however its width is rounded
    for name in &short {
        let drawn = simulator
            .find(name.as_str())?
            .bounds()
            .width;
        assert!(drawn >= width_of(name, size::TEXT, font::SANS), "{name}");
    }
    // nothing of a name is drawn beside where it ends in its chip
    let named = simulator
        .find(expression)?
        .bounds();
    let drawn = shot(&mut simulator, &light(), "gui-chip-long")?;
    let ends = named.x + named.width;
    let ground = drawn.at(ends + 1.0, named.center_y());
    for right in 1..5 {
        for down in 0..named.height as usize {
            let at = drawn.at(ends + right as f32, named.y + down as f32);
            assert!(is_alike(at, ground), "{right} {down}");
        }
    }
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
fn a_chip_says_nothing_more_while_the_cursor_rests_on_it() -> Result {
    let mut placed = placed();
    // too long for the chip to show whole
    placed["values"]["most"] = json!(vec![7; 40]);
    let (editor, _) = opened(placed)?;
    for name in ["wide", "most"] {
        let mut simulator = simulator(editor.view());
        let (x, y) = middle(&editor, name);
        moved(&mut simulator, (x, y));
        assert!(
            simulator
                .find(r#"pl.col("n")"#)
                .is_err()
        );
        // nothing dark lies over the chip, as what is said would
        let drawn = shot(&mut simulator, &light(), &format!("gui-chip-rest-{name}"))?;
        assert!(
            !is_alike(drawn.at(x, y - 24.0), LIGHT.inverse_surface),
            "{name}"
        );
    }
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
