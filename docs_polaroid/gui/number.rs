//! Numbers in the window: moved by the arrow keys and the wheel, and turned by their tag.

use iced::Event;
use iced::keyboard::key::Named;
use iced::keyboard::{self, Modifiers};
use iced::mouse::ScrollDelta;
use polaroid_gui::sidebar;
use polaroid_iced::theme::light;
use serde_json::json;

use crate::entry::tell;
use crate::form::{args, laid_open};
use crate::iced_tests::kit::{shot, simulator};
use crate::sidebar::listed;
use crate::{Result, after};

#[test]
fn the_arrow_keys_and_the_wheel_move_a_number_while_its_field_has_the_focus() -> Result {
    let (mut editor, _) = laid_open("with_row_index", json!({ "offset": 3 }))?;
    after(&mut editor, |simulator| {
        simulator.click("3")?;
        simulator.tap_key(Named::ArrowUp);
        Ok(())
    })?;
    assert_eq!(args(&editor)["offset"], json!(4));
    // with Shift a notch is ten, and the bounds of the field hold what it is moved to
    after(&mut editor, |simulator| {
        simulator.click("4")?;
        let shift = keyboard::Event::ModifiersChanged(Modifiers::SHIFT);
        simulator.simulate([Event::Keyboard(shift)]);
        simulator.scroll(ScrollDelta::Lines { x: 0.0, y: -1.0 });
        Ok(())
    })?;
    assert_eq!(args(&editor)["offset"], json!(0));
    Ok(())
}

#[test]
fn a_number_where_anything_may_stand_is_moved_too_and_its_tag_turns_it_to_a_float_and_to_text()
-> Result {
    let mut editor = listed()?;
    tell(&mut editor, sidebar::Message::Toggle("most".into()));
    let held = |editor: &polaroid_gui::Editor| {
        editor
            .document()
            .values["most"]
            .clone()
    };
    after(&mut editor, |simulator| {
        simulator.click("3")?;
        simulator.tap_key(Named::ArrowDown);
        Ok(())
    })?;
    assert_eq!(held(&editor), json!(2));
    shot(&mut simulator(editor.view()), &light(), "gui-number-tag")?;
    for (tag, turned) in [
        ("int", json!(2.0)),
        ("float", json!("2")),
        ("text", json!(2)),
    ] {
        after(&mut editor, |simulator| {
            simulator.click(tag)?;
            Ok(())
        })?;
        assert_eq!(held(&editor), turned, "{tag}");
    }
    Ok(())
}
