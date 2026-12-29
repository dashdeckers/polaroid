//! What the editor makes of what the cursor carries: the edit of a drop.

use polaroid_edit::{Carried, Edit, dropped};

use super::Editor;
use crate::carry::{Lifted, Message};
use crate::sidebar;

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
        let (carried, onto) = self
            .carry
            .update(message, self.board)?;
        let carry = &self.carry;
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
                    is_chip: false,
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
