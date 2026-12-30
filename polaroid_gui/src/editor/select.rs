//! The selection: what a person picked, what a command makes of it, and the menu's picks.

use std::collections::{BTreeSet, HashSet};
use std::iter;

use polaroid_core::FrameId;
use polaroid_edit::{Edit, free_name, laid};
use polaroid_work::Ask;

use super::Editor;
use super::over::Open;
use crate::canvas::menu::{self, Pick};
use crate::{Card, Command, Key, Lies, Output};

impl Editor {
    /// Returns the cards and chips that are selected.
    pub fn selected(&self) -> &BTreeSet<Lies> {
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
                    .contains(&Lies::Card(**key))
            })
            .filter_map(|key| {
                shown
                    .cards
                    .get(&shown.top(*key))
            })
    }

    /// Returns the edit `command` makes of what is selected; none where it makes none now.
    pub(super) fn of_selected(
        &self,
        command: Command,
    ) -> Option<Edit> {
        let list = &self.shown.list;
        if !list.is_own() {
            return None;
        }
        let cards: Vec<&Card> = self
            .cards()
            .collect();
        let places = || {
            cards
                .iter()
                .map(|card| card.spot.at)
                .collect()
        };
        if command == Command::Delete {
            let selected = &self.selected;
            let chips = selected
                .iter()
                .filter_map(|lies| match lies {
                    Lies::Card(_) => None,
                    Lies::Chip(name) => laid(list, name, None),
                });
            let edits = iter::once(Edit::Remove(list.clone(), places())).chain(chips);
            return (!selected.is_empty()).then(|| Edit::All(edits.collect()));
        }
        let first = cards.first()?;
        let each = |edit: &dyn Fn(&Card) -> Edit| {
            let edits = cards
                .iter()
                .map(|card| edit(card));
            Edit::All(edits.collect())
        };
        Some(match command {
            Command::Group => {
                let name = free_name(&self.document, &self.told.around(), "group");
                Edit::Group(list.clone(), places(), name)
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

    /// Keeps `frames`, or lets them go: in the file, and those of a node inside a group card, which
    /// the file cannot keep, in the window alone.
    pub(super) fn keep(
        &mut self,
        frames: Vec<FrameId>,
        is_kept: bool,
    ) {
        // the path of a node inside a group has a `/`
        let (inner, own): (Vec<_>, Vec<_>) = frames
            .into_iter()
            .partition(|frame| {
                frame
                    .node
                    .as_str()
                    .contains('/')
            });
        let tick = |frame| {
            self.keys
                .tick(&self.document, &self.told, frame)
        };
        let ticks: HashSet<_> = inner
            .iter()
            .filter_map(tick)
            .collect();
        // a tick changes what a Run asks, as an edit does
        self.said.run = None;
        match is_kept {
            true => self
                .chosen
                .ticked
                .extend(ticks),
            false => self
                .chosen
                .ticked
                .retain(|tick| !ticks.contains(tick)),
        }
        if !own.is_empty() {
            let keeps = own
                .into_iter()
                .map(|frame| Edit::Keep(frame, is_kept));
            self.edit(&Edit::All(keeps.collect()));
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
        let brought: BTreeSet<Lies> = keys(self)
            .difference(&before)
            .copied()
            .map(Lies::Card)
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
        let Some(Open::Menu(at)) = self.open.take() else {
            return Vec::new();
        };
        match pick {
            Pick::Command(Command::Paste) => {
                self.paste(Some(at));
                return Vec::new();
            }
            Pick::Command(command) => return self.command(*command),
            _ => {}
        }
        let around = self.told.around();
        let list = &self.shown.list;
        if let Some(edit) = menu::picked(pick, at, &self.document, &around, list) {
            self.bring(&edit);
        }
        Vec::new()
    }
}
