//! One of two drawings under a simulator: the first while it has the room across.

use iced::widget::{column, container, row, text};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::{either, field, fitted};

use super::{Result, simulator};

#[test]
fn either_shows_the_first_where_the_width_it_is_given_holds_it_and_else_the_other() -> Result {
    let drawn = |width: f32| container(either(text("first"), text("other"))).width(width);
    let mut wide = simulator::<()>(drawn(200.0));
    assert!(
        wide.find("first")
            .is_ok()
            && wide
                .find("other")
                .is_err()
    );
    let mut narrow = simulator::<()>(drawn(10.0));
    assert!(
        narrow
            .find("first")
            .is_err()
            && narrow
                .find("other")
                .is_ok()
    );
    Ok(())
}

#[test]
fn a_value_of_code_gives_way_lightly_before_the_other_is_shown() -> Result {
    // how wide the value `held` is drawn on a line of this width, where its line is shown
    let given = |held: &'static str, width: f32| -> Option<f32> {
        let line = row![
            text("("),
            fitted::<()>("", held, Tone::Given)
        ];
        let mut window = simulator(container(either(line, text("other"))).width(width));
        let value = window
            .find(held)
            .ok()?;
        Some(value.bounds().width)
    };
    let long = "a_name_of_forty_letters_in_all_to_be_cut";
    let (whole, bracket) = (
        given(long, 700.0).ok_or("it is shown whole")?,
        simulator::<()>(text("("))
            .find("(")?
            .bounds()
            .width,
    );
    // by a quarter of itself, and by no more
    for (part, is_shown) in [
        (0.9, true),
        (0.76, true),
        (0.74, false),
    ] {
        let drawn = given(long, bracket + part * whole);
        assert_eq!(drawn.is_some(), is_shown);
        assert!(drawn.is_none_or(|drawn| (drawn - part * whole).abs() < 0.1));
    }
    // one of twelve letters is whole, or its line is not shown
    let short = "twelve_signs";
    let whole = given(short, 700.0).ok_or("it is shown whole")?;
    assert_eq!(given(short, bracket + whole + 0.1), Some(whole));
    assert_eq!(given(short, bracket + 0.9 * whole), None);
    Ok(())
}

#[test]
fn the_other_is_shown_whatever_the_room_where_it_is_chosen() -> Result {
    let drawn = |is_other| container(either(text("first"), text("other")).other(is_other));
    let mut window = simulator::<()>(drawn(false).width(200));
    window.find("first")?;
    // the tree is the one the room chose in
    let mut window = window.rebuild(drawn(true).width(200));
    assert!(
        window
            .find("first")
            .is_err()
    );
    window.find("other")?;
    Ok(())
}

#[test]
fn what_holds_the_focus_stays_as_it_is_drawn_until_it_is_left() -> Result {
    let drawn = |held: &str| {
        let first = fitted::<()>("first", held, Tone::Given).on_input(|_| ());
        column![
            field("beside", "", Tone::Given).on_input(|_| ()),
            container(either(first, text("other"))).width(60)
        ]
    };
    let mut simulator = simulator(drawn(""));
    simulator.click("first")?;
    // what was typed is wider than the room, and the field it was typed into stays
    let mut simulator = simulator.rebuild(drawn("more than its room holds"));
    assert!(
        simulator
            .find("other")
            .is_err()
    );
    // it gives way to the room it has, and follows its caret there
    let held = simulator.find("more than its room holds")?;
    assert_eq!(held.bounds().width, 60.0);
    simulator.click("beside")?;
    assert!(
        simulator
            .find("other")
            .is_ok()
    );
    Ok(())
}
