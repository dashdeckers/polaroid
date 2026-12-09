//! The crumbs: the way from the file to the group the canvas shows, each step a press.

use iced::widget::{row, text};
use iced::{Center, Element, Widget};
use polaroid_core::Document;
use polaroid_iced::Help;
use polaroid_iced::theme::button::selected;
use polaroid_iced::theme::{self, size, spacing};
use polaroid_work::Known;

use crate::toolbar::{pill, title};
use crate::{Canvas, Message, node};

/// Returns the way from the file, called `file`, to what `canvas` shows: a step for each group
/// card on it, with the name of its group, which shows its canvas at a press, and then why the
/// holes of the group shown cannot be told, if they cannot. There is none while the file is shown.
pub fn view<'a>(
    canvas: &Canvas,
    document: &Document,
    known: Option<&Known>,
    file: String,
    fault: Option<String>,
    help: Help,
) -> Option<Element<'a, Message>> {
    let says = |step: &Canvas| match step {
        Canvas::File => file.clone(),
        Canvas::Group(name) => name.to_string(),
        Canvas::Inside(path) => {
            let id = path
                .as_str()
                .rsplit('/')
                .next()
                .unwrap_or_default();
            let group = node(document, known, path).map_or("", |card| &card.block);
            format!("{id} ({group})")
        }
    };
    let step = |step: Canvas| {
        pill(title(says(&step)))
            .style(selected(step == *canvas))
            .on_press(Message::Show(step))
            .boxed()
    };
    let way = canvas.way();
    let steps = way
        .into_iter()
        .map(step)
        .reduce(|way, step| {
            row![way, title("›"), step]
                .spacing(spacing::XS)
                .align_y(Center)
                .boxed()
        })
        .filter(|_| *canvas != Canvas::File)?;
    let fault = fault.map(|fault| {
        text(fault)
            .size(size::NOTE)
            .style(theme::text::error)
    });
    Some(help.of(
        row![steps, fault]
            .spacing(spacing::S)
            .align_y(Center),
        "The way from the file to the group shown: a step for each card on it that stands for a \
         group, with the name of that group. Press a step to show its nodes; Alt+ArrowUp goes \
         one step out.",
    ))
}
