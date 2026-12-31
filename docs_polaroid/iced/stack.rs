//! A card dragged onto another under a simulator: stacked once it rested there, or else moved.

use std::time::Duration;

use iced::widget::{container, text};
use iced::{Fill, Point, Rectangle, Size, Vector, Widget};
use polaroid_iced::theme::{self, Scheme};
use polaroid_iced::{Told, View, board, card};

use super::{Result, drag, frame, is_alike, left, now, shot, simulator};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Stacked(u32, u32),
    Moved(u32, Vector),
}

/// Returns a board of cards 0 to 2 in a row, 100 wide and 150 apart from 100 on, of which the
/// first two stack with each other and none with card 2.
fn stacking() -> impl Widget<Message> {
    let cards = (0..3).map(|key| {
        let corner = Point::new(100.0 + 150.0 * key as f32, 100.0);
        card(key, Rectangle::new(corner, Size::new(100.0, 100.0)))
    });
    board(
        cards,
        |_| {
            container(text(""))
                .width(Fill)
                .height(Fill)
                .style(theme::container::card)
                .boxed()
        },
        |told| match told {
            Told::Stacked(dragged, under) => {
                (under != 2).then_some(Message::Stacked(dragged, under))
            }
            Told::Moved(key, by) => Some(Message::Moved(key, by)),
            _ => None,
        },
    )
    .view(Some(View::default()))
}

/// Drags card 0 by the place `y` down the window `by` to the right, and holds it there for half a
/// second if told to rest. Two presses at one place are a double press, which drags nothing.
fn carry<'a>(
    simulator: &mut iced_test::Simulator<'a, Message>,
    y: f32,
    by: f32,
    rests: bool,
) {
    drag(simulator, (150.0, y), &[(150.0 + by, y)], false);
    if rests {
        let start = now();
        simulator.simulate([
            frame(start),
            frame(start + Duration::from_millis(500)),
        ]);
    }
}

#[test]
fn a_card_let_go_on_one_it_rested_on_and_stacks_with_is_stacked_and_else_it_is_moved() -> Result {
    let mut simulator = simulator(stacking());
    let theme = theme::light();
    let window = Scheme::of(&theme).surface;

    // most of card 0 lies on card 1: before it has rested there nothing shows, then a halo does
    carry(&mut simulator, 120.0, 140.0, false);
    let drawn = shot(&mut simulator, &theme, "stack-held")?;
    assert!(is_alike(drawn.at(358.0, 150.0), window));
    carry(&mut simulator, 150.0, 140.0, true);
    let drawn = shot(&mut simulator, &theme, "stack-rested")?;
    assert!(!is_alike(drawn.at(358.0, 150.0), window));
    simulator.simulate([left(false)]);

    // let go there at once, on card 2 after a rest, and with under half of it on card 1
    for (y, by, rests) in [
        (120.0, 140.0, false),
        (150.0, 290.0, true),
        (120.0, 80.0, true),
    ] {
        carry(&mut simulator, y, by, rests);
        simulator.simulate([left(false)]);
    }

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    let moved = |by| Message::Moved(0, Vector::new(by, 0.0));
    assert_eq!(
        told,
        [
            Message::Stacked(0, 1),
            moved(140.0),
            moved(290.0),
            moved(80.0)
        ]
    );
    Ok(())
}
