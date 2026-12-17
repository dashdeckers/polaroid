//! What the sidebar keeps that the file does not, and what happens in it.

use std::collections::BTreeSet;
use std::path::PathBuf;

use polaroid_core::{Document, Name, Pointer};
use polaroid_edit::{Around, Edit, List as Nodes, free_name, pasted};
use serde_json::Value;

use super::{List, list};
use crate::clipboard::Clipboard;
use crate::{Canvas, card, clipboard, tags};

/// What the sidebar keeps that the file does not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub is_shown: bool,
    pub query: String,
    /// The entries that are laid open.
    pub(super) open: BTreeSet<Name>,
    /// The plugins that are laid open, by their names.
    pub(super) plugins: BTreeSet<String>,
    /// The entry whose name is typed anew, what is typed, and whether nothing else has that name.
    pub(super) typed: Option<(Name, String, bool)>,
    /// The entry dragged by its grip, and the entry whose line the cursor is on.
    pub(super) drag: Option<(Name, Name)>,
    /// The entry into whose form this was typed at this pointer, and the file does not hold it.
    pub(super) written: Option<(Name, Pointer, String)>,
    /// Whether the tags of the file are listed over what it names.
    pub(super) is_listing: bool,
    /// The entry of the clipboard that is named to be a group of the file, the name typed, and
    /// whether nothing else has that name.
    pub(super) kept: Option<(usize, String, bool)>,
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
    /// A group was pressed twice, for the canvas to show this: the editor's to take in.
    Show(Canvas),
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
    /// This happened in the form of this entry: a value's, or an expression's chain.
    Form(Name, card::Message),
    /// The button beside the search was pressed, which lists the tags or closes that list.
    Listing,
    /// This happened to tags, which is the editor's to take in.
    Tags(tags::Message),
    /// This happened to the clipboard, which is the editor's to take in.
    Clip(clipboard::Message),
    /// This entry of the clipboard took a right press, to be named as a group of the file.
    Keep(usize),
    /// This was typed into the field of the name of that group.
    Name(String),
    /// Enter was pressed in the field of the name of that group.
    Named,
    /// A person's word on the library of this plugin: true to load it, false to forget that.
    Trust(String, PathBuf, bool),
    /// The arrow of this plugin was pressed, which lays it open or closes it.
    Unfold(String),
    /// Plugins are to be looked for again, which is the editor's to take in.
    Look,
}

impl Default for State {
    /// Returns the sidebar as a window opens with it: shown, with nothing searched for.
    fn default() -> State {
        State {
            is_shown: true,
            query: String::new(),
            open: BTreeSet::new(),
            plugins: BTreeSet::new(),
            typed: None,
            drag: None,
            written: None,
            is_listing: false,
            kept: None,
        }
    }
}

impl State {
    /// Checks whether the entry `name` is laid open.
    pub fn is_open(
        &self,
        name: &Name,
    ) -> bool {
        self.open
            .contains(name)
    }

    /// Lays the entry `name` open where it is seen: the sidebar shown, and nothing searched
    /// for that would leave the entry out.
    pub fn open(
        &mut self,
        name: Name,
    ) {
        self.is_shown = true;
        self.query.clear();
        self.open
            .insert(name);
    }

    /// Forgets what is typed into a field and the file does not hold.
    pub fn forget(&mut self) {
        self.typed = None;
        self.written = None;
        self.kept = None;
    }

    /// Takes in what happened in the sidebar of `document`: returns the edit it makes, if any.
    pub fn update(
        &mut self,
        message: Message,
        document: &Document,
        around: &Around,
        clipboard: &Clipboard,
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
            Message::Left | Message::Form(_, card::Message::Left) => self.forget(),
            Message::Keep(nth) => {
                let name = free_name(document, around, "group");
                self.kept = Some((nth, name.to_string(), true));
            }
            // a name that the entry brings itself would make the group a card of its own
            Message::Name(name) => {
                let (nth, ..) = self.kept.take()?;
                let entry = clipboard
                    .entries
                    .get(nth)?;
                let is_free = !name.is_empty()
                    && is_free(&name)
                    && !entry
                        .fragment
                        .has(&name);
                self.kept = Some((nth, name, is_free));
            }
            Message::Named => {
                let (nth, name, _) = self
                    .kept
                    .take_if(|(_, _, is_free)| *is_free)?;
                let entry = clipboard
                    .entries
                    .get(nth)?;
                let group = Nodes::Group(Name::from(name.as_str()));
                return Some(pasted(document, around, &group, &entry.fragment));
            }
            Message::Form(_, card::Message::Edit(edit)) => return Some(edit),
            Message::Form(name, card::Message::Wrote(at, text, edit)) => {
                self.written = Some((name, at, text));
                return edit;
            }
            Message::Listing => self.is_listing ^= true,
            Message::Unfold(plugin) => {
                if !self
                    .plugins
                    .remove(&plugin)
                {
                    self.plugins
                        .insert(plugin);
                }
            }
            // a form tells nothing else, and the rest are the editor's or the program's
            Message::Form(..)
            | Message::Tags(_)
            | Message::Trust(..)
            | Message::Look
            | Message::Show(_)
            | Message::Clip(_) => {}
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
