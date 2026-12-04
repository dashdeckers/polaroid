//! What a board makes of time passing: a view that has settled, a drag that has rested on a card.

use std::hash::Hash;

use iced::Size;
use iced::advanced::Shell;
use iced::time::Instant;

use super::Board;
use super::state::State;
use crate::theme::board::OVERLAP;
use crate::theme::motion;

impl<Key, Message> Board<'_, Key, Message>
where
    Key: Clone + Eq + Hash + 'static,
{
    /// Tells the view once it has lain still with no hand on it, and arms the stack of a drag
    /// that has lain on its card a while: the time is that of the frame drawn at `now`.
    pub(super) fn frame(
        &self,
        state: &mut State<Key>,
        now: Instant,
        shell: &mut Shell<'_, Message>,
    ) {
        match (&state.gesture, state.unsettled) {
            (None, Some(Some(until))) if now >= until => {
                state.unsettled = None;
                if let Some(on_view) = &self.on_view {
                    shell.publish(on_view(state.view));
                }
            }
            (None, Some(Some(until))) => shell.request_redraw_at(until),
            (None, Some(None)) => {
                let until = now + motion::SHORT;
                state.unsettled = Some(Some(until));
                shell.request_redraw_at(until);
            }
            _ => {}
        }
        let waiting = state
            .stack
            .as_mut()
            .filter(|stack| !stack.is_armed);
        if let Some(stack) = waiting {
            let until = *stack
                .until
                .get_or_insert(now + motion::MEDIUM);
            stack.is_armed = now >= until;
            shell.request_redraw_at(until);
        }
    }

    /// Returns the card in view that the dragged card of `key` lies on most, of those that at
    /// least half the smaller of the two lies on and that the window stacks it with.
    pub(super) fn under(
        &self,
        state: &State<Key>,
        key: &Key,
    ) -> Option<Key> {
        let on_stack = self
            .on_stack
            .as_ref()?;
        let dragged = state.place(state.find(&self.cards, key)?);
        let area = |size: Size| size.width * size.height;
        self.built
            .iter()
            .map(|built| &built.card)
            // not the dragged card, nor one that goes along with it
            .filter(|card| card.key != *key && state.place(card) == card.bounds)
            .filter_map(|card| {
                let shared = dragged
                    .intersection(&card.bounds)?
                    .size();
                let smaller = area(dragged.size()).min(area(card.bounds.size()));
                let share = area(shared) / smaller;
                let stacks = || on_stack(key.clone(), card.key.clone()).is_some();
                (share >= OVERLAP && stacks()).then_some((share, &card.key))
            })
            .max_by(|(one, _), (other, _)| one.total_cmp(other))
            .map(|(_, key)| key.clone())
    }
}
