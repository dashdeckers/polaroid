//! Pieces of what is laid open in the sidebar: a piece of the body of an expression made a
//! hole on its band, and a part of a value carried as a name.

use polaroid_core::names::holes_in;
use polaroid_gui::sidebar::Message::Toggle;
use polaroid_gui::{Command, Message};
use serde_json::json;

use crate::carry::{args, carried, file};
use crate::chain::{over, seen, turned};
use crate::entry::tell;
use crate::iced_tests::kit::simulator;
use crate::{Result, opened};

#[test]
fn an_argument_let_go_on_the_band_of_its_expression_becomes_a_hole_of_it() -> Result {
    let mut editor = over()?;
    turned(&mut editor, "3")?;
    // an argument that is laid out is lifted by the grip before it, and the band is the entry
    // around it
    let (other, grip) = (seen(&editor, "other=")?, seen(&editor, "3")?);
    carried(
        &mut editor,
        (grip.0 - 16.0, grip.1),
        (other.0 - 40.0, other.1),
    )?;
    let big = &editor
        .document()
        .expressions["big"];
    assert_eq!(Vec::from_iter(holes_in(big)), ["other"]);
    Ok(())
}

#[test]
fn a_field_of_an_open_value_is_carried_as_the_name_of_that_part() -> Result {
    let mut parted = file();
    parted["values"]["limits"] = json!({ "top": 9 });
    let (mut editor, _) = opened(parted)?;
    editor.update(Message::Command(Command::Names));
    tell(&mut editor, Toggle("limits".into()));
    // the grip stands close before the field of the key
    let key = simulator(editor.view())
        .find("top")?
        .bounds();
    let n = seen(&editor, "2")?;
    carried(&mut editor, (key.x - 16.0, key.center_y()), n)?;
    assert_eq!(
        args(&editor, "few")?["n"],
        json!({ "$value": "limits", "at": "/top" })
    );
    assert_eq!(
        editor
            .document()
            .values["limits"],
        json!({ "top": 9 })
    );
    simulator(editor.view()).find("@limits.top")?;
    Ok(())
}
