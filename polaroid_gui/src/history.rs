//! The panel of the history: the next checkpoint, the graph of all, and what the chosen one offers.

mod chosen;
mod entry;
mod graph;
mod state;

use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Center, Element, Fill, Shrink, Widget};
use polaroid_core::Document;
use polaroid_iced::theme::field::{PAD, Tone};
use polaroid_iced::theme::{self, Scheme, control, size, spacing};
use polaroid_iced::{Help, field, leave};

pub use self::chosen::NAME;
use self::entry::HEIGHT;
pub use self::graph::lines;
pub use self::state::{Act, Message, Stand, State};

/// The field of what changed, for the program to give it the focus as the panel is shown.
pub const MESSAGE: &str = "history-message";

/// Returns the panel of a window that shows `document`.
pub fn view<'a>(
    state: &'a State,
    document: &Document,
    scheme: &'static Scheme,
    help: Help,
) -> Element<'a, Message> {
    let list = &state.list;
    let is_changed = state.is_changed(document);
    let next = match (&state.why, state.branch()) {
        (Some(why), _) => why.clone(),
        _ if !is_changed => "Nothing changed since the checkpoint here.".to_owned(),
        (_, Some(branch)) => format!("It goes on the branch {branch}."),
        _ if list.is_empty() => "It keeps the pipeline as it is, to come back to.".to_owned(),
        _ => "It begins a new branch.".to_owned(),
    };
    let set = (state
        .stand
        .is_some()
        && is_changed)
        .then_some(Message::Set);
    let message = field("What changed?", &state.message, Tone::Given)
        .id(MESSAGE)
        .on_input(Message::Typed)
        .on_submit_maybe(set.clone())
        .width(Fill);
    let button = button(text("Set checkpoint"))
        .padding(PAD)
        .style(theme::button::filled)
        .on_press_maybe(set);
    let head = column![
        help.of(
            leave(message, None),
            "What changed since the checkpoint here, in your words. Enter sets the checkpoint."
        ),
        row![
            help.of(
                button,
                "Keeps the pipeline as it is now, so that you can come back to it whatever you \
                 change later, and saves the file.",
            ),
            text(next)
                .size(size::NOTE)
                .style(theme::text::muted)
                .width(Fill),
        ]
        .spacing(spacing::S)
        // two lines of text high, so that the list stays where it is whatever this says
        .height(Shrink.min(control::M))
        .align_y(Center)
    ]
    .spacing(spacing::S);
    let (here, chosen) = (state.here(), state.chosen());
    let lines = lines(list, here.map(|here| here.id));
    let rows = list
        .iter()
        .zip(
            lines
                .lines()
                .step_by(graph::LINES),
        )
        .map(|(checkpoint, line)| {
            let (is_here, is_chosen) = (here == Some(checkpoint), chosen == Some(checkpoint));
            let hue = graph::hue(graph::lane(line), scheme);
            help.of(
                entry::view(checkpoint, is_here, is_chosen, hue),
                "The pipeline as it was when this checkpoint was set. A press shows what can be \
                 done with it.",
            )
        });
    let graph = graph::view(&lines, scheme);
    let rows = scrollable(row![graph, column(rows)].spacing(spacing::XS))
        .spacing(spacing::XS)
        // no higher than its rows, so that what the chosen one offers is under them
        .height(Fill.max(list.len() as f32 * HEIGHT));
    let chosen = chosen.map(|checkpoint| chosen::view(state, checkpoint, is_changed, help));
    let refused = state
        .refused
        .as_ref()
        .map(|why| {
            text(why)
                .size(size::NOTE)
                .style(theme::text::error)
        });
    container(column![head, rows, chosen, refused].spacing(spacing::M))
        .padding(spacing::M)
        .width(Fill)
        .height(Fill)
        .style(theme::container::sheet)
        .boxed()
}
