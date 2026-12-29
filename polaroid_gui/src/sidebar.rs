//! The sidebar: what the file names, in four lists, a search over them, what was copied, and
//! the plugins found.

mod clipboard;
mod entry;
mod list;
mod listed;
mod open;
mod plugins;
mod state;

use iced::widget::{button, column, container, mouse_area, row, scrollable, text};
use iced::{Center, Element, Fill, Widget, padding};
use indexmap::IndexMap;
use polaroid_core::{Document, Name};
use polaroid_iced::theme::field::{PAD, Tone};
use polaroid_iced::theme::{self, size, spacing};
use polaroid_iced::{Help, Sign, field, leave, reserve, signed};
use polaroid_work::Known;

pub use self::clipboard::NAME;
pub use self::list::List;
pub(crate) use self::list::place;
pub use self::listed::finds;
pub use self::open::view as opened;
pub use self::state::{Message, State};
use crate::clipboard::Clipboard;
use crate::{Command, Form, card, carry, tags};

/// What the sidebar is drawn of: what it keeps, the file, and the forms of what the file names.
#[derive(Clone, Copy)]
pub struct Drawn<'a> {
    pub state: &'a State,
    pub document: &'a Document,
    pub values: &'a IndexMap<Name, Form>,
    pub expressions: &'a IndexMap<Name, Form>,
    /// How a person chose the chains of expressions to be drawn, and the methods there are.
    pub chain: card::chain::Chains<'a>,
    pub carry: &'a carry::State,
    pub tags: &'a tags::State,
    /// What the workers know of the file's surroundings, once one told.
    pub known: Option<&'a Known>,
    pub clipboard: &'a Clipboard,
    pub help: Help,
}

/// Returns the sidebar as it is `drawn`: the search, and each list narrowed to what it finds.
pub fn view(drawn: Drawn<'_>) -> Element<'_, Message> {
    let Drawn {
        state,
        document,
        help,
        ..
    } = drawn;
    let search = field("search", &state.query, Tone::Given)
        .on_input(Message::Search)
        .width(Fill);
    let clear = (!state
        .query
        .is_empty())
    .then(|| signed(Sign::Cross, false).on_press(Message::Search(String::new())));
    let listing = button(text("tags").size(size::NOTE))
        .padding(PAD)
        .style(theme::button::selected(state.is_listing))
        .on_press(Message::Listing);
    let search = row![
        help.of(
            listing,
            "Lists the tags in use, to rename each, to give it another colour or to take it \
             off everything; or closes that list.",
        ),
        help.of(
            leave(search, None),
            "Narrows what is listed to what has every word typed here in its name or in one \
             of its tags.",
        ),
        clear
    ]
    .spacing(spacing::XS)
    .padding(padding::right(spacing::M))
    .align_y(Center);
    let lists = List::ALL.map(|list| listed::view(list, drawn));
    let listed = state
        .is_listing
        .then(|| tags::list(drawn.tags, document, &state.query).map(Message::Tags));
    let plugins = drawn
        .known
        .map(|known| plugins::view(known, state, help));
    let copied = clipboard::view(drawn.clipboard, state, help);
    let lists = column![
        listed,
        column(lists).spacing(spacing::M),
        copied,
        plugins
    ]
    .spacing(spacing::M)
    // the room of the scrollbar, whether it shows or not
    .padding(padding::right(spacing::M));
    let lists = reserve(scrollable(lists), Command::is_reserved);
    let sheet = container(column![search, lists].spacing(spacing::M))
        .padding(padding::all(spacing::M).right(0.0))
        .style(theme::container::sheet)
        .width(Fill)
        .height(Fill);
    // a drag ends where the button is let go, and one that left the sidebar is on no line
    match &state.drag {
        Some((name, _)) => mouse_area(sheet)
            .on_release(Message::Drop)
            .on_exit(Message::Over(name.clone()))
            .boxed(),
        None => sheet.boxed(),
    }
}
