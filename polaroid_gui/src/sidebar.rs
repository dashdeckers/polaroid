//! The sidebar: what the file names, in four lists, and a search over them.

mod entry;
mod list;
mod listed;
mod open;

use std::collections::BTreeSet;

use iced::widget::{column, container, mouse_area, row, scrollable};
use iced::{Center, Element, Fill, Widget};
use indexmap::IndexMap;
use polaroid_core::{Document, Name, Pointer};
use polaroid_edit::{Around, Edit, free_name};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::{self, spacing};
use polaroid_iced::{Help, Sign, field, signed};
use serde_json::Value;

pub use self::list::List;
use crate::{Form, card};

/// What the sidebar keeps that the file does not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub is_shown: bool,
    pub query: String,
    /// The entries that are laid open.
    open: BTreeSet<Name>,
    /// The entry whose name is typed anew, what is typed, and whether nothing else has that name.
    typed: Option<(Name, String, bool)>,
    /// The entry dragged by its grip, and the entry whose line the cursor is on.
    drag: Option<(Name, Name)>,
    /// The value into whose form this was typed at this pointer, and the file does not hold it.
    written: Option<(Name, Pointer, String)>,
}

/// What the sidebar is drawn of: what it keeps, the file, and the forms of the file's values.
#[derive(Clone, Copy)]
pub struct Drawn<'a> {
    pub state: &'a State,
    pub document: &'a Document,
    pub values: &'a IndexMap<Name, Form>,
    pub help: Help,
}

/// What happens in the sidebar.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// This is typed into the search, or nothing once its cross was pressed.
    Search(String),
    /// A person changed the file.
    Edit(Edit),
    /// The `+` of this list was pressed.
    Add(List),
    /// The arrow of this entry was pressed, which lays it open or closes it.
    Toggle(Name),
    /// This was typed into the field of the name of this entry.
    Typed(Name, String),
    /// Enter was pressed in the field that was typed into.
    Entered,
    /// The field that was typed into lost the focus.
    Left,
    /// The grip of this entry was pressed.
    Grab(Name),
    /// The cursor came onto the line of this entry while another is dragged.
    Over(Name),
    /// The button was let go in the sidebar.
    Drop,
    /// This happened in the form of this value.
    Form(Name, card::Message),
}

impl Default for State {
    /// Returns the sidebar as a window opens with it: shown, with nothing searched for.
    fn default() -> State {
        State {
            is_shown: true,
            query: String::new(),
            open: BTreeSet::new(),
            typed: None,
            drag: None,
            written: None,
        }
    }
}

impl State {
    /// Takes in what happened in the sidebar of `document`: returns the edit it makes, if any.
    pub fn update(
        &mut self,
        message: Message,
        document: &Document,
        around: &Around,
    ) -> Option<Edit> {
        let is_free = |name: &str| free_name(document, around, name).as_str() == name;
        match message {
            Message::Search(query) => self.query = query,
            Message::Edit(edit) => return Some(edit),
            Message::Add(list) => {
                let name = free_name(document, around, list.adds()?);
                self.open
                    .insert(name.clone());
                return Some(list.put(&name, Some(Value::Null)));
            }
            Message::Toggle(name) => {
                if !self
                    .open
                    .remove(&name)
                {
                    self.open
                        .insert(name);
                }
            }
            Message::Typed(name, text) => {
                let is_free = !text.is_empty() && is_free(&text);
                self.typed = Some((name, text, is_free));
            }
            Message::Left | Message::Form(_, card::Message::Left) => {
                self.typed = None;
                self.written = None;
            }
            Message::Form(_, card::Message::Edit(edit)) => return Some(edit),
            Message::Form(name, card::Message::Wrote(at, text, edit)) => {
                self.written = Some((name, at, text));
                return edit;
            }
            // a form tells nothing else
            Message::Form(..) => {}
            // a name that is empty or another's stays in the field, and renames nothing
            Message::Entered => {
                let (from, to, _) = self
                    .typed
                    .take_if(|(_, _, is_free)| *is_free)?;
                let to = Name::from(to.as_str());
                self.open
                    .remove(&from);
                self.open
                    .insert(to.clone());
                return Some(Edit::RenameName(from, to));
            }
            Message::Grab(name) => self.drag = Some((name.clone(), name)),
            Message::Over(over) => {
                if let Some((_, place)) = &mut self.drag {
                    *place = over;
                }
            }
            // let go on the line of another, it takes the place that one has in the file
            Message::Drop => {
                let (name, over) = self
                    .drag
                    .take()
                    .filter(|(name, over)| name != over)?;
                return Some(Edit::Order(name, list::place(document, &over)?));
            }
        }
        None
    }
}

/// Returns the sidebar as it is `drawn`: the search, and each list narrowed to what it finds.
pub fn view(drawn: Drawn<'_>) -> Element<'_, Message> {
    let Drawn { state, help, .. } = drawn;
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
    let lists = List::ALL.map(|list| listed::view(list, drawn));
    // the scrollbar beside what is listed, not over it
    let lists = scrollable(column(lists).spacing(spacing::M)).spacing(spacing::XS);
    let sheet = container(column![search, lists].spacing(spacing::M))
        .padding(spacing::M)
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
