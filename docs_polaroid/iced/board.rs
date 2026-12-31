//! The board under a simulator: which cards are built, who takes a press, drags, pans and zooms.

use std::cell::Cell;
use std::time::Duration;

use iced::keyboard::key::Named;
use iced::keyboard::{self, Modifiers};
use iced::mouse::ScrollDelta;
use iced::widget::{button, column, container, pick_list, scrollable, space, text, text_input};
use iced::{Event, Fill, Point, Rectangle, Size, Vector, Widget, window};
use iced_test::selector::id;
use polaroid_iced::theme::{self, Scheme};
use polaroid_iced::{Board, Told, View, board, card};

use super::kit::Shot;
use super::{Result, drag, frame, is_alike, left, moved, now, pressed, shot, simulator};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    Moved(u32, Vector),
    Viewed(View),
    Named(u32, String),
    Pressed(u32),
    Picked(&'static str),
    Released(Option<(Point, Option<u32>)>),
}

/// The side of a card of a scene, and how far its corner is from the next one's.
const SIDE: f32 = 100.0;
const APART: f32 = 150.0;

/// Returns the corner of the card of `key` in a grid twenty wide.
fn corner(key: u32) -> Point {
    Point::new((key % 20) as f32 * APART, (key / 20) as f32 * APART)
}

/// Returns a board of `keys` in a grid: each a button and a name to type, counted as it is built.
fn scene<'a>(
    keys: impl IntoIterator<Item = u32>,
    built: &'a Cell<usize>,
) -> Board<'a, u32, Message> {
    let cards = keys
        .into_iter()
        .map(|key| card(key, Rectangle::new(corner(key), Size::new(SIDE, SIDE))));
    board(
        cards,
        move |&key| {
            built.set(built.get() + 1);
            let name = text_input("name", "")
                .id(format!("name {key}"))
                .on_input(move |name| Message::Named(key, name));
            let press = button(text!("press {key}")).on_press(Message::Pressed(key));
            container(iced::widget::column![press, name])
                .width(Fill)
                .height(Fill)
                .boxed()
        },
        |told| match told {
            Told::Moved(key, by) => Some(Message::Moved(key, by)),
            Told::Viewed(view) => Some(Message::Viewed(view)),
            _ => None,
        },
    )
    .view(Some(View::default()))
}

#[test]
fn only_the_cards_in_view_are_built_and_one_more_when_a_pan_brings_it_in() {
    let built = Cell::new(0);
    let mut simulator = simulator(scene(0..300, &built));
    // six columns and four rows of the grid reach into a window of 800 by 600
    assert_eq!(built.get(), 24);

    built.set(0);
    drag(&mut simulator, (120.0, 120.0), &[(110.0, 120.0)], true);
    assert_eq!(built.get(), 0);

    // a pan that brings a row in builds the cards in view again, the new ones among them
    drag(&mut simulator, (120.0, 120.0), &[(120.0, 60.0)], true);
    assert_eq!(built.get(), 30);
    let mut is_built = |label: &str| {
        simulator
            .find(label)
            .is_ok()
    };
    assert!(is_built("press 80") && !is_built("press 100"));
}

#[test]
fn a_card_dragged_is_told_once_at_its_release_how_far() {
    let built = Cell::new(0);
    let mut simulator = simulator(scene(0..2, &built));
    drag(
        &mut simulator,
        (50.0, 80.0),
        &[(60.0, 80.0), (90.0, 100.0)],
        false,
    );
    assert_eq!(
        simulator
            .drain()
            .count(),
        0
    );
    simulator.simulate([left(false)]);

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(
        told,
        [Message::Moved(
            0,
            Vector::new(40.0, 20.0)
        )]
    );
}

#[test]
fn a_press_let_go_where_it_was_made_moves_nothing() {
    let built = Cell::new(0);
    let mut simulator = simulator(scene(0..2, &built));
    drag(&mut simulator, (50.0, 80.0), &[(52.0, 81.0)], true);

    assert_eq!(
        simulator
            .into_messages()
            .count(),
        0
    );
}

#[test]
fn a_card_pressed_twice_in_a_row_on_what_it_holds_is_told_and_drags_nothing() {
    let cards = [card(
        7,
        Rectangle::new(Point::ORIGIN, Size::new(SIDE, SIDE)),
    )];
    let told = board(
        cards,
        |_| text("still").boxed(),
        |told| match told {
            Told::Moved(key, by) => Some(Message::Moved(key, by)),
            Told::Pressed(key) => Some(Message::Pressed(key)),
            _ => None,
        },
    )
    .view(Some(View::default()));
    let mut simulator = simulator(told);
    drag(&mut simulator, (50.0, 80.0), &[], true);
    drag(&mut simulator, (50.0, 80.0), &[(90.0, 120.0)], true);

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Message::Pressed(7)]);
}

#[test]
fn a_drag_goes_on_through_a_view_built_in_its_middle() {
    let built = Cell::new(0);
    let mut simulator = simulator(scene(0..2, &built));
    let label = |simulator: &mut iced_test::Simulator<'_, Message>| {
        simulator
            .find("press 0")
            .expect("the card is built")
            .bounds()
            .x
    };
    let given = label(&mut simulator);
    drag(&mut simulator, (50.0, 80.0), &[(90.0, 80.0)], false);

    // an answer arrives: the window builds its view again, with the card where the file has it
    let mut simulator = simulator.rebuild(scene(0..2, &built));
    assert_eq!(label(&mut simulator), given + 40.0);
    let position = Point::new(120.0, 90.0);
    simulator.point_at(position);
    simulator.simulate([
        Event::Mouse(iced::mouse::Event::CursorMoved { position }),
        left(false),
    ]);

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(
        told,
        [Message::Moved(
            0,
            Vector::new(70.0, 10.0)
        )]
    );
}

#[test]
fn what_is_dragged_stays_under_the_cursor_while_the_wheel_pans_or_zooms() -> Result {
    let built = Cell::new(0);
    // the card is pressed and moved, and then the wheel turns with `held` down
    let turned = |held: Modifiers| {
        let mut simulator = simulator(scene(0..2, &built));
        drag(&mut simulator, (50.0, 80.0), &[(90.0, 100.0)], false);
        simulator.simulate([Event::Keyboard(
            keyboard::Event::ModifiersChanged(held),
        )]);
        simulator.scroll(ScrollDelta::Lines { x: 0.0, y: -2.0 });
        simulator
    };
    let given = simulator(scene(0..2, &built))
        .find("press 0")?
        .bounds()
        .position();
    for (held, zoom) in [
        (Modifiers::CTRL, 1.0),
        (Modifiers::empty(), 1.1_f32.powi(-2)),
    ] {
        let mut simulator = turned(held);
        // where the wheel left the cursor, and where it goes after
        for to in [(90.0, 100.0), (120.0, 110.0)] {
            moved(&mut simulator, to);
            let lies = simulator
                .find("press 0")?
                .bounds()
                .position();
            let still = Point::from(to) + (given - Point::new(50.0, 80.0)) * zoom;
            assert!(lies.distance(still) < 0.01, "{lies:?}");
        }
    }
    // let go right after the wheel, it went as far as the cursor did among the cards
    let mut simulator = turned(Modifiers::CTRL);
    simulator.simulate([left(false)]);
    let told = simulator
        .into_messages()
        .last();
    assert_eq!(told, Some(Message::Moved(0, Vector::new(40.0, 100.0))));
    Ok(())
}

#[test]
fn escape_and_the_window_left_end_a_drag_with_nothing_changed() {
    for ends in [
        pressed(Named::Escape, Modifiers::empty()),
        Event::Window(window::Event::Unfocused),
    ] {
        let built = Cell::new(0);
        let mut simulator = simulator(scene(0..2, &built));
        drag(&mut simulator, (50.0, 80.0), &[(90.0, 100.0)], false);
        simulator.simulate([ends]);
        moved(&mut simulator, (95.0, 100.0));
        simulator.simulate([left(false)]);
        assert_eq!(
            simulator
                .into_messages()
                .count(),
            0
        );
    }
}

#[test]
fn a_press_that_a_card_takes_drags_nothing() {
    let built = Cell::new(0);
    let mut simulator = simulator(scene(0..2, &built));
    let Point { x, y } = simulator
        .find("press 1")
        .expect("the card has a button")
        .bounds()
        .center();
    drag(&mut simulator, (x, y), &[(x + 60.0, y)], true);

    assert_eq!(
        simulator
            .into_messages()
            .count(),
        0
    );
}

#[test]
fn a_card_keeps_its_state_when_one_before_it_goes() {
    let built = Cell::new(0);
    let mut simulator = simulator(scene(0..2, &built));
    simulator
        .click(id("name 1"))
        .expect("the second card has a name");

    let mut simulator = simulator.rebuild(scene(1..2, &built));
    simulator.typewrite("x");

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(
        told,
        [Message::Named(
            1,
            "x".to_owned()
        )]
    );
}

/// Returns a board of two cards that lie on each other, each all a button.
fn pile() -> impl Widget<Message> {
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(SIDE, SIDE));
    let cards = [
        card(1, bounds),
        card(2, bounds + Vector::new(SIDE / 2.0, 0.0)),
    ];
    board(
        cards,
        |&key| {
            button(text!("press {key}"))
                .on_press(Message::Pressed(key))
                .width(Fill)
                .height(Fill)
                .boxed()
        },
        |_| None,
    )
    .view(Some(View::default()))
}

#[test]
fn only_the_top_card_under_the_cursor_takes_a_press() {
    let mut simulator = simulator(pile());
    // where the two lie on each other, the later one is on top
    simulator.point_at(Point::new(75.0, 50.0));
    simulator.simulate(iced_test::simulator::click());
    simulator.point_at(Point::new(25.0, 50.0));
    simulator.simulate(iced_test::simulator::click());

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(
        told,
        [
            Message::Pressed(2),
            Message::Pressed(1)
        ]
    );
}

#[test]
fn the_button_let_go_is_told_with_where_on_the_board_it_was_and_the_card_there_and_off_the_board_without()
 {
    let cards = [card(
        0,
        Rectangle::new(corner(0), Size::new(SIDE, SIDE)),
    )];
    let scene = board(
        cards,
        |_| space().boxed(),
        |told| match told {
            Told::Released(over) => Some(Message::Released(over)),
            _ => None,
        },
    )
    .view(Some(View::default()));
    // the board lies 50 points in from the corner of the window, and its card in its own corner
    let mut simulator = simulator(container(scene).padding(50));
    for at in [
        (100.0, 100.0),
        (300.0, 300.0),
        (20.0, 20.0),
        (-20.0, 20.0),
    ] {
        moved(&mut simulator, at);
        simulator.simulate([left(false)]);
    }
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    let on = |at: f32, card| Message::Released(Some((Point::new(at, at), card)));
    assert_eq!(
        told,
        [
            on(50.0, Some(0)),
            on(250.0, None),
            Message::Released(None),
            Message::Released(None)
        ]
    );
}

#[test]
fn a_card_that_is_pressed_comes_to_the_top_and_stays_there() {
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(SIDE, SIDE));
    let pile = || {
        let cards = [
            card(1, bounds),
            card(2, bounds + Vector::new(SIDE / 2.0, 0.0)),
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
            |_| None,
        )
        .view(Some(View::default()))
    };
    let mut simulator = simulator(pile());
    // a press on the first card where it holds nothing, left of the second
    drag(&mut simulator, (25.0, 20.0), &[], true);
    // the window builds its view again, and the first is still on top where the two buttons overlap
    let mut simulator = simulator.rebuild(pile());
    simulator.point_at(Point::new(55.0, 90.0));
    simulator.simulate(iced_test::simulator::click());

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Message::Pressed(1)]);
}

#[test]
fn the_wheel_zooms_about_the_cursor_and_pans_while_ctrl_is_held() {
    let built = Cell::new(0);
    let mut simulator = simulator(scene(0..2, &built));
    let told = |simulator: &mut iced_test::Simulator<'_, Message>| {
        simulator
            .drain()
            .collect::<Vec<_>>()
    };

    let held = Point::new(200.0, 100.0);
    simulator.point_at(held);
    simulator.scroll(ScrollDelta::Lines { x: 0.0, y: 1.0 });
    let [Message::Viewed(zoomed)] = told(&mut simulator)[..] else {
        panic!("the view is told once");
    };
    assert_eq!(zoomed.zoom, 1.1);
    assert_eq!(zoomed.at(held), held);
    assert!(
        zoomed
            .at(Point::ORIGIN)
            .distance(Point::new(18.18, 9.09))
            < 0.01
    );

    for (held, pan) in [
        (Modifiers::CTRL, Vector::new(0.0, 40.0)),
        (Modifiers::CTRL | Modifiers::SHIFT, Vector::new(40.0, 0.0)),
    ] {
        simulator.simulate([Event::Keyboard(
            keyboard::Event::ModifiersChanged(held),
        )]);
        simulator.scroll(ScrollDelta::Lines { x: 0.0, y: 1.0 });
        let [Message::Viewed(panned)] = told(&mut simulator)[..] else {
            panic!("the view is told once");
        };
        assert_eq!((panned.zoom, panned.pan - zoomed.pan), (1.1, pan));
        simulator.scroll(ScrollDelta::Lines { x: 0.0, y: -1.0 });
        told(&mut simulator);
    }
}

#[test]
fn the_wheel_over_a_selected_card_is_the_cards_first() -> Result {
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(SIDE, SIDE));
    for is_selected in [false, true] {
        let cards = [card(0, bounds).selected(is_selected)];
        let long = board(
            cards,
            |_| {
                let lines = (0..40).map(|line| text!("line {line}").boxed());
                scrollable(column(lines)).boxed()
            },
            |told| match told {
                Told::Viewed(view) => Some(Message::Viewed(view)),
                _ => None,
            },
        )
        .view(Some(View::default()));
        let mut simulator = simulator(long);
        simulator.point_at(bounds.center());
        simulator.scroll(ScrollDelta::Lines { x: 0.0, y: -1.0 });
        let start = now();
        simulator.simulate([
            frame(start),
            frame(start + Duration::from_secs(1)),
        ]);
        // the first line is out of view once the lines are scrolled
        let is_scrolled = simulator
            .find("line 0")?
            .visible_bounds()
            .is_none();
        let views = simulator
            .into_messages()
            .count();
        assert_eq!(
            (is_scrolled, views),
            (is_selected, usize::from(!is_selected))
        );
    }
    Ok(())
}

#[test]
fn a_board_shows_its_cards_from_the_view_it_is_given() -> Result {
    let built = Cell::new(0);
    let from = |x, y, zoom| {
        let pan = Vector::new(x, y);
        scene(0..2, &built).view(Some(View { pan, zoom }))
    };
    let lies = |simulator: &mut iced_test::Simulator<'_, Message>| -> Result<Rectangle> {
        Ok(simulator
            .find("press 1")?
            .bounds())
    };
    let mut simulator = simulator(from(0.0, 0.0, 1.0));
    let plain = lies(&mut simulator)?;
    // a drag that no one is told of stands until the window gives its view again
    drag(&mut simulator, (120.0, 120.0), &[(150.0, 160.0)], true);
    let dragged = lies(&mut simulator)?;
    let moved = plain.position() + Vector::new(30.0, 40.0);
    assert!(
        dragged
            .position()
            .distance(moved)
            < 0.01
    );

    let mut simulator = simulator.rebuild(from(10.0, 20.0, 2.0));
    let given = lies(&mut simulator)?;
    let corner = Point::new(10.0 + 2.0 * plain.x, 20.0 + 2.0 * plain.y);
    assert!(
        given
            .position()
            .distance(corner)
            < 0.01
    );
    Ok(())
}

#[test]
fn a_pan_is_told_once_at_its_release_and_a_turn_of_the_wheel_as_it_comes() {
    let built = Cell::new(0);
    let mut simulator = simulator(scene(0..2, &built));
    drag(
        &mut simulator,
        (120.0, 120.0),
        &[(130.0, 120.0), (150.0, 160.0)],
        false,
    );
    assert_eq!(
        simulator
            .drain()
            .count(),
        0
    );
    simulator.simulate([left(false)]);
    simulator.scroll(ScrollDelta::Lines { x: 0.0, y: 1.0 });

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    let [
        Message::Viewed(panned),
        Message::Viewed(zoomed),
    ] = told[..]
    else {
        panic!("each is told once");
    };
    assert_eq!((panned.pan, panned.zoom), (Vector::new(30.0, 40.0), 1.0));
    assert_eq!(zoomed.zoom, 1.1);
}

#[test]
fn a_card_is_drawn_where_the_view_puts_it_as_large_as_it_is_zoomed() -> Result {
    let bounds = Rectangle::new(Point::new(100.0, 100.0), Size::new(SIDE, SIDE));
    let plain = board(
        [card(0, bounds)],
        |_| {
            container(text(""))
                .width(Fill)
                .height(Fill)
                .style(theme::container::card)
                .boxed()
        },
        |_| None,
    )
    .view(Some(View::default()));
    let mut simulator = simulator::<Message>(plain);
    let theme = theme::light();
    let scheme = Scheme::of(&theme);
    let (paper, window) = (scheme.surface_container_low, scheme.surface);

    let drawn = shot(&mut simulator, &theme, "board-given")?;
    assert!(is_alike(drawn.at(150.0, 150.0), paper));
    assert!(is_alike(drawn.at(90.0, 150.0), window) && is_alike(drawn.at(210.0, 150.0), window));

    // zoomed about the window's corner by three steps, it is 1.331 times as far and as large
    simulator.point_at(Point::ORIGIN);
    simulator.scroll(ScrollDelta::Lines { x: 0.0, y: 3.0 });
    let drawn = shot(&mut simulator, &theme, "board-zoomed")?;
    assert!(is_alike(drawn.at(120.0, 200.0), window) && is_alike(drawn.at(140.0, 200.0), paper));
    assert!(is_alike(drawn.at(260.0, 200.0), paper) && is_alike(drawn.at(275.0, 200.0), window));

    drag(&mut simulator, (20.0, 20.0), &[(120.0, 70.0)], true);
    let drawn = shot(&mut simulator, &theme, "board-panned")?;
    assert!(is_alike(drawn.at(220.0, 250.0), window) && is_alike(drawn.at(240.0, 250.0), paper));
    assert!(is_alike(drawn.at(240.0, 170.0), window) && is_alike(drawn.at(240.0, 190.0), paper));
    Ok(())
}

#[test]
fn what_scrolls_in_a_card_shows_its_bar_in_the_card_wherever_the_card_lies() -> Result {
    let drawn = |y: f32, name: &str| -> Result<Shot> {
        let bounds = Rectangle::new(Point::new(100.0, y), Size::new(SIDE, SIDE));
        let view = board(
            [card(0, bounds)],
            |_| {
                scrollable(space().height(4.0 * SIDE))
                    .width(Fill)
                    .height(Fill)
                    .boxed()
            },
            |_| None,
        )
        .view(Some(View {
            pan: Vector::new(0.0, 100.0 - y),
            zoom: 1.0,
        }));
        shot(&mut simulator::<Message>(view), &theme::light(), name)
    };
    let (under, above) = (
        drawn(100.0, "board-bar-under")?,
        drawn(-200.0, "board-bar-above")?,
    );
    // down the right edge of the card, where its bar is, and on under the card
    for y in (102..400).step_by(4) {
        let at = (196.0, y as f32);
        assert!(is_alike(under.at(at.0, at.1), above.at(at.0, at.1)), "{y}");
    }
    Ok(())
}

#[test]
fn what_a_card_opens_is_panned_and_zoomed_with_it() {
    let bounds = Rectangle::new(Point::new(100.0, 100.0), Size::new(2.0 * SIDE, SIDE));
    let picking = board(
        [card(0, bounds)],
        |_| {
            pick_list(None::<&str>, ["filter", "select"], |kind| kind.to_string())
                .on_select(Message::Picked)
                .placeholder("kind")
                .boxed()
        },
        |_| None,
    )
    .view(Some(View::default()));
    let mut simulator = simulator(picking);
    drag(&mut simulator, (20.0, 20.0), &[(70.0, 50.0)], true);
    simulator.point_at(Point::ORIGIN);
    simulator.scroll(ScrollDelta::Lines { x: 0.0, y: 3.0 });
    let zoom = 1.1_f32.powi(3);

    simulator
        .click("kind")
        .expect("the card has a list");
    let option = simulator
        .find("select")
        .expect("the list is open")
        .bounds();
    // as far from the corner as the pan moved its card: below its list, the first option, then this
    let list = Point::new(bounds.x + 50.0, bounds.y + bounds.height + 30.0);
    let below = Point::new(list.x * zoom, list.y * zoom + option.height);
    assert!(
        option
            .position()
            .distance(below)
            < 0.01,
        "{option:?}"
    );
    simulator
        .click("select")
        .expect("the option is in view");

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Message::Picked("select")]);
}

#[test]
fn what_a_card_holds_is_found_where_it_is_drawn_on_a_board_away_from_the_corner() -> Result {
    let built = Cell::new(0);
    let under = iced::widget::column![
        space().height(SIDE),
        scene(0..2, &built)
    ];
    let mut simulator = simulator(under);
    let found = simulator
        .find("press 1")?
        .bounds();
    assert!(
        Rectangle::new(corner(1) + Vector::new(0.0, SIDE), Size::new(SIDE, SIDE))
            .contains(found.center())
    );
    simulator.click("press 1")?;
    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Message::Pressed(1)]);
    Ok(())
}

#[test]
fn a_board_that_is_given_no_view_shows_all_its_cards_and_tells_from_where() {
    let built = Cell::new(0);
    let told = |keys, view| {
        let mut simulator = simulator(scene(keys, &built).view(view));
        // two events that come before the window builds its view again
        simulator.simulate([frame(now()), frame(now())]);
        simulator
            .into_messages()
            .collect::<Vec<_>>()
    };
    let [Message::Viewed(whole)] = told(0..300, None)[..] else {
        panic!("the view is told once");
    };
    assert_eq!(built.get(), 300);
    // twenty columns and fifteen rows, with room around them: the height decides
    let all = Size::new(19.0 * APART + SIDE, 14.0 * APART + SIDE);
    assert_eq!(whole.zoom, 520.0 / all.height);
    let middle = whole.at(Point::new(400.0, 300.0));
    assert!(middle.distance(Point::new(all.width / 2.0, all.height / 2.0)) < 0.01);

    assert_eq!(told(0..300, Some(whole)), []);
    assert_eq!(
        told(0..0, None),
        [Message::Viewed(
            View::default()
        )]
    );
}
