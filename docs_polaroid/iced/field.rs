//! Fields: one to type in and one to pick from, each drawn as its value stands.

use iced::Widget;
use iced::widget::{column, row};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::{LIGHT, light, spacing};
use polaroid_iced::{field, fitted, fitted_pick, leave, pick};

use super::{Result, is_alike, shot, simulator};

/// The height of a line of fields in a picture.
const LINE: f32 = 40.0;

/// What a field tells in these tests.
#[derive(Clone, Debug, PartialEq)]
enum Message {
    Typed(String),
    Left,
    Picked(&'static str),
}

#[test]
fn a_field_tells_what_is_typed_into_it_and_that_it_is_left_when_it_loses_the_focus() -> Result {
    let typed = field("id", "sound", Tone::Given).on_input(Message::Typed);
    let other = field("other", "", Tone::Given).on_input(Message::Typed);
    let mut simulator = simulator(column![
        leave(typed, Message::Left),
        other
    ]);
    simulator.click("sound")?;
    simulator.typewrite("x");
    // a press on what is not the field takes the focus from it
    simulator.click("other")?;
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    let [
        Message::Typed(typed),
        Message::Left,
    ] = told.as_slice()
    else {
        return Err(format!("the field told {told:?}").into());
    };
    assert_eq!(
        (
            typed.len(),
            typed
                .replace('x', "")
                .as_str()
        ),
        (6, "sound")
    );
    Ok(())
}

#[test]
fn a_field_that_never_had_the_focus_is_not_left() -> Result {
    let typed = field("id", "sound", Tone::Given).on_input(Message::Typed);
    let other = field("other", "", Tone::Given).on_input(Message::Typed);
    let mut simulator = simulator(column![
        leave(typed, Message::Left),
        other
    ]);
    simulator.click("other")?;
    assert_eq!(
        simulator
            .into_messages()
            .count(),
        0
    );
    Ok(())
}

#[test]
fn a_pick_shows_its_placeholder_until_it_holds_one_of_what_it_offers_and_tells_a_pick() -> Result {
    let offered = vec!["first", "second"];
    let mut simulator = simulator(pick("none", None, offered, Tone::Given, Message::Picked));
    simulator.click("none")?;
    simulator.click("second")?;
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Message::Picked("second")]);
    Ok(())
}

#[test]
fn a_field_is_outlined_as_its_value_stands_and_a_default_is_written_quietly() -> Result {
    let tones = [
        Tone::Given,
        Tone::Default,
        Tone::Unsaved,
        Tone::Refused,
    ];
    let line = |tone| {
        let typed = field::<Message>("", "written", tone).width(120);
        let offered = vec!["written"];
        row![
            typed,
            pick("", Some("written"), offered, tone, Message::Picked)
        ]
        .height(LINE)
        .boxed()
    };
    let mut simulator = simulator(column(tones.map(line)));
    let shot = shot(&mut simulator, &light(), "fields")?;
    // a point on the left outline of the field of each line
    let outline = |nth: f32| shot.at(0.5, nth * LINE + 12.0);
    assert!(is_alike(outline(0.0), LIGHT.outline_variant));
    assert!(is_alike(outline(1.0), LIGHT.outline_variant));
    assert!(is_alike(outline(2.0), LIGHT.warning.color));
    assert!(is_alike(outline(3.0), LIGHT.error.color));
    Ok(())
}

#[test]
fn a_field_and_a_pick_of_code_are_as_wide_as_what_they_show() -> Result {
    let wide = |shown: &'static str| -> Result<f32> {
        let line = row![
            fitted("value", shown, Tone::Given).on_input(Message::Typed),
            fitted_pick(
                "method",
                Some(shown),
                vec![shown, "a_far_longer_one"],
                Message::Picked
            )
        ];
        let mut simulator = simulator(line);
        let field = simulator
            .find(shown)?
            .bounds();
        Ok(field.width)
    };
    assert!(wide("n")? < wide("many")?);
    // a pick is as wide as what it shows, whatever else it offers; a field has room for the caret
    let line = row![fitted_pick(
        "method",
        Some("many"),
        vec!["a_far_longer_one"],
        Message::Picked
    )];
    let mut simulator = simulator(line);
    let pick = simulator
        .find("many")?
        .bounds();
    assert_eq!(pick.width + spacing::XS, wide("many")?);
    Ok(())
}

#[test]
fn the_menu_of_a_pick_of_code_is_as_wide_as_the_longest_of_what_it_offers() -> Result {
    let line = row![fitted_pick(
        "method",
        Some("n"),
        vec!["n", "a_far_longer_one"],
        Message::Picked
    )];
    let mut simulator = simulator(line);
    let pick = simulator
        .find("n")?
        .bounds();
    simulator.click("n")?;
    let drawn = shot(&mut simulator, &light(), "field-menu")?;
    // under the pick and well right of it there is menu, and far right of that there is none
    let under = pick.y + pick.height + 12.0;
    assert!(pick.x + pick.width < 60.0);
    assert!(!is_alike(drawn.at(100.0, under), drawn.at(400.0, under)));
    Ok(())
}
