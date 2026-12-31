//! What Polars says of a call: of its method on its pick, and of each argument on its field.

use iced::{Event, Point, mouse};
use polaroid_gui::{Command, Editor, Message};
use polaroid_iced::theme::{LIGHT, light};

use crate::Result;
use crate::chain::{over, seen, turned};
use crate::iced_tests::kit::{is_alike, moved, shot, simulator};

/// Checks whether the window of `editor` says something under `at` while the cursor rests there.
fn is_said_under(
    editor: &Editor,
    at: (f32, f32),
    name: &str,
) -> Result<bool> {
    let mut simulator = simulator(editor.view());
    let position = Point::from(at);
    simulator.point_at(position);
    simulator.simulate([Event::Mouse(
        mouse::Event::CursorMoved { position },
    )]);
    let shot = shot(&mut simulator, &light(), name)?;
    Ok(is_alike(shot.at(at.0, at.1 + 24.0), LIGHT.inverse_surface))
}

#[test]
fn a_call_holds_what_polars_says_of_its_method_and_of_each_argument() -> Result {
    let editor = over()?;
    let chain = &editor
        .shown()
        .expressions["big"]
        .chains[&"".into()];
    let call = chain
        .lines
        .last()
        .and_then(|line| line.call.as_ref())
        .ok_or("the last line is a call")?;
    assert_eq!(
        call.says,
        Some("Method equivalent of \"greater than\" operator `expr > other`.")
    );
    assert_eq!(
        call.args[0]
            .form
            .fields[0]
            .help
            .as_deref(),
        Some("A literal or expression value to compare with.")
    );
    Ok(())
}

#[test]
fn while_help_is_on_the_pick_of_a_call_and_its_argument_say_what_they_are_for() -> Result {
    let mut editor = over()?;
    let (method, argument) = (seen(&editor, "gt")?, seen(&editor, "3")?);
    assert!(!is_said_under(&editor, method, "gui-says-off")?);
    editor.update(Message::Command(Command::Help));
    assert!(is_said_under(&editor, method, "gui-says-method")?);
    assert!(is_said_under(&editor, argument, "gui-says-argument")?);
    // laid out, the name of the argument says it, and not over the lines under it
    turned(&mut editor, "3")?;
    let mut simulator = simulator(editor.view());
    let name = simulator
        .find("other=")?
        .bounds();
    moved(&mut simulator, (name.center_x(), name.center_y()));
    let said = simulator
        .find("A literal or expression value to compare with.")?
        .bounds();
    assert!(said.x > name.x + name.width);
    Ok(())
}
