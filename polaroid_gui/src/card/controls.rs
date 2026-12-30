//! The column beside the plate: the small table that keeps, the square that stops, the arrow.

use iced::widget::{Button, column, container, mouse_area, space, text};
use iced::{Element, Widget};
use polaroid_iced::theme::{self, control, size, spacing};
use polaroid_iced::{Help, Sign, signed};

use super::Message;
use crate::Card;
use crate::shown::Output;

/// Returns the three controls of `card`, where one it has no use for leaves its place empty.
pub fn controls(
    card: &Card,
    help: Help,
) -> impl Widget<Message> + '_ {
    // on an open card of several outputs each has a line with a small table of its own
    let shown = card
        .shown()
        .filter(|_| !card.is_open || card.outputs.len() < 2);
    // a node that gives no frame has nothing to stop
    let stop = signed(Sign::Square, card.is_stopped)
        .on_press(Message::Edit(card.set("/ui/stopped", !card.is_stopped)));
    let stop = match card.is_left_out && !card.is_stopped {
        true => stop.style(theme::button::tonal),
        false => stop,
    };
    let is_own = card
        .spot
        .list
        .is_own();
    let stop = card
        .shown()
        .filter(|_| is_own)
        .map(|_| stop);
    let arrow = match card.is_open {
        true => Sign::Down,
        false => Sign::Left,
    };
    let arrow = signed(arrow, false).on_press(Message::Edit(card.set("/ui/open", !card.is_open)));
    let arrow = is_own.then_some(arrow);
    column![
        help.of(
            kept(shown.and_then(keep)),
            "Keep: this frame is computed once, whole, and everything below it reads those rows. \
             Two kept frames below one random step without a seed can come from two draws; to \
             give them one, keep that step or seed it."
        ),
        help.of(
            kept(stop),
            "Stop here: a Run leaves this node out, and every node that reads it. A pale square: \
             a stop above it, or inside its group, leaves it out."
        ),
        help.of(kept(arrow), "Lays the card open, or closes it to its tile.")
    ]
    .spacing(spacing::XXS)
}

/// Returns the small table of `output`: it keeps the frame, or lets it go where it is kept.
/// There is none in a group no card stands for, where no frame is collected.
pub fn keep<'a>(output: &Output) -> Option<Button<'a, Message>> {
    let frame = output
        .path
        .clone()?;
    Some(signed(Sign::Table, output.is_kept).on_press(Message::Keep(frame, !output.is_kept)))
}

/// Returns `control`, or the room of one where there is none.
pub fn kept<'a>(control: Option<impl Widget<Message> + 'a>) -> Element<'a, Message> {
    match control {
        Some(control) => control.boxed(),
        None => space()
            .width(control::S)
            .height(control::S)
            .boxed(),
    }
}

/// Returns the badge of the stack that `card` is on top of, which says how many cards it
/// holds; none for a card that lies alone.
pub fn badge<'a>(
    card: &Card,
    help: Help,
) -> Option<Element<'a, Message>> {
    let says = text(format!("{} cards", card.stack)).size(size::NOTE);
    // no button, as a button would keep the second press from the area that tells it
    let badge = container(says)
        .padding([spacing::XXS, spacing::XS])
        .style(theme::container::lit);
    (card.stack > 1).then(|| {
        help.of(
            mouse_area(badge)
                .on_press(Message::Raise)
                .on_double_click(Message::Spread),
            "Cards of the same block and args, stacked: they move, open and are resized as \
             one, and an edit of the args of one is an edit of all. A press brings the next \
             card to the top, with its id, its wires and its table; a double press lays the \
             cards apart again.",
        )
    })
}
