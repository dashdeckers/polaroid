//! What the sidebar keeps that the file does not, and what happens in it.

use std::path::PathBuf;

use polaroid_core::{Document, Name, Pointer};
use polaroid_edit::{Around, Edit, List as Nodes, Place, Root, free_but, free_name, pasted};
use polaroid_work::Known;
use serde_json::Value;

use super::{List, place};
use crate::clipboard::Clipboard;
use crate::{Canvas, card, carry, clipboard, tags};

/// What the sidebar keeps that the file does not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub is_shown: bool,
    pub query: String,
    /// The entry whose name is typed anew, what is typed, and whether nothing else has that name.
    pub(super) typed: Option<(Name, String, bool)>,
    /// The entry into whose form this was typed at this pointer, and the file does not hold it.
    pub(super) written: Option<(Name, Pointer, String)>,
    /// Whether the tags of the file are listed over what it names.
    pub(super) is_listing: bool,
    /// Whether the clipboard is folded onto the entry that Paste adds.
    pub(super) is_folded: bool,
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
    /// The arrow of this entry was pressed, or its name twice, which lays it open or closes it.
    Toggle(Name),
    /// A group was pressed twice, for the canvas to show this: the editor's to take in.
    Show(Canvas),
    /// This was typed into the field of the name of this entry.
    Typed(Name, String),
    /// Enter was pressed in the field that was typed into.
    Entered,
    /// The field that was typed into lost the focus.
    Left,
    /// This happened to what the cursor carries, which is the editor's to take in.
    Carry(carry::Message),
    /// This happened in the form of this entry: a value's, or an expression's chain.
    Form(Name, card::Message),
    /// The button beside the search was pressed, which lists the tags or closes that list.
    Listing,
    /// This happened to tags, which is the editor's to take in.
    Tags(tags::Message),
    /// This happened to the clipboard, which is the editor's to take in.
    Clip(clipboard::Message),
    /// The arrow of the clipboard was pressed, which folds its list or lays it open.
    Fold,
    /// This entry of the clipboard took a right press, to be named as a group of the file.
    Keep(usize),
    /// This was typed into the field of the name of that group.
    Name(String),
    /// Enter was pressed in the field of the name of that group.
    Named,
    /// A person's word on the library of this plugin: true to load it, false to forget that.
    Trust(String, PathBuf, bool),
    /// Plugins are to be looked for again, which is the editor's to take in.
    Look,
}

impl Default for State {
    /// Returns the sidebar as a window opens with it: shown, with nothing searched for.
    fn default() -> State {
        State {
            is_shown: true,
            query: String::new(),
            typed: None,
            written: None,
            is_listing: false,
            is_folded: false,
            kept: None,
        }
    }
}

impl State {
    /// Shows the sidebar with nothing searched for, and returns the edit that lays the entry
    /// `name` of `document` open there, or that of the plugin of `known` which brings `name`, if
    /// it is closed.
    pub fn open(
        &mut self,
        name: &Name,
        document: &Document,
        known: Option<&Known>,
    ) -> Option<Edit> {
        self.is_shown = true;
        self.query.clear();
        let name = match place(document, name) {
            Some(_) => name.clone(),
            // what a plugin brings is called `<plugin>.<name>`, and its entry `<plugin>.`
            None => {
                let (plugin, _) = name
                    .as_str()
                    .split_once('.')?;
                let library = known?
                    .libraries
                    .iter()
                    .find(|library| library.name == plugin)?;
                Name::from(format!("{}.", library.name).as_str())
            }
        };
        (!is_open(document, &name)).then(|| opens(&name, true))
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
        // a name that the entry brings itself would make the group a card of its own
        let group = |nth: usize, stem: &str| {
            let brought = &clipboard
                .entries
                .get(nth)?
                .fragment;
            Some(free_but(document, around, stem, |name| brought.has(name)))
        };
        match message {
            Message::Search(query) => self.query = query,
            Message::Edit(edit) => return Some(edit),
            Message::Add(list) => {
                let name = free_name(document, around, list.adds()?);
                let put = list.put(&name, Some(Value::Null));
                return Some(Edit::All(vec![put, opens(&name, true)]));
            }
            Message::Toggle(name) => return Some(opens(&name, !is_open(document, &name))),
            Message::Typed(name, text) => {
                let is_free =
                    !text.is_empty() && free_name(document, around, &text).as_str() == text;
                self.typed = Some((name, text, is_free));
            }
            Message::Left | Message::Form(_, card::Message::Left) => self.forget(),
            Message::Keep(nth) => {
                let name = group(nth, "group")?;
                self.kept = Some((nth, name.to_string(), true));
            }
            Message::Name(name) => {
                let (nth, ..) = self.kept.take()?;
                let is_free = !name.is_empty() && group(nth, &name)?.as_str() == name;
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
            Message::Fold => self.is_folded ^= true,
            // a form tells nothing else, and the rest are the editor's or the program's
            Message::Form(..)
            | Message::Tags(_)
            | Message::Trust(..)
            | Message::Look
            | Message::Show(_)
            | Message::Clip(_)
            | Message::Carry(_) => {}
            Message::Entered => {
                let (from, to, _) = self
                    .typed
                    .take_if(|(_, _, is_free)| *is_free)?;
                return Some(Edit::RenameName(from, to.as_str().into()));
            }
        }
        None
    }
}

/// Checks whether the entry `name` is laid open, which `document` keeps in its `ui`.
pub fn is_open(
    document: &Document,
    name: &Name,
) -> bool {
    !document.ui["open"][name.as_str()].is_null()
}

/// Returns the edit that lays the entry `name` open, or closes it.
fn opens(
    name: &Name,
    is_open: bool,
) -> Edit {
    let place = Place {
        root: Root::File,
        at: Pointer::from("/ui/open").join(name.as_str()),
    };
    Edit::Put(place, is_open.then_some(Value::Bool(true)))
}
