//! What aims, under a simulator: it tells where a right press is, and takes none.

use iced::widget::{mouse_area, space};
use iced::{Event, Point, mouse};
use polaroid_iced::aim;

use super::{drag, simulator};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Aimed(Point),
    Left,
    Right,
}

#[test]
fn what_aims_tells_where_a_right_press_is_before_what_it_holds_hears_of_the_press() {
    let held = mouse_area(
        space()
            .width(100)
            .height(100),
    )
    .on_press(Message::Left)
    .on_right_press(Message::Right);
    let mut simulator = simulator(aim(held, Message::Aimed));
    let at = Point::new(30.0, 40.0);
    simulator.point_at(at);
    simulator.simulate([Event::Mouse(
        mouse::Event::ButtonPressed(mouse::Button::Right),
    )]);
    drag(&mut simulator, (30.0, 40.0), &[], true);
    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(
        told,
        [
            Message::Aimed(at),
            Message::Right,
            Message::Left
        ]
    );
}
