//! What the editor makes of what the cursor carries: the edit of a drop.

use iced::Point;
use polaroid_edit::{Carried, Edit, Onto, dropped};

use super::Editor;
use crate::Lies;
use crate::canvas::put::moved;
use crate::carry::{Lifted, Message};

impl Editor {
    /// Takes in what happened to what the cursor carries: returns the edit of a drop that is
    /// made.
    pub(super) fn carried(
        &mut self,
        message: Message,
    ) -> Option<Edit> {
        if matches!(message, Message::Pressed(_)) {
            self.carry.around = self.told.around();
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
}
