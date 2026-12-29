//! What a menu makes of the cursor, a press and the keys.

use std::ops::Range;

use iced::advanced::{Shell, mouse};
use iced::keyboard::key::Named;
use iced::keyboard::{self, Key};
use iced::{Event, Rectangle};

use super::lists::{Hit, turned};
use super::{Menu, State};
use crate::theme::menu::LINE;

impl<Message: Clone> Menu<Message> {
    /// Takes in `event`: the cursor opens the group it is on, a press tells the item under it
    /// or closes the menu beside the lists, the wheel moves the list it is over, and the arrow
    /// keys, Enter and Escape do the same. Any other key is taken and does nothing.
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
                self.key(state, *key, bounds, shell);
            }
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        let (Event::Mouse(event), Some(point)) = (event, cursor.position_over(bounds)) else {
            return;
        };
        let hit = self.hit(state, point, bounds);
        match (event, hit) {
            (mouse::Event::CursorMoved { .. }, _) => {
                // on its way to the items of the open group, the cursor may cross other groups
                let is_on_its_way = state
                    .last
                    .is_some_and(|last| self.heads_for(state, last, point, bounds));
                match hit {
                    Hit::Group(group) if state.open != Some(group) && !is_on_its_way => {
                        (state.open, state.item, state.first.1) = (Some(group), None, 0);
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
                (state.open, state.item, state.first.1) = (Some(group), None, 0);
            }
            // a right press beside the lists is left to what lies there, as to open another
            (mouse::Event::ButtonPressed(mouse::Button::Right), Hit::Beside) => {
                self.close(shell);
                return;
            }
            (mouse::Event::ButtonPressed(_), Hit::Beside) => self.close(shell),
            (mouse::Event::WheelScrolled { delta }, Hit::Group(_) | Hit::Item(_)) => {
                let (groups, items) = self.seen(state, bounds);
                let moved = |first: usize| (first as f32 - turned(*delta, LINE)) as usize;
                match hit {
                    Hit::Item(_) => state.first.1 = moved(items.start),
                    _ => state.first.0 = moved(groups.start),
                }
                // the item that comes under the cursor is lit
                if let Hit::Item(item) = self.hit(state, point, bounds) {
                    state.item = Some(item);
                }
            }
            (mouse::Event::ButtonPressed(_) | mouse::Event::WheelScrolled { .. }, _)
                if hit != Hit::Beside => {}
            _ => return,
        }
        shell.capture_event();
        shell.request_redraw();
    }

    /// Takes in a key: the arrows up and down move along the list the lit line is in, the
    /// arrows right and left go to the items and back, Enter tells, and Escape closes. The lit
    /// lines are in sight then.
    fn key(
        &self,
        state: &mut State,
        key: Named,
        bounds: Rectangle,
        shell: &mut Shell<'_, Message>,
    ) {
        // `by` lines on, around the ends; from none, the first going down and the last going up
        let moved = |at: Option<usize>, by: isize, lines: usize| {
            let to = at.map_or(by.min(0), |at| at as isize + by);
            (lines > 0).then(|| to.rem_euclid(lines as isize) as usize)
        };
        let items = self
            .items_of(state.open)
            .len();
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
                (state.open, state.first.1) = (moved(state.open, by, self.groups.len()), 0);
            }
            (Named::ArrowRight | Named::Enter, None) => state.item = moved(None, 0, items),
            (Named::ArrowLeft, Some(_)) => state.item = None,
            (Named::Enter, Some(item)) => self.tell(state.open, item, shell),
            _ => {}
        }
        let in_sight = |seen: Range<usize>, lit: Option<usize>| {
            let lit = lit.unwrap_or(seen.start);
            let least = (lit + 1).saturating_sub(seen.len());
            lit.min(least.max(seen.start))
        };
        let (groups, items) = self.seen(state, bounds);
        state.first = (in_sight(groups, state.open), in_sight(items, state.item));
    }

    /// Tells what the item at `item` of the group at `group` tells, if there is one.
    fn tell(
        &self,
        group: Option<usize>,
        item: usize,
        shell: &mut Shell<'_, Message>,
    ) {
        if let Some(item) = self
            .items_of(group)
            .get(item)
        {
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
