//! A plugin of the sidebar: its line, how it stands, and what it brings once it is laid open.

use iced::widget::{button, column, container, row, text};
use iced::{Center, Element, Fill, Font, Widget, padding};
use polaroid_iced::theme::field::PAD;
use polaroid_iced::theme::{self, control, size, spacing};
use polaroid_iced::{Help, Sign, signed};
use polaroid_work::{Known, Library, Standing};

use super::quiet;
use crate::sidebar::Message;

/// How far what a plugin brings is set in under its line: past its arrow.
const INDENT: f32 = control::S + spacing::XS;

/// Returns `count` of the things `named`, as "1 group" or "3 groups".
fn counted(
    count: usize,
    named: &str,
) -> String {
    match count {
        1 => format!("1 {named}"),
        count => format!("{count} {named}s"),
    }
}

/// Returns the plugin `library`: its arrow, its name and the button of a person's word on it,
/// under them how it stands and how much it brings, and once it `is_open` each function and
/// group it brings.
pub(super) fn entry<'a>(
    known: &'a Known,
    library: &'a Library,
    is_open: bool,
    help: Help,
) -> Element<'a, Message> {
    let name = library
        .name
        .as_str();
    // what a plugin brings is called `<plugin>.<name>`
    let own = move |full: &'a str| {
        full.strip_prefix(name)
            .is_some_and(|rest| rest.starts_with('.'))
            .then_some(full)
    };
    let kernels: Vec<&str> = known
        .kernels
        .iter()
        .filter(|(_, options)| options.is_ok())
        .filter_map(|(kernel, _)| own(kernel))
        .collect();
    let groups: Vec<&str> = known
        .groups
        .keys()
        .filter_map(|group| own(group))
        .collect();
    let (label, is_allowed) = match &library.standing {
        Standing::Loaded => ("unload", false),
        Standing::Waiting => ("load", true),
        Standing::Refused(_) => ("forget", false),
    };
    let word = library
        .asked
        .as_ref()
        .map(|asked| {
            let trust = Message::Trust(library.name.clone(), asked.clone(), is_allowed);
            let word = button(text(label).size(size::NOTE))
                .padding(PAD)
                .style(theme::button::tonal)
                .on_press(trust);
            help.of(
                word,
                "Loads this plugin for every file that reaches its library, until the library \
                 changes; or forgets that. What was run is let go of then.",
            )
        });
    let named = container(text(name).size(size::TEXT))
        .padding([spacing::XS, spacing::S])
        .width(Fill)
        .style(theme::container::section);
    let line = row![
        help.of(
            signed(Sign::Down, is_open).on_press(Message::Unfold(library.name.clone())),
            "Lays it open to show what it brings, or closes it.",
        ),
        named,
        word
    ]
    .spacing(spacing::XS)
    .align_y(Center);
    let brings = counted(groups.len(), "group");
    let stands = match &library.standing {
        Standing::Loaded => {
            let functions = counted(kernels.len(), "function");
            quiet(format!("loaded · {functions} · {brings}"))
        }
        // its library is not opened, so what functions it has is not known
        Standing::Waiting => quiet(format!(
            "waits for your word · {brings} · its functions are read once it is loaded"
        )),
        Standing::Refused(why) => text(why)
            .size(size::NOTE)
            .style(theme::text::error),
    };
    let listed = |title: &'a str, says: &'a str, names: Vec<&'a str>| {
        let names = names
            .into_iter()
            .map(|name| {
                text(name)
                    .size(size::NOTE)
                    .font(Font::MONOSPACE)
                    .boxed()
            });
        (names.len() > 0).then(|| column![help.of(quiet(title), says)].extend(names))
    };
    let brought = is_open.then(|| {
        column![
            listed(
                "functions",
                "Each starts an expression: pick it in the first box of an expression, which \
                 reads `pl.…` while it is empty, among the functions of Polars.",
                kernels,
            ),
            listed(
                "groups",
                "Each is in the Groups list of the canvas's menu, by a name that begins with its plugin's.",
                groups,
            ),
        ]
        .spacing(spacing::XS)
    });
    let under =
        container(column![stands, brought].spacing(spacing::XS)).padding(padding::left(INDENT));
    column![line, under]
        .spacing(spacing::XXS)
        .boxed()
}
