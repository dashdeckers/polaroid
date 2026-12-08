//! The selection: the cards a person picked, what a command makes of them, and the menu's picks.

use std::collections::BTreeSet;

use polaroid_edit::{Edit, List, free_name};
use polaroid_work::Ask;

use super::Editor;
use crate::canvas::menu::{self, Pick};
use crate::{Card, Command, Key};

impl Editor {
    /// Returns the keys of the cards that are selected.
    pub fn selected(&self) -> &BTreeSet<Key> {
        &self.selected
    }

    /// Returns the edit `command` makes of the selected cards; none where it makes none now.
    pub(super) fn of_selected(
        &self,
        command: Command,
    ) -> Option<Edit> {
        let cards: Vec<&Card> = self
            .shown
            .cards
            .iter()
            .filter(|(key, _)| {
                self.selected
                    .contains(*key)
            })
            .map(|(_, card)| card)
            .collect();
        let first = cards.first()?;
        let places = || {
            cards
                .iter()
                .map(|card| card.spot.at)
                .collect()
        };
        let each = |edit: &dyn Fn(&Card) -> Option<Edit>| {
            let edits = cards
                .iter()
                .filter_map(|card| edit(card));
            Edit::All(edits.collect())
        };
        let around = self.told.around();
        let is_group = self
            .document
            .groups
            .contains_key(first.block.as_str())
            || around
                .groups
                .contains_key(first.block.as_str());
        let is_kept = first
            .shown()
            .is_some_and(|output| output.is_kept);
        Some(match command {
            Command::Delete => Edit::Remove(List::File, places()),
            Command::Group => {
                let name = free_name(&self.document, &around, "group");
                Edit::Group(List::File, places(), name)
            }
            Command::Ungroup if cards.len() == 1 && is_group => Edit::Ungroup(first.spot.clone()),
            // all are made what the first is not: open, stopped, kept
            Command::OpenClose => each(&|card| Some(card.set("/ui/open", !first.is_open))),
            Command::StopHere => each(&|card| Some(card.set("/ui/stopped", !first.is_stopped))),
            Command::Keep => each(&|card| {
                let output = card.shown()?;
                Some(Edit::Keep(output.frame.clone(), !is_kept))
            }),
            _ => return None,
        })
    }

    /// Makes `edit` and selects the cards it brought, as the card of a new group: where it
    /// brought none, the selection stays.
    pub(super) fn bring(
        &mut self,
        edit: &Edit,
    ) {
        let keys = |editor: &Editor| -> BTreeSet<Key> {
            editor
                .keys
                .of(&List::File)
                .iter()
                .copied()
                .collect()
        };
        let before = keys(self);
        self.edit(edit);
        let brought: BTreeSet<Key> = keys(self)
            .difference(&before)
            .copied()
            .collect();
        if !brought.is_empty() {
            self.selected = brought;
        }
    }

    /// Does what was picked in the menu, where the menu was opened, and closes the menu.
    pub(super) fn pick(
        &mut self,
        pick: &Pick,
    ) -> Vec<Ask> {
        let at = self.menu.take();
        if let Pick::Command(command) = pick {
            return self.command(*command);
        }
        let around = self.told.around();
        let edit = at.and_then(|(_, at)| menu::picked(pick, at, &self.document, &around));
        if let Some(edit) = edit {
            self.bring(&edit);
        }
        Vec::new()
    }
}
