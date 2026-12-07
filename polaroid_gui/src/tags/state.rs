//! What is open for tags and the file does not hold: a picker, and a tag that is named anew.

use std::mem;

use polaroid_core::Document;
use polaroid_edit::Edit;

use super::{Carrier, retagged, ticked};

/// What is open for tags.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// What the picker is open for, and what is typed there for a new tag.
    pub(super) picking: Option<(Carrier, String)>,
    /// The tag that is named anew in the list of tags, and what is typed for it.
    pub(super) naming: Option<(String, String)>,
}

/// What happens to tags.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// A right press asked for the picker of the tags of this, or a press beside it closed it.
    Pick(Option<Carrier>),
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
    /// Takes in what happened to the tags of `document`: returns the edit it makes, if any.
    pub fn update(
        &mut self,
        message: Message,
        document: &Document,
    ) -> Option<Edit> {
        match message {
            Message::Pick(carrier) => {
                self.picking = carrier.map(|carrier| (carrier, String::new()))
            }
            Message::Typed(text) => {
                if let Some((_, typed)) = &mut self.picking {
                    *typed = text;
                }
            }
            // what the picker is of carries the tag that was typed, and the field is empty again
            Message::Entered => {
                let (carrier, typed) = self
                    .picking
                    .as_mut()?;
                let tag = mem::take(typed);
                let tag = tag.trim();
                return (!tag.is_empty()).then(|| ticked(document, carrier, tag, true));
            }
            Message::Named(tag, text) => self.naming = Some((tag, text)),
            Message::Left => self.naming = None,
            Message::Renamed => {
                let (old, new) = self.naming.take()?;
                return retagged(document, &old, Some(new.trim()));
            }
            Message::Edit(edit) => return Some(edit),
        }
        None
    }
}
