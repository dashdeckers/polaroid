//! The sidebar: what the file names, in four lists, and a search over them.

mod list;

use iced::widget::{column, container, row, scrollable};
use iced::{Center, Element, Fill, Widget};
use polaroid_core::Document;
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::{self, spacing};
use polaroid_iced::{Help, Sign, field, signed};

pub use self::list::List;

/// What the sidebar keeps that the file does not: whether it is shown, and what is searched for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub is_shown: bool,
    pub query: String,
}

/// What happens in the sidebar.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// This is typed into the search, or nothing once its cross was pressed.
    Search(String),
}

impl Default for State {
    /// Returns the sidebar as a window opens with it: shown, with nothing searched for.
    fn default() -> State {
        State {
            is_shown: true,
            query: String::new(),
        }
    }
}

impl State {
    /// Takes in what happened in the sidebar.
    pub fn update(
        &mut self,
        message: Message,
    ) {
        match message {
            Message::Search(query) => self.query = query,
        }
    }
}

/// Returns the sidebar of `document`: the search, and under it each list narrowed to what it finds.
pub fn view<'a>(
    state: &'a State,
    document: &'a Document,
    help: Help,
) -> Element<'a, Message> {
    let search = field("search", &state.query, Tone::Given)
        .on_input(Message::Search)
        .width(Fill);
    let clear = (!state
        .query
        .is_empty())
    .then(|| signed(Sign::Cross, false).on_press(Message::Search(String::new())));
    let search = row![
        help.of(
            search,
            "Narrows what is listed to what has every word typed here in its name.",
        ),
        clear
    ]
    .spacing(spacing::XS)
    .align_y(Center);
    let lists = List::ALL.map(|list| list::view(list, document, &state.query, help));
    let lists = scrollable(column(lists).spacing(spacing::M));
    container(column![search, lists].spacing(spacing::M))
        .padding(spacing::M)
        .style(theme::container::sheet)
        .width(Fill)
        .height(Fill)
        .boxed()
}
