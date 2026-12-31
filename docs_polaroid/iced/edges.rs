//! The edge of a card under a simulator: the grip that resizes it, and the ring of its status.

use iced::mouse::ScrollDelta;
use iced::widget::{container, text};
use iced::{Color, Fill, Point, Rectangle, Size, Widget};
use polaroid_iced::theme::{self, Scheme};
use polaroid_iced::{Told, View, board, card};

use super::{Result, drag, is_alike, left, shot, simulator};

/// The colour of the ring of a test, which no theme has.
const RED: Color = Color::from_rgb(1.0, 0.0, 0.0);

/// The colours of the marks of a test.
const GREEN: Color = Color::from_rgb(0.0, 1.0, 0.0);
const BLUE: Color = Color::from_rgb(0.0, 0.0, 1.0);

/// Returns a board of one card of paper, 200 by 100 at 100 from the corner: resized to no less
/// than 150 by 80, told as the pair of its key and size, ringed in red and marked green and blue.
fn edged() -> impl Widget<(u32, Size)> {
    let bounds = Rectangle::new(Point::new(100.0, 100.0), Size::new(200.0, 100.0));
    let edged = card(7, bounds)
        .resizable(Size::new(150.0, 80.0))
        .ring(Some(RED))
        .marks(vec![GREEN, BLUE]);
    board(
        [edged],
        |_| {
            container(text(""))
                .width(Fill)
                .height(Fill)
                .style(theme::container::card)
                .boxed()
        },
        |told| match told {
            Told::Resized(key, size) => Some((key, size)),
            _ => None,
        },
    )
    .view(Some(View::default()))
}

#[test]
fn a_grip_dragged_resizes_its_card_to_no_less_than_its_least_and_is_told_at_its_release() -> Result
{
    let mut simulator = simulator(edged());
    let theme = theme::light();
    let scheme = Scheme::of(&theme);

    drag(&mut simulator, (295.0, 195.0), &[(345.0, 225.0)], false);
    let drawn = shot(&mut simulator, &theme, "edges-resized")?;
    assert!(is_alike(
        drawn.at(330.0, 215.0),
        scheme.surface_container_low
    ));
    assert!(is_alike(drawn.at(360.0, 215.0), scheme.surface));
    simulator.simulate([left(false)]);

    // the window gave it no other size, so it is as it was, and is dragged far too small
    drag(&mut simulator, (295.0, 195.0), &[(95.0, 95.0)], true);

    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert_eq!(
        told,
        [
            (7, Size::new(250.0, 130.0)),
            (7, Size::new(150.0, 80.0))
        ]
    );
    Ok(())
}

#[test]
fn a_grip_is_no_smaller_to_a_press_on_the_screen_when_its_card_is_zoomed_far_out() {
    let mut simulator = simulator(edged());
    simulator.point_at(Point::ORIGIN);
    simulator.scroll(ScrollDelta::Lines { x: 0.0, y: -15.0 });
    // fifteen steps out the corner lies at (71.8, 47.9)
    drag(&mut simulator, (62.0, 40.0), &[(72.0, 50.0)], true);
    let told: Vec<_> = simulator
        .into_messages()
        .collect();
    assert!(
        matches!(told[..], [(7, size)] if size.width > 200.0 && size.height > 100.0),
        "{told:?}"
    );
}

#[test]
fn the_ring_of_a_card_is_no_thinner_on_the_screen_when_it_is_zoomed_far_out() -> Result {
    let mut simulator = simulator(edged());
    let theme = theme::light();

    // as large as it is, the ring is three wide on the edge
    let drawn = shot(&mut simulator, &theme, "edges-ring")?;
    assert!(is_alike(drawn.at(101.0, 150.0), RED) && is_alike(drawn.at(102.5, 150.0), RED));
    assert!(!is_alike(drawn.at(104.0, 150.0), RED) && !is_alike(drawn.at(99.0, 150.0), RED));

    // fifteen steps out its edge lies at 23.9, and the ring is two wide there, not three zoomed
    simulator.point_at(Point::ORIGIN);
    simulator.scroll(ScrollDelta::Lines { x: 0.0, y: -15.0 });
    let drawn = shot(&mut simulator, &theme, "edges-ring-far")?;
    assert!(is_alike(drawn.at(24.5, 36.0), RED) && is_alike(drawn.at(25.0, 36.0), RED));
    assert!(!is_alike(drawn.at(26.5, 36.0), RED));
    Ok(())
}

#[test]
fn each_mark_of_a_card_is_a_ring_around_it_and_the_next_is_around_the_last() -> Result {
    let drawn = shot(&mut simulator(edged()), &theme::light(), "edges-marks")?;
    // the first lies five out of the edge at 100 and is three wide, and the next five further
    assert!(is_alike(drawn.at(96.0, 150.0), GREEN) && is_alike(drawn.at(91.0, 150.0), BLUE));
    assert!(!is_alike(drawn.at(94.0, 150.0), GREEN) && !is_alike(drawn.at(94.0, 150.0), BLUE));
    assert!(is_alike(drawn.at(101.0, 150.0), RED));
    Ok(())
}
