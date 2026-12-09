//! The gallery of an open card: the picture of the row shown, and what goes through the rows.

use iced::widget::{button, column, container, row, slider, text};
use iced::{Center, Element, Fill, Size, Widget};
use polaroid_iced::Help;
use polaroid_iced::theme::{self, size, spacing};

use crate::Gallery;

/// What happens on a gallery, all of which is the editor's to take in.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// The slider is at this row, whose picture is shown from now.
    Row(usize),
    /// It goes through its rows by itself from now, or stops.
    Play(bool),
    /// The figure shown is to be written where a person says, which the program asks.
    Save,
}

/// Returns `gallery` in a card that leaves its picture `room`: the picture of the row shown,
/// or what there is to say in its place; and under it what goes through the rows where the
/// frame has several, and Save where there is a figure.
pub fn gallery<'a>(
    gallery: &'a Gallery,
    room: Size,
    help: Help,
) -> Element<'a, Message> {
    let quiet = |said: &'a str| {
        text(said)
            .size(size::NOTE)
            .style(theme::text::muted)
            .boxed()
    };
    let figure = match (gallery.rows, &gallery.picture) {
        (None, _) => quiet("No figure yet: a Run gives the rows it is drawn of."),
        (Some(0), _) => quiet("No rows reach this plot: there is nothing to draw."),
        (_, Some(Ok(picture))) => picture.view(room, gallery.is_old),
        (_, Some(Err(why))) => text(why)
            .size(size::NOTE)
            .style(theme::text::error)
            .boxed(),
        (_, None) => quiet("The figure is being drawn."),
    };
    let figure = help.of(
        container(figure).center_x(Fill),
        "The figure of the row shown, drawn by the runner from its last Run: the very bytes a \
         Run writes. It is faded while it is of an older file than the one shown.",
    );
    let small = |says: &'a str, message: Option<Message>| {
        button(text(says).size(size::NOTE))
            .padding([spacing::XXS, spacing::S])
            .style(theme::button::tonal)
            .on_press_maybe(message)
    };
    let rows = gallery
        .rows
        .unwrap_or_default();
    let browse = (rows > 1).then(|| {
        let last = (rows - 1) as u32;
        let through = slider(0..=last, gallery.row as u32, |row| {
            Message::Row(row as usize)
        });
        let (says, play) = match gallery.is_playing {
            true => ("Stop", Message::Play(false)),
            false => ("Play", Message::Play(true)),
        };
        row![
            help.of(
                small(says, Some(play)),
                "Goes through the rows by itself, and waits for each figure before it steps."
            ),
            help.of(
                through,
                "Goes through the rows of the frame, each of which is a figure.",
            ),
            text(format!("{} of {rows}", gallery.row + 1)).size(size::NOTE),
        ]
        .spacing(spacing::S)
        .align_y(Center)
        .boxed()
    });
    let is_drawn = matches!(gallery.picture, Some(Ok(_)));
    let save = help.of(
        small("Save", is_drawn.then_some(Message::Save)),
        "Writes the figure shown where you say, as the very bytes a Run writes.",
    );
    let foot = row![
        browse,
        container(save).align_right(Fill)
    ]
    .spacing(spacing::S)
    .align_y(Center);
    column![figure, foot]
        .spacing(spacing::S)
        .boxed()
}
