//! How the form of a card is folded: the lines it shows, by what a person chose.

use std::collections::{HashMap, HashSet};

use polaroid_core::Pointer;
use polaroid_form::{Control, Field, Stands};

use super::Form;
use crate::Key;

/// The most fields that an object shows whole by itself.
const FEW: usize = 6;

/// What a person chooses of a line of a form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Turn {
    /// Whether the lines under it are folded away.
    Folded,
    /// Whether the fields that are left out of it are shown too.
    Whole,
}

/// What a person chose of the lines of forms, by the card and the field of each.
pub type Folds = HashMap<(Key, Pointer, Turn), bool>;

/// How a line of a form is folded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fold {
    /// Whether the lines under it are folded away; none where none lie under it.
    pub is_folded: Option<bool>,
    /// How many fields are left out of it, and whether they are shown; none where none are.
    pub rest: Option<(usize, bool)>,
}

/// Checks whether `at` lies under `above`.
fn is_under(
    at: &str,
    above: &str,
) -> bool {
    at.strip_prefix(above)
        .is_some_and(|rest| rest.starts_with('/'))
}

/// Checks whether `field` is set: held by the file, missing from it, or pinned by its schema.
fn is_set(field: &Field) -> bool {
    matches!(field.stands, Stands::Given | Stands::Missing) || field.look.is_pinned
}

/// Returns the fields that lie right under the one of `row`.
fn parts(
    fields: &[Field],
    row: usize,
) -> impl Iterator<Item = &Field> {
    let above = fields
        .get(row)
        .map_or("", |field| field.at.as_str());
    fields
        .iter()
        .skip(row + 1)
        .take_while(move |field| is_under(field.at.as_str(), above))
        // the last key of one right under it begins where it ends
        .filter(move |field| {
            field
                .at
                .as_str()
                .rfind('/')
                == Some(above.len())
        })
}

impl Form {
    /// Returns the form with the lines that the card of `key` shows of it. An object of more
    /// than a few fields shows those that are set, and the rest once it is chosen whole. A line
    /// is folded with all under it: by itself while nothing is set there. And what holds the
    /// fault is shown whatever was chosen.
    pub(super) fn folded(
        self,
        folds: &Folds,
        key: Key,
    ) -> Form {
        let fields = &self.fields;
        let fault = self
            .faulted
            .and_then(|row| fields.get(row))
            .map(|field| field.at.as_str());
        let holds = |at: &str| fault.is_some_and(|fault| fault == at || is_under(fault, at));
        let is_shown = |part: &Field| is_set(part) || holds(part.at.as_str());
        let chosen = |field: &Field, turn| {
            folds
                .get(&(key, field.at.clone(), turn))
                .copied()
        };
        // the objects that show no field left out, and the line all under which is hidden
        let (mut narrow, mut hidden) = (HashSet::new(), None);
        let mut lines = Vec::new();
        for (row, field) in fields
            .iter()
            .enumerate()
        {
            let at = field.at.as_str();
            if hidden.is_some_and(|hidden| is_under(at, hidden)) {
                continue;
            }
            let above = at
                .rsplit_once('/')
                .map_or("", |(above, _)| above);
            hidden = (row > 0 && narrow.contains(above) && !is_shown(field)).then_some(at);
            if hidden.is_some() {
                continue;
            }
            let left = parts(fields, row)
                .filter(|part| !is_set(part))
                .count();
            let is_long = field.control.held() == &Control::Object
                && parts(fields, row).count() > FEW
                && left > 0;
            let whole = chosen(field, Turn::Whole);
            let is_whole = whole.unwrap_or(!is_long);
            // nothing asked of a line under which nothing is set leaves it folded, and the
            // form as a whole is never folded away
            let is_folded = parts(fields, row)
                .any(|part| is_whole || is_shown(part))
                .then(|| chosen(field, Turn::Folded).unwrap_or(!is_set(field) && whole.is_none()))
                .map(|is_folded| is_folded && !holds(at))
                .filter(|_| row > 0);
            if !is_whole {
                narrow.insert(at);
            }
            hidden = (is_folded == Some(true)).then_some(at);
            let rest = is_long.then_some((left, is_whole));
            lines.push((row, Fold { is_folded, rest }));
        }
        Form { lines, ..self }
    }

    /// Returns what the folded line of `row` says of what lies under it: how many items a list
    /// has, and else the fields that are set.
    pub fn says(
        &self,
        row: usize,
    ) -> String {
        let parts = parts(&self.fields, row);
        let held = self
            .fields
            .get(row)
            .map(|field| field.control.held());
        match held {
            Some(Control::List(_)) => parts
                .count()
                .to_string(),
            _ => parts
                .filter(|part| is_set(part))
                .map(|part| part.label.as_str())
                .collect::<Vec<_>>()
                .join(", "),
        }
    }
}
