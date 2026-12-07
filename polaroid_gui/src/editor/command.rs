//! The commands as the editor does them, and when it does them.

use polaroid_iced::Help;
use polaroid_iced::theme::{DARK, LIGHT};
use polaroid_work::Ask;

use super::message::STOPPED;
use super::{Editor, Message, Mode};
use crate::toolbar::Stage;
use crate::{Command, File};

impl Editor {
    /// Checks whether `command` can be done now; one that cannot takes no press and no key.
    pub fn takes(
        &self,
        command: Command,
    ) -> bool {
        match command {
            Command::Save => self.is_unsaved(),
            Command::Run => !self.is_collecting,
            Command::Stop => self.is_collecting,
            // Stop comes first, so that neither ends a Run in the middle of writing
            Command::Clear => !self.is_collecting && self.told.held() > 0,
            Command::Reload => self.stage() == Stage::Run,
            _ => true,
        }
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

    /// Checks whether `message` ends the runner's process, which the program does as it comes.
    pub fn ends(
        &self,
        message: &Message,
    ) -> bool {
        match message {
            Message::Command(command @ (Command::Stop | Command::Clear | Command::Reload)) => {
                self.takes(*command)
            }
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
            // the program asks the system for the file, and has the board show every card
            Command::Load | Command::Fit => {}
            // a file with no place is named first, which the program asks for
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
            Command::Reload => {
                self.end();
                return Vec::from_iter(self.run());
            }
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
        }
        Vec::new()
    }

    /// Goes a step back in the edits, or forward again, and the file it brings is checked anew.
    fn go(
        &mut self,
        is_back: bool,
    ) {
        let is_gone = self
            .undo
            .go(is_back, &mut self.document, &mut self.keys);
        self.revision += u64::from(is_gone);
    }

    /// Forgets what the runner told and held, as its process is ended.
    pub(super) fn end(&mut self) {
        self.is_collecting = false;
        self.told.forget();
    }
}
