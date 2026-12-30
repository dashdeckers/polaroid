//! What is typed for tags and the file does not hold: a new tag, and the new name of one.

use std::mem;

use polaroid_core::{Document, Name};
use polaroid_edit::Edit;

use super::{Carrier, retagged, ticked};
use crate::glass;

/// What is typed for tags.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// What is typed in the picker for a new tag.
    pub(crate) typed: String,
    /// The tag that is named anew in the list of tags, and what is typed for it.
    pub(crate) naming: Option<(String, String)>,
}

/// What happens to tags.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// A right press asked for the picker of the tags of this name: the editor's to open.
    Pick(Name),
    /// This is typed in the picker for a new tag.
    Typed(String),
    /// Enter was pressed in the picker.
    Entered,
    /// This is typed for the name of this tag in the list of tags.
    Named(String, String),
    /// Enter was pressed in the field of a tag's name.
    Renamed,
    /// The field of a tag's name lost the focus.
    Left,
    /// A person changed the tags of the file.
    Edit(Edit),
}

impl State {
    /// Takes in what happened to the tags of `document`, while the picker is open for `carrier`:
    /// returns the edit it makes, if any. A tag that is named anew keeps its tick in `glass`.
    pub fn update(
        &mut self,
        message: Message,
        document: &Document,
        carrier: Option<&Carrier>,
        glass: &mut glass::State,
    ) -> Option<Edit> {
        match message {
            Message::Pick(_) => {}
            Message::Typed(text) => self.typed = text,
            // what the picker is of carries the tag that was typed, and the field is empty again
            Message::Entered => {
                let tag = mem::take(&mut self.typed);
                let tag = tag.trim();
                return (!tag.is_empty()).then_some(ticked(document, carrier?, tag, true));
            }
            Message::Named(tag, text) => self.naming = Some((tag, text)),
            Message::Left => self.naming = None,
            Message::Renamed => {
                let (old, new) = self.naming.take()?;
                let edit = retagged(document, &old, Some(new.trim()))?;
                glass.rename(old, new.trim());
                return Some(edit);
            }
            Message::Edit(edit) => return Some(edit),
        }
        None
    }
}
