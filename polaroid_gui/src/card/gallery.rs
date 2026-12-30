//! The gallery of an open card: the picture of the row shown, and what goes through the rows.

mod figure;

use iced::mouse::Interaction;
use iced::widget::text::Wrapping;
use iced::widget::{button, column, container, opaque, row, slider, text};
use iced::{Center, Element, Fill, Point, Shrink, Size, Widget};
use polaroid_iced::theme::{self, control, line, size, spacing};
use polaroid_iced::{Help, pointing};

use self::figure::figure;
use crate::{Gallery, Picture};

/// How tall a gallery is under its figure: the line that says a point, its foot, and the room
/// between them.
pub const UNDER: f32 = line(size::NOTE) + control::S + 2.0 * spacing::S;

/// What happens on a gallery, all of which is the editor's to take in.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// The slider is at this row, whose picture is shown from now.
    Row(usize),
    /// It goes through its rows by itself from now, or stops.
    Play(bool),
    /// The figure shown is to be written where a person says, which the program asks.
    Save,
    /// The cursor is here over the figure: along its width and down its height, from 0 to 1.
    Moved(Point),
    /// The cursor left the figure.
    Left,
    /// The cursor holds the figure to move it, or lets it go.
    Held(bool),
    /// The wheel turned this many lines over the figure: away from a person shows less of it.
    Zoomed(f32),
    /// All of the figure is shown again.
    Whole,
}

/// Returns `gallery` in a card that leaves its picture `room`: the picture of the row shown, the
/// newest one `held` until that came, or what there is to say in its place; under it what the
/// point under the cursor says, then what goes through the rows where the frame has several, and
/// Save where there is a figure.
pub fn gallery<'a>(
    gallery: &'a Gallery,
    held: Option<&'a Picture>,
    room: Size,
    help: Help,
) -> Element<'a, Message> {
    let quiet = |said: &'a str| {
        text(said)
            .size(size::NOTE)
            .style(theme::text::muted)
            .boxed()
    };
    let shown = match (&gallery.rows, &gallery.picture, held) {
        (Err(why), ..) => quiet(why),
        (Ok(0), ..) => quiet("No rows reach this plot: there is nothing to draw."),
        (_, Some(Ok(picture)), _) | (_, None, Some(picture)) => figure(gallery, picture, room),
        (_, Some(Err(why)), _) => text(why)
            .size(size::NOTE)
            .style(theme::text::error)
            .boxed(),
        (_, None, None) => quiet("The figure is being drawn."),
    };
    let rows = gallery
        .rows
        .as_ref()
        .map_or(0, |rows| *rows);
    // the form has the room of a figure where there is none to show
    if rows == 0 {
        return opaque(container(shown).center_x(Fill))
            .capture_scroll(true)
            .boxed();
    }
    let shown = help.of(
        container(shown)
            .center_x(Fill)
            .height(Shrink.min(room.height)),
        "The figure of the row shown, drawn by the runner from its last Run. While the \
         card is selected the wheel shows less or more of it about the cursor. A drag moves it, \
         and a double press shows all of it again; under the plot or beside it they change that \
         axis alone. It is faded while it is of an older file than the one shown or of another \
         row, except in Live.",
    );
    let said = gallery
        .said
        .as_ref()
        .map_or("", |(_, words)| words);
    // one line whatever it says, so that what lies under it keeps its place
    let said = container(
        text(said)
            .size(size::NOTE)
            .style(theme::text::muted)
            .wrapping(Wrapping::None),
    )
    .height(line(size::NOTE))
    .clip(true);
    let small = |says: &'a str, message: Option<Message>| {
        button(text(says).size(size::NOTE))
            .height(control::S)
            .padding([spacing::XXS, spacing::S])
            .style(theme::button::tonal)
            .on_press_maybe(message)
    };
    let browse = (rows > 1).then(|| {
        let last = (rows - 1) as u32;
        let through = slider(0..=last, gallery.row as u32, |row| {
            Message::Row(row as usize)
        })
        .height(control::S);
        // the hand that grabs is the pointer of a card that is dragged
        let through = pointing(through, Interaction::Pointer);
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
    let whole = gallery
        .is_zoomed
        .then(|| {
            help.of(
                small("Show all", Some(Message::Whole)),
                "Shows all of the figure again, as a double press on it does.",
            )
        });
    let save = help.of(
        small("Save", is_drawn.then_some(Message::Save)),
        "Writes the figure where you say, as it was drawn for this card. A Run writes it as \
         large as its plot says.",
    );
    let foot = row![
        browse,
        container(row![whole, save].spacing(spacing::S)).align_right(Fill)
    ]
    .spacing(spacing::S)
    .align_y(Center);
    // a press and a wheel on a gallery are its own: the card is not dragged by its slider
    opaque(column![shown, said, foot].spacing(spacing::S))
        .capture_scroll(true)
        .boxed()
}
