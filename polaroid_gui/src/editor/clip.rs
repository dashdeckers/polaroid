//! The clipboard as the editor uses it: the selected cards copied, and an entry pasted.

use iced::Point;
use polaroid_edit::{Edit, copied, pasted};

use super::over::Open;
use super::{Deed, Editor};
use crate::clipboard::{Clipboard, Entry, Message};
use crate::theme::tile::SPREAD;

impl Editor {
    /// Returns the clipboard, which the program writes to its file.
    pub fn clipboard(&self) -> &Clipboard {
        &self.clipboard
    }

    /// Takes in what happened to the clipboard: a copy takes the selected cards with the names
    /// they need, and a cut removes them then. Returns what the program is to do.
    pub(super) fn clip(
        &mut self,
        message: Message,
    ) -> Vec<Deed> {
        match message {
            Message::Copy(time, is_cut) => {
                let places: Vec<usize> = self
                    .cards()
                    .map(|card| card.spot.at)
                    .collect();
                let around = self.told.around();
                let fragment = copied(&self.document, &around, &self.shown.list, &places);
                if fragment
                    .nodes
                    .is_empty()
                {
                    return Vec::new();
                }
                self.clipboard
                    .add(Entry { time, fragment });
                if is_cut {
                    let list = self
                        .shown
                        .list
                        .clone();
                    self.edit(&Edit::Remove(list, places));
                }
                let text = self
                    .clipboard
                    .text(&self.document);
                let mut deeds = vec![Deed::Keep];
                deeds.extend(text.map(Deed::Hand));
                return deeds;
            }
            Message::Unkept(why) => self.said.failed = Some(why),
            message @ Message::Remove(_) => {
                self.clipboard
                    .update(message);
                return vec![Deed::Keep];
            }
            message => self
                .clipboard
                .update(message),
        }
        Vec::new()
    }

    /// Adds what the chosen entry of the clipboard holds to the canvas shown, under ids that
    /// are free, and selects it: its top left where the menu is open, or else a step in from
    /// the corner of what the canvas shows; and a step on where a card lies there.
    pub(super) fn paste(&mut self) {
        let Some(entry) = self
            .clipboard
            .chosen()
        else {
            return;
        };
        let at = match self.open {
            Some(Open::Menu(at)) => at,
            _ => self
                .board()
                .at(Point::new(SPREAD, SPREAD)),
        };
        let fragment = entry
            .fragment
            .clone()
            .moved_to(at.x.round().into(), at.y.round().into());
        let around = self.told.around();
        let edit = pasted(&self.document, &around, &self.shown.list, &fragment);
        self.bring(&edit);
    }
}
