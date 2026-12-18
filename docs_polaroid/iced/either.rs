//! One of two drawings under a simulator: the first while it has the room across.

use iced::widget::{column, container, text};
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
    simulator.click("beside")?;
    assert!(
        simulator
            .find("other")
            .is_ok()
    );
    Ok(())
}
