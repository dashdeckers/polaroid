//! A checkpoint in the list: what was said of it, its names, and when it was set.

use iced::widget::button::Style;
use iced::widget::text::{Ellipsis, Wrapping};
use iced::widget::{button, column, container, row, text};
use iced::{Center, Color, Element, Fill, Widget, border};
use polaroid_history::Checkpoint;
use polaroid_iced::theme::{
    Scheme,
    button as styles,
    control,
    opacity,
    over,
    radius,
    size,
    spacing,
    stroke,
};

use super::Message;

/// How high each is: two lines of text.
pub const HEIGHT: f32 = control::M;

/// Returns the line of `checkpoint` in the list, whose lane has this `hue`.
pub fn view<'a>(
    checkpoint: &'a Checkpoint,
    is_here: bool,
    is_chosen: bool,
    hue: Color,
) -> Element<'a, Message> {
    let message = text(&checkpoint.message)
        .wrapping(Wrapping::None)
        .ellipsis(Ellipsis::End);
    let here = is_here.then(|| pill("here", None, radius::FULL));
    let branches = checkpoint
        .branches
        .iter()
        .map(|name| pill(name, Some(hue), radius::FULL));
    let labels = checkpoint
        .labels
        .iter()
        .map(|name| pill(name, Some(hue), radius::XXS));
    let time = text(&checkpoint.time)
        .size(size::NOTE)
        .wrapping(Wrapping::None)
        .ellipsis(Ellipsis::End);
    let names = here
        .into_iter()
        .chain(branches)
        .chain(labels);
    let names = row(names)
        .push(time.boxed())
        .spacing(spacing::XS)
        .align_y(Center);
    button(column![message, names])
        .width(Fill)
        .height(HEIGHT)
        .padding([0.0, spacing::S])
        .clip(true)
        .style(move |theme, status| {
            let style = match is_chosen {
                true => styles::tonal(theme, status),
                false => styles::icon(theme, status),
            };
            Style {
                border: border::rounded(radius::S),
                ..style
            }
        })
        .on_press(Message::Choose(checkpoint.id))
        .boxed()
}

/// Returns a name on a checkpoint, outlined in this `hue`, or filled where it has none.
fn pill<'a>(
    name: &'a str,
    hue: Option<Color>,
    corner: f32,
) -> Element<'a, Message> {
    let name = text(name)
        .size(size::NOTE)
        .wrapping(Wrapping::None)
        .ellipsis(Ellipsis::End);
    container(name)
        .padding([0.0, spacing::S])
        .style(move |theme| {
            let scheme = Scheme::of(theme);
            let (line, ground, ink) = match hue {
                Some(hue) => {
                    let ground = over(scheme.surface_container_lowest, hue, opacity::TINT);
                    (hue, ground, scheme.on_surface)
                }
                None => (
                    scheme.primary.color,
                    scheme.primary.color,
                    scheme.primary.on,
                ),
            };
            container::Style::default()
                .background(ground)
                .color(ink)
                .border(
                    border::rounded(corner)
                        .color(line)
                        .width(stroke::THIN),
                )
        })
        .boxed()
}
