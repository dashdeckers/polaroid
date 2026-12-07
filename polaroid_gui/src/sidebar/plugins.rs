//! The plugins found for the file: how each stands, the kernels it brings, and a person's word.

use iced::widget::{button, column, row, space, text};
use iced::{Center, Element, Font, Widget};
use polaroid_iced::Help;
use polaroid_iced::theme::field::PAD;
use polaroid_iced::theme::{self, control, size, spacing};
use polaroid_work::{Known, Standing};

use super::{Message, finds};

/// Returns the plugins `known` that `query` finds: each with how it stands and its kernels, and
/// with "load" or "unload" where its library is a person's to decide on.
pub fn view<'a>(
    known: &'a Known,
    query: &str,
    help: Help,
) -> Element<'a, Message> {
    let note = |said: &'a str| {
        text(said)
            .size(size::NOTE)
            .boxed()
    };
    let lines = known
        .libraries
        .iter()
        .filter(|library| {
            finds(
                query,
                [library
                    .name
                    .as_str()],
            )
        })
        .map(|library| {
            let (stands, word) = match &library.standing {
                Standing::Loaded => ("loaded", Some(("unload", false))),
                Standing::Waiting => ("waits for you", Some(("load", true))),
                Standing::Refused(why) => (why.as_str(), None),
            };
            let word = word
                .zip(
                    library
                        .asked
                        .as_ref(),
                )
                .map(|((label, is_allowed), asked)| {
                    let trust = Message::Trust(library.name.clone(), asked.clone(), is_allowed);
                    let word = button(text(label).size(size::NOTE))
                        .padding(PAD)
                        .style(theme::button::icon)
                        .on_press(trust);
                    help.of(
                        word,
                        "Loads this plugin for every file that reaches its library, until the \
                         library changes; or forgets that. Both workers start anew.",
                    )
                });
            let head = row![
                text(&library.name).size(size::TEXT),
                space::horizontal(),
                word
            ]
            .height(control::S)
            .align_y(Center);
            // a kernel is called `<plugin>.<kernel>`, and one that cannot be called is not listed
            let kernels = known
                .kernels
                .iter()
                .filter(|(name, options)| {
                    let own = name
                        .strip_prefix(
                            library
                                .name
                                .as_str(),
                        )
                        .is_some_and(|rest| rest.starts_with('.'));
                    own && options.is_ok()
                })
                .map(|(name, _)| {
                    text(name)
                        .size(size::NOTE)
                        .font(Font::MONOSPACE)
                        .boxed()
                });
            column![head, note(stands)]
                .extend(kernels)
                .boxed()
        });
    let unused = known
        .unused
        .iter()
        .map(|line| note(line));
    column![text("Plugins").size(size::HEADING)]
        .extend(lines)
        .extend(unused)
        .spacing(spacing::XS)
        .boxed()
}
