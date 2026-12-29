//! What a menu makes of the cursor, a press and the keys.

use iced::advanced::{Shell, mouse};
use iced::keyboard::key::Named;
use iced::keyboard::{self, Key};
use iced::{Event, Rectangle};

use super::lists::Hit;
use super::{Menu, State};

impl<Message: Clone> Menu<Message> {
    /// Takes in `event`: the cursor opens the group it is on, a press tells the item under it
    /// or closes the menu beside the lists, and the arrow keys, Enter and Escape do the same. Any
    /// other key is taken and does nothing.
    pub(super) fn handle(
        &self,
        state: &mut State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event {
            if let Key::Named(key) = key {
                self.key(state, *key, shell);
            }
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        let (Event::Mouse(event), Some(point)) = (event, cursor.position_over(bounds)) else {
            return;
        };
        let hit = self.hit(state.open, point, bounds);
        match (event, hit) {
            (mouse::Event::CursorMoved { .. }, _) => {
                // on its way to the items of the open group, the cursor may cross other groups
                let is_on_its_way = state
                    .open
                    .zip(state.last)
                    .is_some_and(|(open, last)| self.heads_for(open, last, point, bounds));
                match hit {
                    Hit::Group(group) if state.open != Some(group) && !is_on_its_way => {
                        (state.open, state.item) = (Some(group), None);
                    }
                    Hit::Group(group) if state.open != Some(group) => {}
                    Hit::Item(item) => state.item = Some(item),
                    Hit::Group(_) | Hit::Edge | Hit::Beside => state.item = None,
                }
                state.last = Some(point);
                shell.request_redraw();
                return;
            }
            (mouse::Event::ButtonPressed(mouse::Button::Left), Hit::Item(item)) => {
                self.tell(state.open, item, shell);
            }
            (mouse::Event::ButtonPressed(mouse::Button::Left), Hit::Group(group)) => {
                (state.open, state.item) = (Some(group), None);
            }
            // a right press beside the lists is left to what lies there, as to open another
            (mouse::Event::ButtonPressed(mouse::Button::Right), Hit::Beside) => {
                self.close(shell);
                return;
            }
            (mouse::Event::ButtonPressed(_), Hit::Beside) => self.close(shell),
            (mouse::Event::ButtonPressed(_) | mouse::Event::WheelScrolled { .. }, _)
                if hit != Hit::Beside => {}
            _ => return,
        }
        shell.capture_event();
        shell.request_redraw();
    }

    /// Takes in a key: the arrows up and down move along the list the lit line is in, the
    /// arrows right and left go to the items and back, Enter tells, and Escape closes.
    fn key(
        &self,
        state: &mut State,
        key: Named,
        shell: &mut Shell<'_, Message>,
    ) {
        // `by` lines on, around the ends; from none, the first going down and the last going up
        let moved = |at: Option<usize>, by: isize, lines: usize| {
            let to = at.map_or(by.min(0), |at| at as isize + by);
            (lines > 0).then(|| to.rem_euclid(lines as isize) as usize)
        };
        let items = state
            .open
            .map_or(0, |group| {
                self.items_of(group)
                    .len()
            });
        let by = match key {
            Named::ArrowDown => 1,
            Named::ArrowUp => -1,
            _ => 0,
        };
        match (key, state.item) {
            (Named::Escape, _) => self.close(shell),
            (Named::ArrowDown | Named::ArrowUp, Some(item)) => {
                state.item = moved(Some(item), by, items);
            }
            (Named::ArrowDown | Named::ArrowUp, None) => {
                state.open = moved(state.open, by, self.groups.len());
            }
            (Named::ArrowRight | Named::Enter, None) => state.item = moved(None, 0, items),
            (Named::ArrowLeft, Some(_)) => state.item = None,
            (Named::Enter, Some(item)) => self.tell(state.open, item, shell),
            _ => {}
        }
    }

    /// Tells what the item at `item` of the group at `group` tells, if there is one.
    fn tell(
        &self,
        group: Option<usize>,
        item: usize,
        shell: &mut Shell<'_, Message>,
    ) {
        let item = group.and_then(|group| {
            self.items_of(group)
                .get(item)
        });
        if let Some(item) = item {
            shell.publish(item.message.clone());
        }
    }

    /// Tells that the menu is closed, if it was asked to.
    fn close(
        &self,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Some(on_close) = &self.on_close {
            shell.publish(on_close.clone());
        }
    }
}
