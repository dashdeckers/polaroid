//! The walk over the fields of a form that lists the lines it shows.

use polaroid_form::{Control, Field, Stands};

use super::{Fold, Folds, Listed, Of, Turn};
use crate::Key;

/// The most fields that an object shows whole by itself, and the most items that a list does.
const FEW: usize = 6;
const SHORT: usize = 12;

/// Checks whether `field` is set: held by the file, missing from it, or pinned by its schema.
fn is_set(field: &Field) -> bool {
    matches!(field.stands, Stands::Given | Stands::Missing) || field.look.is_pinned
}

/// What the lines of a form are worked out of, and the lines so far.
pub(super) struct Walk<'a> {
    pub(super) fields: &'a [Field],
    /// What was chosen of the lines of forms, and the card of this one.
    pub(super) chosen: (&'a Folds, Key),
    /// Where the fault of the form is said.
    pub(super) fault: Option<&'a str>,
    pub(super) lines: Vec<Listed>,
}

impl<'a> Walk<'a> {
    /// Returns the rows of the fields that lie right under the one of `row`.
    fn parts(
        &self,
        row: usize,
    ) -> Vec<usize> {
        let above = self
            .fields
            .get(row)
            .map_or("", |field| field.at.as_str());
        let under = |field: &Field| {
            let at = field.at.as_str();
            at.strip_prefix(above)
                .filter(|rest| rest.starts_with('/'))
                .map(|rest| rest.rfind('/') == Some(0))
        };
        let below = self
            .fields
            .iter()
            .enumerate()
            .skip(row + 1);
        below
            .map_while(|(part, field)| Some((part, under(field)?)))
            .filter_map(|(part, is_right_under)| is_right_under.then_some(part))
            .collect()
    }

    /// Returns the word of the group that the schema has the field of `row` in.
    fn group(
        &self,
        row: &usize,
    ) -> Option<&'a str> {
        let field = self
            .fields
            .get(*row)?;
        field
            .look
            .group
            .as_deref()
    }

    /// Checks whether the fault is said at `field` or under it.
    fn holds(
        &self,
        field: &Field,
    ) -> bool {
        self.fault
            .and_then(|fault| fault.strip_prefix(field.at.as_str()))
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }

    /// Returns the field of `row` where it is shown whatever is left out: one that is set,
    /// or that holds the fault.
    fn kept(
        &self,
        row: &usize,
    ) -> Option<&'a Field> {
        self.fields
            .get(*row)
            .filter(|field| is_set(field) || self.holds(field))
    }

    /// Returns the line of `field`, or of the head of the group it is the first of, over the
    /// rows of `parts`, and those of them that it shows. An object of more than a few fields,
    /// and every group, shows the fields that are set and the rest once it is chosen whole. A
    /// line is folded with all under it, by itself while nothing is set there and while it is
    /// a list of more than a dozen items; what holds the fault is never folded, and neither is
    /// the form as a whole.
    fn listed(
        &self,
        field: &Field,
        (row, is_head, depth): (usize, bool, usize),
        parts: &[usize],
    ) -> (Listed, Vec<usize>) {
        // the fields of a group are counted with their group, and a group is always shown
        let is_own = |part: &usize| {
            is_head
                || self
                    .group(part)
                    .is_none()
        };
        let kept: Vec<&Field> = parts
            .iter()
            .filter_map(|part| self.kept(part))
            .collect();
        let own = parts
            .iter()
            .filter(|part| is_own(part));
        let left = own
            .clone()
            .filter(|part| {
                self.kept(part)
                    .is_none()
            })
            .count();
        let is_many = is_head || field.control.held() == &Control::Object && own.count() > FEW;
        let has_rest = is_many && left > 0;
        let of = match is_head {
            true => Of::Group(field.at.clone()),
            false => Of::Field(field.at.clone()),
        };
        let (folds, key) = self.chosen;
        let chosen = |turn| {
            folds
                .get(&(key, of.clone(), turn))
                .copied()
        };
        let whole = chosen(Turn::Whole);
        let is_whole = whole.unwrap_or(!has_rest);
        let under: Vec<usize> = parts
            .iter()
            .copied()
            .filter(|part| {
                is_whole
                    || !is_own(part)
                    || self
                        .kept(part)
                        .is_some()
            })
            .collect();
        let (is_set, holds) = match is_head {
            true => (
                !kept.is_empty(),
                kept.iter()
                    .any(|part| self.holds(part)),
            ),
            false => (is_set(field), self.holds(field)),
        };
        let is_list = !is_head && matches!(field.control.held(), Control::List(_));
        let is_long = is_list && parts.len() > SHORT;
        let is_folded = (!under.is_empty() && (row > 0 || is_head)).then(|| {
            let asked = chosen(Turn::Folded);
            asked.unwrap_or(!is_set && whole.is_none() || is_long) && !holds
        });
        let says = match is_list {
            true => parts
                .len()
                .to_string(),
            false => kept
                .iter()
                .map(|part| part.label.as_str())
                .collect::<Vec<_>>()
                .join(", "),
        };
        let rest = has_rest.then_some((left, is_whole));
        let fold = Fold { is_folded, rest };
        let listed = Listed {
            row,
            is_head,
            depth,
            fold,
            says,
        };
        (listed, under)
    }

    /// Adds the line of the field of `row`, or the head of the `group` it is the first of, and
    /// the lines under it: the fields of no group first, then each group under its word.
    pub(super) fn add(
        &mut self,
        row: usize,
        group: Option<Vec<usize>>,
        depth: usize,
    ) {
        let Some(field) = self.fields.get(row) else {
            return;
        };
        let is_head = group.is_some();
        let parts = group.unwrap_or_else(|| self.parts(row));
        let (listed, under) = self.listed(field, (row, is_head, depth), &parts);
        let is_folded = listed
            .fold
            .is_folded
            == Some(true);
        self.lines
            .push(listed);
        if is_folded {
            return;
        }
        let depth = depth + usize::from(row > 0 || is_head);
        let mut groups: Vec<(&str, Vec<usize>)> = Vec::new();
        for part in under {
            let group = self
                .group(&part)
                .filter(|_| !is_head);
            let Some(group) = group else {
                self.add(part, None, depth);
                continue;
            };
            match groups
                .iter_mut()
                .find(|(word, _)| *word == group)
            {
                Some((_, rows)) => rows.push(part),
                None => groups.push((group, vec![part])),
            }
        }
        for (_, rows) in groups {
            if let Some(first) = rows.first() {
                self.add(*first, Some(rows), depth);
            }
        }
    }
}
