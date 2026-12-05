//! The column beside the plate: the small table that keeps, the square that stops, the arrow.

use iced::widget::{Button, column, space};
use iced::{Element, Widget};
use polaroid_edit::Edit;
use polaroid_iced::theme::{control, spacing};
use polaroid_iced::{Sign, signed};

use crate::Card;

/// Returns the three controls of `card`, where one it has no use for leaves its place empty.
pub fn controls(card: &Card) -> impl Widget<Edit> + '_ {
    let keep = |frame| signed(Sign::Table, card.is_kept).on_press(Edit::Keep(frame, !card.is_kept));
    let keep = card
        .shows
        .clone()
        .map(keep);
    // a node that gives no frame has nothing to stop
    let stop =
        signed(Sign::Square, card.is_stopped).on_press(card.set("/ui/stopped", !card.is_stopped));
    let stop = card
        .shows
        .as_ref()
        .map(|_| stop);
    let arrow = match card.is_open {
        true => Sign::Down,
        false => Sign::Left,
    };
    let arrow = signed(arrow, false).on_press(card.set("/ui/open", !card.is_open));
    column![kept(keep), kept(stop), arrow].spacing(spacing::XXS)
}

/// Returns `control`, or the room of one where there is none.
fn kept<'a>(control: Option<Button<'a, Edit>>) -> Element<'a, Edit> {
    match control {
        Some(control) => control.boxed(),
        None => space()
            .width(control::S)
            .height(control::S)
            .boxed(),
    }
}
