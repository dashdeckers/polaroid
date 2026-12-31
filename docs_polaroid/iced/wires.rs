//! The wires of a board under a simulator: dragged between ports, unwired, and where drawn.

use iced::mouse::ScrollDelta;
use iced::widget::{button, container, space, text};
use iced::{Event, Fill, Point, Rectangle, Size, Vector, Widget, mouse};
use polaroid_iced::theme::{self, Scheme};
use polaroid_iced::{Told, View, Wire, board, card};

use super::{Result, drag, is_alike, shot, simulator};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Wired(Wire<u32>),
    Unwired(u32, usize),
    Moved(u32, Vector),
    Pressed(u32),
}

/// The wire from the output of card 1 to the input of card 2.
const WIRE: Wire<u32> = Wire {
    from: (1, 0),
    to: (2, 0),
};

/// Returns a board of cards 1 and 2, level and 200 apart, a small card 3 between them, and
/// `wires`: each of the two has an input and an output `below` its top, and a button at its top.
fn wired(
    below: f32,
    wires: impl IntoIterator<Item = Wire<u32>>,
) -> impl Widget<Message> {
    let large = |key, x| {
        card(
            key,
            Rectangle::new(Point::new(x, 100.0), Size::new(100.0, 100.0)),
        )
        .inputs([below])
        .outputs([below])
    };
    let small = card(
        3,
        Rectangle::new(Point::new(220.0, 140.0), Size::new(20.0, 20.0)),
    );
    board(
        [
            large(1, 100.0),
            large(2, 400.0),
            small,
        ],
        |&key| {
            let press = button(text!("press {key}"))
                .width(Fill)
                .on_press(Message::Pressed(key));
            container(press)
                .width(Fill)
                .height(Fill)
                .style(theme::container::card)
                .boxed()
        },
        |told| match told {
            Told::Wired(wire) => Some(Message::Wired(wire)),
            Told::Unwired(key, input) => Some(Message::Unwired(key, input)),
            Told::Moved(key, by) => Some(Message::Moved(key, by)),
            _ => None,
        },
    )
    .view(Some(View::default()))
    .wires(wires)
}

/// Presses and lets go of the right button at a point.
fn right<'a, Message: 'a>(
    simulator: &mut iced_test::Simulator<'a, Message>,
    at: Point,
) {
    simulator.point_at(at);
    simulator.simulate(
        [
            mouse::Event::ButtonPressed(mouse::Button::Right),
            mouse::Event::ButtonReleased(mouse::Button::Right),
        ]
        .map(Event::Mouse),
    );
}

#[test]
fn a_wire_is_dragged_from_an_output_to_an_input_of_another_card_and_a_right_press_unwires() {
    let mut simulator = simulator(wired(50.0, []));
    drag(&mut simulator, (204.0, 153.0), &[(400.0, 150.0)], true);
    // let go on no input, or on an input of its own card, a wire is nothing
    drag(&mut simulator, (200.0, 150.0), &[(300.0, 300.0)], true);
    drag(&mut simulator, (200.0, 150.0), &[(100.0, 150.0)], true);
    // a right press on an input unwires it, and elsewhere on a card it tells nothing
    right(&mut simulator, Point::new(400.0, 150.0));
    right(&mut simulator, Point::new(450.0, 170.0));

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(
        told,
        [
            Message::Wired(WIRE),
            Message::Unwired(2, 0)
        ]
    );
}

#[test]
fn a_drag_from_an_input_moves_nothing() {
    let mut simulator = simulator(wired(50.0, []));
    drag(&mut simulator, (400.0, 150.0), &[(460.0, 150.0)], true);
    assert_eq!(
        simulator
            .into_messages()
            .count(),
        0
    );
}

#[test]
fn a_port_is_no_smaller_to_a_press_on_the_screen_when_it_is_zoomed_far_out() {
    // fifteen steps out the output of card 1 lies at (47.9, 35.9), and what is pressed is 5 below
    let far = ScrollDelta::Lines { x: 0.0, y: -15.0 };
    let mut below = simulator(wired(50.0, []));
    below.point_at(Point::ORIGIN);
    below.scroll(far);
    drag(&mut below, (47.9, 40.9), &[(95.8, 40.9)], true);
    let told: Vec<_> = below
        .into_messages()
        .collect();
    assert_eq!(told, [Message::Wired(WIRE)]);

    // of two inputs within reach the nearest is the one, here the second, at (95.8, 38.3)
    let bounds = Rectangle::new(Point::new(100.0, 100.0), Size::new(100.0, 100.0));
    let cards = [
        card(1, bounds).outputs([50.0]),
        card(2, bounds + Vector::new(300.0, 0.0)).inputs([40.0, 60.0]),
    ];
    let mut near = simulator(
        board(
            cards,
            |_| space().boxed(),
            |told| match told {
                Told::Wired(wire) => Some(Message::Wired(wire)),
                _ => None,
            },
        )
        .view(Some(View::default())),
    );
    near.point_at(Point::ORIGIN);
    near.scroll(far);
    drag(&mut near, (47.9, 35.9), &[(95.8, 37.3)], true);
    let told: Vec<_> = near
        .into_messages()
        .collect();
    let second = Wire {
        from: (1, 0),
        to: (2, 1),
    };
    assert_eq!(told, [Message::Wired(second)]);
}

#[test]
fn a_press_on_a_port_is_not_given_to_what_the_card_holds() {
    // the ports lie on the buttons, which fill the tops of their cards
    let mut simulator = simulator(wired(15.0, []));
    for x in [103.0, 150.0] {
        simulator.point_at(Point::new(x, 115.0));
        simulator.simulate(iced_test::simulator::click());
    }
    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Message::Pressed(1)]);
}

#[test]
fn a_wire_is_drawn_between_its_ports_under_the_cards_and_follows_a_card_that_is_dragged() -> Result
{
    let mut simulator = simulator(wired(50.0, [WIRE]));
    let theme = theme::light();
    let scheme = Scheme::of(&theme);
    let (ink, window) = (scheme.outline, scheme.surface);

    // level from the output of card 1 to the input of card 2, and hidden where card 3 lies
    let drawn = shot(&mut simulator, &theme, "wires-given")?;
    assert!(is_alike(drawn.at(300.0, 150.0), ink) && is_alike(drawn.at(300.0, 200.0), window));
    assert!(!is_alike(drawn.at(230.0, 150.0), ink));
    assert!(is_alike(drawn.at(197.0, 150.0), ink) && is_alike(drawn.at(403.0, 150.0), ink));

    // card 2 dragged 100 down takes its port and its end of the wire along
    drag(&mut simulator, (450.0, 180.0), &[(450.0, 280.0)], false);
    let drawn = shot(&mut simulator, &theme, "wires-dragged")?;
    assert!(is_alike(drawn.at(300.0, 200.0), ink) && is_alike(drawn.at(300.0, 150.0), window));
    assert!(is_alike(drawn.at(403.0, 250.0), ink));

    // let go and not moved by the window, the card is back where it was given, and so the wire
    simulator.simulate([super::left(false)]);
    let drawn = shot(&mut simulator, &theme, "wires-let-go")?;
    assert!(is_alike(drawn.at(300.0, 150.0), ink) && is_alike(drawn.at(300.0, 200.0), window));
    Ok(())
}

#[test]
fn the_wires_are_drawn_anew_when_the_view_moves_and_when_the_theme_is_another() -> Result {
    let mut simulator = simulator(wired(50.0, [WIRE]));
    let (light, dark) = (theme::light(), theme::dark());
    let drawn = shot(&mut simulator, &light, "wires-light")?;
    assert!(is_alike(drawn.at(300.0, 150.0), Scheme::of(&light).outline));

    // panned 50 down by a drag of the background
    drag(&mut simulator, (20.0, 20.0), &[(20.0, 70.0)], true);
    let drawn = shot(&mut simulator, &light, "wires-panned")?;
    assert!(is_alike(drawn.at(300.0, 200.0), Scheme::of(&light).outline));
    assert!(is_alike(drawn.at(300.0, 150.0), Scheme::of(&light).surface));

    let drawn = shot(&mut simulator, &dark, "wires-dark")?;
    assert!(is_alike(drawn.at(300.0, 200.0), Scheme::of(&dark).outline));
    Ok(())
}
