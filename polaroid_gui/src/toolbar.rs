//! The bar over the canvas: the button that runs the file.

use iced::widget::{button, container, text};
use iced::{Center, Element, Fill, Widget};
use polaroid_iced::theme::{self, spacing};

use crate::Message;
use crate::theme::bar::HEIGHT;

/// What the button of the bar reads: what a press of it would do, or what is awaited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The newest file is not checked yet, so there is nothing to run.
    Check,
    Run,
    /// A collect is out.
    Stop,
}

/// Returns the bar: its button reads the `stage`, and takes a press where that is to run.
pub fn view<'a>(stage: Stage) -> Element<'a, Message> {
    let (label, on_press) = match stage {
        Stage::Check => ("Check", None),
        Stage::Run => ("Run", Some(Message::Run)),
        Stage::Stop => ("Stop", None),
    };
    let run = button(text(label))
        .padding([spacing::XS, spacing::M])
        .style(theme::button::filled)
        .on_press_maybe(on_press);
    container(run)
        .padding([0.0, spacing::S])
        .align_y(Center)
        .width(Fill)
        .height(HEIGHT)
        .boxed()
}
