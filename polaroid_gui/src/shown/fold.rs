//! How the form of a card is folded: the lines it shows, by what a person chose.

use std::collections::HashMap;

use polaroid_core::Pointer;

use self::walk::Walk;
use super::Form;
use crate::Key;

mod walk;

/// What a person chooses of a line of a form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Turn {
    /// Whether the lines under it are folded away.
    Folded,
    /// Whether the fields that are left out of it are shown too.
    Whole,
}

/// What a line of a form is of: the field at a pointer, or the group that field is the first of.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Of {
    Field(Pointer),
    Group(Pointer),
}

/// What a person chose of the lines of forms, by the card and what each line is of.
pub type Folds = HashMap<(Key, Of, Turn), bool>;

/// How a line of a form is folded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fold {
    /// Whether the lines under it are folded away; none where none lie under it.
    pub is_folded: Option<bool>,
    /// How many fields are left out of it, and whether they are shown; none where none are.
    pub rest: Option<(usize, bool)>,
}

/// A line that a form lists.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    /// The row of its field: of the first field of its group, where it is the head of one.
    pub row: usize,
    /// Whether it is the head of a group: the word that the fields of the group stand under.
    pub is_head: bool,
    /// How far it is set in.
    pub depth: usize,
    pub fold: Fold,
    /// What it says of what is set under it while that is folded away.
    pub says: String,
}

impl Form {
    /// Returns the form with the lines that the card of `key` shows of it, as `folds` has them.
    pub(super) fn folded(
        self,
        folds: &Folds,
        key: Key,
    ) -> Form {
        let fault = self
            .faulted
            .and_then(|row| self.fields.get(row))
            .map(|field| field.at.as_str());
        let mut walk = Walk {
            fields: &self.fields,
            chosen: (folds, key),
            fault,
            lines: Vec::new(),
        };
        walk.add(0, None, 0);
        let lines = walk.lines;
        Form { lines, ..self }
    }
}
