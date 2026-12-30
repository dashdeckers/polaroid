//! The figure of a gallery under the cursor: what a move, a wheel, a drag and a double press
//! over it tell, and a ring around the point that is said.

use iced::mouse::{Interaction, ScrollDelta};
use iced::widget::{container, mouse_area, pin, space, stack};
use iced::{Element, Fill, Point, Size, Theme, Widget, border};
use polaroid_iced::theme::{self, Scheme, stroke};

use super::Message;
use crate::{Gallery, Picture};

/// How wide the ring around the point under the cursor is.
const RING: f32 = 10.0;

/// How many pixels a wheel that tells pixels turns for a line.
const LINE: f32 = 40.0;

/// Returns `picture`, the figure of `gallery`, as large as fits into `room`, outlined in the dark
/// scheme, with a ring around the point it says; what the cursor does over it is told with its
/// place in the picture.
pub(super) fn figure<'a>(
    gallery: &Gallery,
    picture: &Picture,
    room: Size,
) -> Element<'a, Message> {
    let size = picture.size(room);
    let ring = gallery
        .said
        .as_ref()
        .map(|(at, _)| {
            let ink =
                |theme: &Theme| theme::container::dot(Scheme::of(theme).on_surface, false)(theme);
            let ring = container(space())
                .width(RING)
                .height(RING)
                .style(ink);
            pin(ring)
                .x(at.x * size.width - RING / 2.0)
                .y(at.y * size.height - RING / 2.0)
        });
    // a figure is paper in both schemes, and a line sets it off from the dark one
    let edge = container(space())
        .center(Fill)
        .style(|theme: &Theme| {
            let scheme = Scheme::of(theme);
            let width = match scheme.is_dark {
                true => stroke::THIN,
                false => 0.0,
            };
            container::Style::default().border(border::color(scheme.outline).width(width))
        });
    let hand = match gallery.is_held {
        true => Interaction::Grabbing,
        false => Interaction::Crosshair,
    };
    let lines = |turned| match turned {
        ScrollDelta::Lines { y, .. } => y,
        ScrollDelta::Pixels { y, .. } => y / LINE,
    };
    mouse_area(stack![
        picture.view(room, gallery.is_faded),
        edge,
        ring
    ])
    .on_move(move |at| Message::Moved(Point::new(at.x / size.width, at.y / size.height)))
    .on_exit(Message::Left)
    .on_press(Message::Held(true))
    .on_release(Message::Held(false))
    .on_double_click(Message::Whole)
    .on_scroll(move |turned| Message::Zoomed(lines(turned)))
    .interaction(hand)
    .boxed()
}
