//! What an event costs on a board of 300 boxes: counted as cards built and messages told.

use std::cell::Cell;

use iced::mouse::ScrollDelta;
use iced::widget::{container, text};
use iced::{Event, Fill, Point, Rectangle, Size, Vector, Widget, mouse};
use iced_test::Simulator;
use polaroid_iced::{Told, View, Wire, board, card, theme};

use super::{drag, left, moved, simulator};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Moved(usize, Vector),
    Resized(usize, Size),
    Viewed(View),
}

/// Returns a board of 300 boxes, 100 wide and 150 apart in a grid twenty wide, each wired to
/// the next and resizable, which counts each box it builds: 24 of them reach into the window.
fn boxes(built: &Cell<usize>) -> impl Widget<Message> + '_ {
    let cards = (0..300).map(|key| {
        let corner = Point::new((key % 20) as f32 * 150.0, (key / 20) as f32 * 150.0);
        card(key, Rectangle::new(corner, Size::new(100.0, 100.0)))
            .inputs([50.0])
            .outputs([50.0])
            .resizable(Size::new(50.0, 50.0))
    });
    let wires = (0..299).map(|key| Wire {
        from: (key, 0),
        to: (key + 1, 0),
    });
    board(
        cards,
        move |key| {
            built.set(built.get() + 1);
            container(text!("box {key}"))
                .width(Fill)
                .height(Fill)
                .style(theme::container::card)
                .boxed()
        },
        |told| match told {
            Told::Moved(key, by) => Some(Message::Moved(key, by)),
            Told::Resized(key, size) => Some(Message::Resized(key, size)),
            Told::Viewed(view) => Some(Message::Viewed(view)),
            _ => None,
        },
    )
    .view(Some(View::default()))
    .wires(wires)
}

/// Returns the messages told since the last time, and how many cards were built since then.
fn cost(
    simulator: &mut Simulator<'_, Message>,
    built: &Cell<usize>,
) -> (Vec<Message>, usize) {
    let told = simulator
        .drain()
        .collect();
    (told, built.replace(0))
}

/// Returns twenty points a step apart, from `from` on.
fn steps(
    from: (f32, f32),
    step: (f32, f32),
) -> Vec<(f32, f32)> {
    (1..=20)
        .map(|nth| (from.0 + nth as f32 * step.0, from.1 + nth as f32 * step.1))
        .collect()
}

#[test]
fn a_view_builds_the_boxes_in_view_and_not_the_300() {
    let built = Cell::new(0);
    let mut simulator = simulator(boxes(&built));
    assert_eq!(cost(&mut simulator, &built), (vec![], 24));
}

#[test]
fn a_move_of_the_cursor_tells_nothing_and_builds_no_box() {
    let built = Cell::new(0);
    let mut simulator = simulator(boxes(&built));
    built.set(0);
    // across boxes, their ports and grips, and the room between them
    for (x, y) in steps((0.0, 40.0), (37.0, 23.0)) {
        let position = Point::new(x, y);
        simulator.point_at(position);
        simulator.simulate([Event::Mouse(
            mouse::Event::CursorMoved { position },
        )]);
    }
    assert_eq!(cost(&mut simulator, &built), (vec![], 0));
}

#[test]
fn a_box_dragged_is_one_message_at_its_release_and_builds_no_box() {
    let built = Cell::new(0);
    let mut simulator = simulator(boxes(&built));
    built.set(0);
    drag(
        &mut simulator,
        (50.0, 20.0),
        &steps((50.0, 20.0), (2.0, 1.0)),
        false,
    );
    assert_eq!(cost(&mut simulator, &built), (vec![], 0));

    simulator.simulate([left(false)]);
    let moved = Message::Moved(0, Vector::new(40.0, 20.0));
    assert_eq!(cost(&mut simulator, &built), (vec![moved], 0));
}

#[test]
fn a_corner_dragged_is_one_message_at_its_release_and_builds_no_box_while_it_is_held() {
    let built = Cell::new(0);
    let mut simulator = simulator(boxes(&built));
    built.set(0);
    drag(
        &mut simulator,
        (95.0, 95.0),
        &steps((95.0, 95.0), (1.0, 1.0)),
        false,
    );
    assert_eq!(cost(&mut simulator, &built), (vec![], 0));

    // let go, the boxes in view are laid out as they are given, once
    simulator.simulate([left(false)]);
    let resized = Message::Resized(0, Size::new(120.0, 120.0));
    assert_eq!(cost(&mut simulator, &built), (vec![resized], 24));
}

#[test]
fn a_pan_builds_boxes_when_it_brings_some_in_and_is_one_message_as_a_turn_of_the_wheel_is() {
    let built = Cell::new(0);
    let mut simulator = simulator(boxes(&built));
    built.set(0);
    drag(
        &mut simulator,
        (120.0, 120.0),
        &steps((120.0, 120.0), (0.5, 0.5)),
        false,
    );
    assert_eq!(cost(&mut simulator, &built), (vec![], 0));

    // a step further up brings a row in: the thirty boxes then in view are built, once
    moved(&mut simulator, (120.0, 60.0));
    assert_eq!(cost(&mut simulator, &built), (vec![], 30));
    simulator.simulate([left(false)]);
    let view = |pan| Message::Viewed(View { pan, zoom: 1.0 });
    let panned = view(Vector::new(0.0, -60.0));
    assert_eq!(cost(&mut simulator, &built), (vec![panned], 0));

    simulator.scroll(ScrollDelta::Lines { x: 0.0, y: 0.0 });
    let (told, built) = cost(&mut simulator, &built);
    assert!(matches!(told[..], [Message::Viewed(_)]) && built == 0);
}
