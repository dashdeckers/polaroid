//! What the editor makes of what the cursor carries: the edit of a drop.

use iced::Point;
use polaroid_edit::{Carried, Edit, Onto, dropped};

use super::Editor;
use crate::canvas::put::moved;
use crate::carry::{Lifted, Message};
use crate::{Lies, sidebar};

impl Editor {
    /// Takes in what happened to what the cursor carries: returns the edit of a drop that is
    /// made.
    pub(super) fn carried(
        &mut self,
        message: Message,
    ) -> Option<Edit> {
        match &message {
            Message::Pressed(_) => self.carry.around = self.told.around(),
            // an entry dragged by its grip is carried too, and keeps its line
            Message::Back => self.sidebar.drag = None,
            _ => {}
        }
        let view = self.board();
        let (Lifted { carried, lies, .. }, onto) = self
            .carry
            .update(message, view)?;
        let carry = &self.carry;
        // a chip dragged over the canvas takes the selected along, as a card does
        if let (Carried::Name(name), Some(lies), Onto::Canvas(_, (x, y)), false) =
            (&carried, lies, &onto, carry.is_copy)
        {
            let by = Point::new(*x as f32, *y as f32) - lies;
            let chip = Lies::Chip(name.clone());
            return Some(moved(&self.shown, &self.selected, &chip, by));
        }
        dropped(
            &self.document,
            &carry.around,
            &carried,
            &onto,
            carry.is_copy,
        )
    }

    /// Takes in what the sidebar tells that a carry begins or ends with: the grip of an entry
    /// pressed, and the button let go.
    pub(super) fn gripped(
        &mut self,
        message: &sidebar::Message,
    ) {
        match message {
            sidebar::Message::Grab(name) => {
                let lifted = Lifted {
                    carried: Carried::Name(name.clone()),
                    text: name
                        .as_str()
                        .to_owned(),
                    lies: None,
                };
                self.carried(Message::Pressed(lifted));
            }
            // let go on a slot, a name takes the place of no line of its list
            sidebar::Message::Drop => {
                let carry = &self.carry;
                if let (Some(_), Some(Carried::Name(name))) = (carry.target(), carry.carried()) {
                    let back = sidebar::Message::Over(name.clone());
                    self.sidebar
                        .update(back, &self.document, &carry.around, &self.clipboard);
                }
            }
            _ => {}
        }
    }
}
