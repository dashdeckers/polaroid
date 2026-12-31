//! The commands as the editor does them, and when it does them.

use std::sync::Arc;

use polaroid_iced::Help;
use polaroid_iced::theme::{DARK, LIGHT};

use super::message::STOPPED;
use super::{Deed, Editor, Mode};
use crate::{Canvas, Command, File, Lies, Shown, Step};

impl Editor {
    /// Checks whether `command` can be done now; one that cannot takes no press and no key.
    pub fn takes(
        &self,
        command: Command,
    ) -> bool {
        let is_typed = matches!(&self.typing, Some(typing) if typing.edit.is_some());
        match command {
            Command::Save => self.is_unsaved() || is_typed,
            Command::Undo => self.undo.has(true) || is_typed || self.is_naming(),
            Command::Redo => self.undo.has(false),
            Command::Reset => self.is_named(),
            Command::Run => !self.is_collecting,
            Command::Stop => self.is_collecting,
            // a Run under way is ended by Stop alone, so that Clear never ends one while it writes
            Command::Clear => !self.is_collecting && self.told.held() > 0,
            Command::SelectAll => {
                let Shown { cards, chips, .. } = &self.shown;
                !(cards.is_empty() && chips.is_empty())
            }
            Command::Delete
            | Command::Group
            | Command::Ungroup
            | Command::OpenClose
            | Command::StopHere => self
                .of_selected(command)
                .is_some(),
            Command::Keep => self
                .shows()
                .is_some(),
            Command::Leave => self.chosen.canvas != Canvas::File,
            Command::Copy => self
                .cards()
                .next()
                .is_some(),
            // a cut is a copy and a delete
            Command::Cut => self.takes(Command::Copy) && self.takes(Command::Delete),
            Command::Paste => self
                .clipboard
                .chosen()
                .is_some_and(|_| {
                    self.shown
                        .list
                        .is_own()
                }),
            _ => true,
        }
    }

    /// Checks whether a name is typed that is given to nothing yet: of an entry, a copy or a tag.
    fn is_naming(&self) -> bool {
        self.sidebar
            .is_naming(&self.document)
            || self
                .tags
                .naming
                .is_some()
    }

    /// Checks whether what `command` switches is on now: the sidebar, Help, the dark scheme.
    pub fn is_on(
        &self,
        command: Command,
    ) -> bool {
        match command {
            Command::Names => {
                self.sidebar
                    .is_shown
            }
            Command::Help => self.help.0,
            Command::Scheme => self.scheme.is_dark,
            _ => false,
        }
    }

    /// Checks whether the runner holds or collects something of the file shown.
    pub fn holds(&self) -> bool {
        self.is_collecting
            || self
                .told
                .collected
                .is_some()
    }

    /// Makes the edit that an id typed waits to make, if one does.
    pub(super) fn give(&mut self) {
        if let Some(typing) = &mut self.typing
            && let Some(edit) = typing.edit.take()
        {
            self.edit(&edit);
        }
    }

    /// Does `command` if it can be done now, and returns what the program is to do.
    pub(super) fn command(
        &mut self,
        command: Command,
    ) -> Vec<Deed> {
        // a command is done to what is typed, as if its field were left
        self.give();
        match command {
            _ if !self.takes(command) => {}
            Command::New => {
                // another file is another session with a log of its own
                let mut deeds = vec![Deed::Begin];
                deeds.extend(self.replace(File::empty(), None));
                return deeds;
            }
            Command::Reset => return self.reset(),
            Command::Load => return vec![Deed::Load],
            Command::Copy => return vec![Deed::Stamp(false)],
            Command::Cut => return vec![Deed::Stamp(true)],
            // the board shows all the cards of a canvas it is given no view of
            Command::Fit => {
                self.boards
                    .remove(&self.chosen.canvas);
            }
            Command::Paste => self.paste(),
            Command::Save => {
                return match self.file.path() {
                    Some(path) => self.save(path.to_path_buf()),
                    None => vec![Deed::Name],
                };
            }
            // the name is the newest thing typed, and is in no file: it goes alone
            Command::Undo if self.is_naming() => {
                self.sidebar
                    .forget();
                self.tags.naming = None;
            }
            Command::Undo => return self.go(true),
            Command::Redo => return self.go(false),
            Command::Run => {
                // a check went with the lost worker, so the first press after it asks that anew
                if self
                    .lost
                    .take()
                    .is_some()
                {
                    self.checking = None;
                }
                return Vec::from_iter(self.run());
            }
            Command::Stop => {
                self.said.run = Some(STOPPED);
                return vec![self.end()];
            }
            Command::Clear => return vec![self.end()],
            Command::Names => {
                self.sidebar
                    .is_shown ^= true
            }
            Command::Help => self.help = Help(!self.help.0),
            Command::Scheme => {
                self.scheme = match self.scheme.is_dark {
                    true => &LIGHT,
                    false => &DARK,
                };
            }
            Command::SelectAll => {
                let shown = &self.shown;
                let cards = shown
                    .cards
                    .keys()
                    .filter(|key| shown.base(**key) == **key)
                    .map(|key| Lies::Card(*key));
                let chips = shown
                    .chips
                    .keys()
                    .cloned()
                    .map(Lies::Chip);
                self.selected = cards
                    .chain(chips)
                    .collect();
            }
            Command::Keep => {
                if let Some((frames, is_kept)) = self.shows() {
                    self.keep(frames, !is_kept);
                }
            }
            Command::Leave => {
                self.chosen.canvas = self
                    .chosen
                    .canvas
                    .out()
            }
            command => {
                if let Some(edit) = self.of_selected(command) {
                    self.bring(&edit);
                }
            }
        }
        Vec::new()
    }

    /// Returns what stands: the file, and where a person is in it.
    pub(super) fn stands(&self) -> Step {
        Step {
            document: Arc::clone(&self.document),
            keys: self.keys.clone(),
            revision: self.revision,
            canvas: self
                .chosen
                .canvas
                .clone(),
            selected: self
                .selected
                .clone(),
            file: Some(self.file.clone()),
        }
    }

    /// Goes a step back, or forward again, to the canvas that was shown there with what was selected.
    fn go(
        &mut self,
        is_back: bool,
    ) -> Vec<Deed> {
        let step = self
            .undo
            .go(is_back, self.stands());
        step.map_or_else(Vec::new, |step| self.stand(step))
    }

    /// Forgets what the runner told and held, goes to Manual, and returns the end of its process.
    pub(super) fn end(&mut self) -> Deed {
        // so that nothing that was let go starts again by itself
        self.mode = Mode::Manual;
        self.is_collecting = false;
        self.told.forget();
        Deed::End
    }
}
