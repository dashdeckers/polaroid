//! The selection: the cards a person picked, what a command makes of them, and the menu's picks.

use std::collections::BTreeSet;

use polaroid_core::FrameId;
use polaroid_edit::{Edit, free_name};
use polaroid_work::Ask;

use super::Editor;
use crate::canvas::menu::{self, Pick};
use crate::{Canvas, Card, Command, Key, Output};

impl Editor {
    /// Returns the keys of the cards that are selected.
    pub fn selected(&self) -> &BTreeSet<Key> {
        &self.selected
    }

    /// Returns the selected cards, in the order their nodes stand: of a stack, the one on top.
    pub(super) fn cards(&self) -> impl Iterator<Item = &Card> {
        let shown = &self.shown;
        shown
            .cards
            .keys()
            .filter(|key| {
                self.selected
                    .contains(*key)
            })
            .filter_map(|key| {
                shown
                    .cards
                    .get(&shown.top(*key))
            })
    }

    /// Returns the edit `command` makes of the selected cards; none where it makes none now.
    pub(super) fn of_selected(
        &self,
        command: Command,
    ) -> Option<Edit> {
        let cards: Vec<&Card> = self
            .cards()
            .collect();
        let first = cards.first()?;
        let list = || {
            self.shown
                .list
                .clone()
        };
        let places = || {
            cards
                .iter()
                .map(|card| card.spot.at)
                .collect()
        };
        let each = |edit: &dyn Fn(&Card) -> Edit| {
            let edits = cards
                .iter()
                .map(|card| edit(card));
            Edit::All(edits.collect())
        };
        Some(match command {
            Command::Delete => Edit::Remove(list(), places()),
            Command::Group => {
                let name = free_name(&self.document, &self.told.around(), "group");
                Edit::Group(list(), places(), name)
            }
            Command::Ungroup
                if cards.len() == 1
                    && first
                        .opens
                        .is_some() =>
            {
                Edit::Ungroup(first.spot.clone())
            }
            // all are made what the first is not: open, stopped
            Command::OpenClose => each(&|card| card.set("/ui/open", !first.is_open)),
            Command::StopHere => each(&|card| card.set("/ui/stopped", !first.is_stopped)),
            _ => return None,
        })
    }

    /// Returns the frames the selected cards show, and whether the first of them is kept.
    pub(super) fn shows(&self) -> Option<(Vec<FrameId>, bool)> {
        let shown: Vec<&Output> = self
            .cards()
            .filter_map(Card::shown)
            .collect();
        let frames = shown
            .iter()
            .filter_map(|output| output.path.clone());
        Some((
            frames.collect(),
            shown
                .first()?
                .is_kept,
        ))
    }

    /// Keeps `frames`, or lets them go: in the file, and inside a group card, where the file
    /// cannot keep a frame, in the window alone.
    pub(super) fn keep(
        &mut self,
        frames: Vec<FrameId>,
        is_kept: bool,
    ) {
        if self.chosen.canvas == Canvas::File {
            let keeps = frames
                .into_iter()
                .map(|frame| Edit::Keep(frame, is_kept));
            return self.edit(&Edit::All(keeps.collect()));
        }
        match is_kept {
            true => self
                .chosen
                .ticked
                .extend(frames),
            false => self
                .chosen
                .ticked
                .retain(|frame| !frames.contains(frame)),
        }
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
                .of(&editor.shown.list)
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
        match pick {
            Pick::Command(Command::Paste) => {
                self.paste(at.map(|(_, at)| at));
                return Vec::new();
            }
            Pick::Command(command) => return self.command(*command),
            _ => {}
        }
        let around = self.told.around();
        let list = &self.shown.list;
        let edit = at.and_then(|(_, at)| menu::picked(pick, at, &self.document, &around, list));
        if let Some(edit) = edit {
            self.bring(&edit);
        }
        Vec::new()
    }
}
