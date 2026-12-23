//! The commands as the editor does them, and when it does them.

use polaroid_iced::Help;
use polaroid_iced::theme::{DARK, LIGHT};
use polaroid_work::Ask;

use super::message::STOPPED;
use super::{Editor, Message, Mode};
use crate::toolbar::Stage;
use crate::{Canvas, Command, File};

impl Editor {
    /// Checks whether `command` can be done now; one that cannot takes no press and no key.
    pub fn takes(
        &self,
        command: Command,
    ) -> bool {
        match command {
            Command::Save => self.is_unsaved(),
            Command::Reset => self.is_named() && self.is_unsaved(),
            Command::Run => !self.is_collecting,
            Command::Stop => self.is_collecting,
            // a Run under way is ended by Stop alone, so that Clear never ends one while it writes
            Command::Clear => !self.is_collecting && self.told.held() > 0,
            Command::SelectAll => !self
                .shown
                .cards
                .is_empty(),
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
            Command::Copy | Command::Cut => self
                .cards()
                .next()
                .is_some(),
            Command::Paste => self
                .clipboard
                .chosen()
                .is_some(),
            _ => true,
        }
    }

    /// Checks whether what `command` switches is on now, as the sidebar, Help or the history.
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
            Command::History => {
                self.history
                    .is_shown
            }
            _ => false,
        }
    }

    /// Checks whether `message` ends the runner's process, which the program does as it comes.
    pub fn ends(
        &self,
        message: &Message,
    ) -> bool {
        match message {
            Message::Command(command @ (Command::Stop | Command::Clear)) => self.takes(*command),
            _ => false,
        }
    }

    /// Does `command` if it can be done now, and returns what it asks.
    pub(super) fn command(
        &mut self,
        command: Command,
    ) -> Vec<Ask> {
        match command {
            _ if !self.takes(command) => {}
            Command::New => return self.replace(File::empty(), None),
            Command::Reset => return self.reset(),
            // the program does these, as each asks the system, the board or the clock
            Command::Load | Command::Fit | Command::Copy | Command::Cut => {}
            Command::Paste => self.paste(None),
            Command::Save => self.save(),
            Command::Undo => self.go(true),
            Command::Redo => self.go(false),
            // a check that is out and never answered is asked again, beside it
            Command::Run if self.stage() == Stage::Check => self.is_checking = false,
            Command::Run => return Vec::from_iter(self.run()),
            Command::Stop => {
                // so that the same collect does not start again by itself
                self.mode = Mode::Manual;
                self.said = Some(STOPPED.to_owned());
                self.end();
            }
            Command::Clear => self.end(),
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
            Command::History => {
                self.history
                    .is_shown ^= true;
                self.look();
            }
            Command::SelectAll => {
                let shown = &self.shown;
                let drawn = shown
                    .cards
                    .keys()
                    .filter(|key| shown.base(**key) == **key);
                self.selected = drawn
                    .copied()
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

    /// Goes a step back in the edits, or forward again: the file it brings is checked anew, and
    /// no field holds what was typed before.
    fn go(
        &mut self,
        is_back: bool,
    ) {
        let is_gone = self.undo.go(
            is_back,
            &mut self.document,
            &mut self.keys,
            &mut self.history.stand,
        );
        if is_gone {
            self.turned();
        }
        // the checkpoint where the window stood then may be deleted since
        if self
            .history
            .here()
            .is_none()
        {
            self.look();
        }
    }

    /// Has the file that stands now checked anew, and drops what was typed into the one before.
    pub(super) fn turned(&mut self) {
        self.revision += 1;
        self.typing = None;
        self.sidebar
            .forget();
    }

    /// Forgets what the runner told and held, as its process is ended.
    pub(super) fn end(&mut self) {
        self.is_collecting = false;
        self.told.forget();
    }
}
