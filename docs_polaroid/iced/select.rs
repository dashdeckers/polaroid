//! The selection of a board under a simulator: a press, Shift and a press or a box, and a drag.

use iced::keyboard::{self, Modifiers};
use iced::widget::{button, container, text};
use iced::{Event, Fill, Point, Rectangle, Size, Vector, Widget, mouse};
use polaroid_iced::theme::{self, Scheme};
use polaroid_iced::{Told, View, Wire, board, card};

use super::{Result, drag, is_alike, shot, simulator};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Selected(Vec<u32>),
    Moved(u32, Vector),
    Wired(Wire<u32>),
    Menu(Point),
    Pressed(u32),
}

/// Returns a board of cards 0 to 3 in a row, 100 wide and 150 apart from 100 on, those of
/// `selected` selected, each a sheet of paper named by its key, an input and an output 20 below
/// its top.
fn selecting(selected: &'static [u32]) -> impl Widget<Message> {
    let cards = (0..4).map(|key| {
        let corner = Point::new(100.0 + 150.0 * key as f32, 100.0);
        card(key, Rectangle::new(corner, Size::new(100.0, 100.0)))
            .inputs([20.0])
            .outputs([20.0])
            .selected(selected.contains(&key))
    });
    board(
        cards,
        |key| {
            container(text!("card {key}"))
                .width(Fill)
                .height(Fill)
                .style(theme::container::card)
                .boxed()
        },
        |told| match told {
            Told::Selected(keys) => Some(Message::Selected(keys)),
            Told::Moved(key, by) => Some(Message::Moved(key, by)),
            Told::Wired(wire) => Some(Message::Wired(wire)),
            Told::Menu(at) => Some(Message::Menu(at)),
            _ => None,
        },
    )
    .view(Some(View::default()))
}

/// Holds Shift down, or lets it go.
fn shift<'a, Message: 'a>(
    simulator: &mut iced_test::Simulator<'a, Message>,
    is_held: bool,
) {
    let held = match is_held {
        true => Modifiers::SHIFT,
        false => Modifiers::empty(),
    };
    simulator.simulate([Event::Keyboard(
        keyboard::Event::ModifiersChanged(held),
    )]);
}

#[test]
fn a_press_on_a_card_selects_it_alone_and_a_click_on_one_of_the_selected_ones_too() {
    let mut pressing = simulator(selecting(&[1, 2]));
    drag(&mut pressing, (150.0, 150.0), &[], true);
    drag(&mut pressing, (300.0, 150.0), &[], true);
    let told: Vec<_> = pressing
        .into_messages()
        .collect();
    assert_eq!(
        told,
        [
            Message::Selected(vec![0]),
            Message::Selected(vec![1])
        ]
    );

    let mut dragging = simulator(selecting(&[1, 2]));
    drag(&mut dragging, (300.0, 150.0), &[(340.0, 150.0)], true);
    let told: Vec<_> = dragging
        .into_messages()
        .collect();
    assert_eq!(
        told,
        [Message::Moved(
            1,
            Vector::new(40.0, 0.0)
        )]
    );
}

#[test]
fn a_press_that_a_card_takes_selects_and_raises_the_card_too() {
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(100.0, 100.0));
    let pile = || {
        let cards = [
            card(1, bounds),
            card(2, bounds + Vector::new(50.0, 0.0)),
        ];
        board(
            cards,
            |&key| {
                let press = button(text!("press {key}")).on_press(Message::Pressed(key));
                container(press)
                    .width(Fill)
                    .height(Fill)
                    .align_bottom(Fill)
                    .boxed()
            },
            |told| match told {
                Told::Selected(keys) => Some(Message::Selected(keys)),
                _ => None,
            },
        )
        .view(Some(View::default()))
    };
    let mut simulator = simulator(pile());
    // on the button of the first card, left of the second
    drag(&mut simulator, (25.0, 90.0), &[], true);
    let told: Vec<_> = simulator
        .drain()
        .collect();
    assert_eq!(
        told,
        [
            Message::Selected(vec![1]),
            Message::Pressed(1)
        ]
    );

    // the first is on top where the two buttons overlap
    let mut simulator = simulator.rebuild(pile());
    drag(&mut simulator, (55.0, 90.0), &[], true);
    assert_eq!(
        simulator
            .into_messages()
            .last(),
        Some(Message::Pressed(1))
    );
}

#[test]
fn a_press_on_a_port_selects_nothing() {
    let mut simulator = simulator(selecting(&[0, 3]));
    // from the output of card 1 to the input of card 2, neither of them selected
    drag(&mut simulator, (350.0, 120.0), &[(400.0, 120.0)], true);
    // a click on the input of card 3, one of the two that are selected
    drag(&mut simulator, (550.0, 120.0), &[], true);

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    let wire = Wire {
        from: (1, 0),
        to: (2, 0),
    };
    assert_eq!(told, [Message::Wired(wire)]);
}

#[test]
fn a_press_with_shift_selects_a_card_or_lets_it_go() {
    let mut simulator = simulator(selecting(&[1]));
    shift(&mut simulator, true);
    // card 0 is not selected and card 1 is
    drag(&mut simulator, (150.0, 150.0), &[], true);
    drag(&mut simulator, (300.0, 150.0), &[], true);

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(
        told,
        [
            Message::Selected(vec![0, 1]),
            Message::Selected(vec![])
        ]
    );
}

#[test]
fn a_box_dragged_with_shift_from_no_card_adds_the_cards_it_touches() {
    let mut simulator = simulator(selecting(&[3]));
    shift(&mut simulator, true);
    // from above card 0 into card 1, which it only touches
    drag(&mut simulator, (80.0, 80.0), &[(260.0, 120.0)], true);
    // one that touches no card not selected yet tells nothing
    drag(&mut simulator, (540.0, 80.0), &[(600.0, 120.0)], true);

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(
        told,
        [Message::Selected(vec![
            0, 1, 3
        ])]
    );
}

#[test]
fn a_click_on_no_card_lets_all_go_and_a_pan_does_not() {
    let mut simulator = simulator(selecting(&[1, 2]));
    drag(&mut simulator, (50.0, 300.0), &[(90.0, 320.0)], true);
    drag(&mut simulator, (50.0, 300.0), &[], true);

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Message::Selected(vec![])]);
}

#[test]
fn the_selected_cards_go_along_with_one_of_them_that_is_dragged_and_one_move_is_told() {
    let mut simulator = simulator(selecting(&[1, 2]));
    let mut lies = |label: &str| {
        simulator
            .find(label)
            .map(|found| found.bounds().x)
            .unwrap_or(f32::NAN)
    };
    let was = [0, 1, 2].map(|key| lies(&format!("card {key}")));

    drag(&mut simulator, (300.0, 150.0), &[(340.0, 150.0)], false);
    let mut lies = |label: &str| {
        simulator
            .find(label)
            .map(|found| found.bounds().x)
            .unwrap_or(f32::NAN)
    };
    let is = [0, 1, 2].map(|key| lies(&format!("card {key}")));
    assert_eq!(
        is,
        [
            was[0],
            was[1] + 40.0,
            was[2] + 40.0
        ]
    );

    simulator.simulate([super::left(false)]);
    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(
        told,
        [Message::Moved(
            1,
            Vector::new(40.0, 0.0)
        )]
    );
}

#[test]
fn a_halo_tints_what_lies_around_a_selected_card() -> Result {
    let mut simulator = simulator(selecting(&[1]));
    let theme = theme::light();
    let window = Scheme::of(&theme).surface;
    let drawn = shot(&mut simulator, &theme, "select-halo")?;
    // left of card 1, which is selected, and as far left of card 0, which is not
    assert!(!is_alike(drawn.at(242.0, 150.0), window));
    assert!(is_alike(drawn.at(92.0, 150.0), window));
    Ok(())
}

#[test]
fn a_right_press_on_the_background_or_on_a_selected_card_tells_where_to_open_a_menu() {
    let mut simulator = simulator(selecting(&[1]));
    // the cards are panned ten right and twenty down, so a point of the board is another of theirs
    drag(&mut simulator, (50.0, 50.0), &[(60.0, 70.0)], true);
    let right = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
    // the background, card 1, which is selected, and card 0, which is not
    for at in [
        (50.0, 50.0),
        (300.0, 150.0),
        (150.0, 150.0),
    ] {
        simulator.point_at(Point::from(at));
        simulator.simulate([right.clone()]);
    }
    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    let menus = [
        Message::Menu(Point::new(40.0, 30.0)),
        Message::Menu(Point::new(290.0, 130.0)),
    ];
    assert_eq!(told, menus);
}
