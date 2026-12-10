//! What scrolls and holds the wheel: at its end too, while it has more than is in view.

use iced::event::Status;
use iced::mouse::ScrollDelta;
use iced::widget::{column, container, scrollable, text};
use iced::{Element, Widget};
use polaroid_iced::hold;

use super::simulator;

/// One notch of the wheel, up.
const UP: ScrollDelta = ScrollDelta::Lines { x: 0.0, y: 1.0 };

/// Returns `lines` lines that scroll in a height of 100 and hold the wheel.
fn held<'a>(lines: usize) -> Element<'a, ()> {
    let lines = (0..lines).map(|line| text(line.to_string()).boxed());
    container(hold(scrollable(column(lines))))
        .height(100)
        .boxed()
}

#[test]
fn what_scrolls_takes_the_wheel_over_it_at_its_end_too() {
    let mut simulator = simulator(held(40));
    // the first line is in view, which is its upper end: iced's scrollable leaves a notch up
    simulator.point_at((8.0, 20.0));
    assert_eq!(simulator.scroll(UP), Status::Captured);
    simulator.point_at((8.0, 500.0));
    assert_eq!(simulator.scroll(UP), Status::Ignored);
}

#[test]
fn what_is_all_in_view_leaves_the_wheel_to_what_it_lies_on() {
    let mut simulator = simulator(held(2));
    simulator.point_at((8.0, 20.0));
    assert_eq!(simulator.scroll(UP), Status::Ignored);
}
