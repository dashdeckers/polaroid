//! What is said of a thing while the cursor rests on it.

use iced::widget::{column, container, space, text};
use iced::{Element, Fill, Rectangle, Widget};
use polaroid_iced::theme::extent;
use polaroid_iced::theme::field::Tone;
use polaroid_iced::{Help, field, told};

use super::{Result, focused, moved, simulator};

/// Returns the field of an id, of which its sentence is said while help `is_on`.
fn helped(is_on: bool) -> Element<'static, String> {
    let typed = field("id", "sound", Tone::Given).on_input(|typed| typed);
    Help(is_on).of(typed, "The id of the node.")
}

#[test]
fn a_field_keeps_the_focus_when_something_comes_to_be_said_of_it() -> Result {
    let mut simulator = simulator(helped(false));
    simulator.click("sound")?;
    assert_eq!(focused(&mut simulator), 1);
    for is_on in [true, false] {
        simulator = simulator.rebuild(helped(is_on));
        assert_eq!(focused(&mut simulator), 1, "with help on: {is_on}");
    }
    Ok(())
}

/// Returns where `said` is said while the cursor rests on `label` in the window of `view`, and
/// where the label lies.
fn rested(
    view: Element<'_, ()>,
    label: &str,
    said: &str,
) -> Result<(Rectangle, Rectangle)> {
    let mut simulator = simulator(view);
    let label = simulator
        .find(label)?
        .bounds();
    assert!(
        simulator
            .find(said)
            .is_err()
    );
    moved(&mut simulator, (label.center_x(), label.center_y()));
    let said = simulator
        .find(said)?
        .bounds();
    Ok((said, label))
}

/// Returns `content` in the middle of a line of the window, this far below its top.
fn below<'a>(
    top: f32,
    content: Element<'a, ()>,
) -> Element<'a, ()> {
    column![
        space().height(top),
        container(content).center_x(Fill)
    ]
    .boxed()
}

#[test]
fn what_a_thing_is_for_is_said_on_its_side_of_it_and_where_the_most_room_is_if_it_does_not_fit_there()
-> Result {
    let help = |top| below(top, Help(true).of(text("thing"), "its use"));
    let (said, thing) = rested(help(300.0), "thing", "its use")?;
    assert!(said.y > thing.y + thing.height);
    // at the lower edge there is no room under it, and the most is beside it
    let (said, thing) = rested(help(580.0), "thing", "its use")?;
    assert!(!said.intersects(&thing));
    Ok(())
}

#[test]
fn the_label_of_a_line_says_what_the_line_is_for_beside_itself() -> Result {
    let label = Help(true).beside(text("label"), Some("its use"));
    let lines = column![
        label,
        text("the line under it")
    ];
    let (said, label) = rested(below(300.0, lines.boxed()), "label", "its use")?;
    assert!(said.x + said.width < label.x);
    Ok(())
}

#[test]
fn what_is_said_is_as_wide_as_its_words_up_to_a_width_at_which_they_wrap() -> Result {
    let long = "word ".repeat(40);
    let mut heights = Vec::new();
    for says in ["4", long.as_str()] {
        let thing = told(text("thing"), Some(says));
        let (said, thing) = rested(below(300.0, thing), "thing", says)?;
        assert!((said.center_x() - thing.center_x()).abs() < 1.0);
        assert!(said.width < extent::L);
        heights.push(said.height);
    }
    // the long one stands on more lines than the digit
    assert!(heights[0] < heights[1]);
    Ok(())
}

#[test]
fn what_is_said_breaks_within_a_word_that_is_wider_than_its_box() -> Result {
    let long = "word".repeat(40);
    let mut heights = Vec::new();
    for says in ["4", long.as_str()] {
        let thing = told(text("thing"), Some(says));
        let (said, _) = rested(below(300.0, thing), "thing", says)?;
        assert!(said.width < extent::L, "{}", said.width);
        heights.push(said.height);
    }
    // the word stands on more lines than the digit
    assert!(heights[0] < heights[1]);
    Ok(())
}
