//! Chips: the entries of the sidebar that the file places on the canvas.

use iced::Point;
use polaroid_gui::Editor;
use polaroid_gui::theme::tile;
use polaroid_iced::theme::light;
use serde_json::{Value, json};

use crate::iced_tests::kit::{shot, simulator};
use crate::sidebar::named;
use crate::{BAR, Result, after, dragged, opened, press, shown};

/// Returns the file of names with two of them placed on the canvas, and one it does not name.
fn placed() -> Value {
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
fn middle(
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
fn a_chip_is_dragged_as_a_card_is_and_its_place_is_kept_with_nothing_checked() -> Result {
    let (mut editor, _) = opened(placed())?;
    let (x, y) = middle(&editor, "wide");
    let asked = dragged(&mut editor, (x, y), (x + 100.0, y + 50.0));
    assert_eq!(
        editor.document().ui["chips"]["wide"],
        json!({ "x": 500, "y": 400 })
    );
    assert!(asked.is_empty());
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
