//! What a window shows, as an operation finds it: every text and every field, each where it is.

use iced::advanced::widget::Id;
use iced::advanced::widget::operation::{Focusable, Operation, Scrollable, Text, TextInput};
use iced::{Rectangle, Size, Vector};

use super::Window;

/// What a widget shows, as an operation finds it: a text, or a field with what it holds.
#[derive(Clone, Debug)]
pub struct Seen {
    pub text: String,
    pub bounds: Rectangle,
    pub is_field: bool,
    pub is_focused: bool,
    /// Whether any of it is drawn, which a scrolled list may keep from it.
    pub is_shown: bool,
}

/// The operation that lists every text and every field of a window, each where it is drawn:
/// `moved` is how far the scrolled lists around a widget have moved it, `clip` the part of the
/// window they leave to it, and `scrolled` the two a scrolled list gives its content only.
struct Look {
    seen: Vec<Seen>,
    moved: Vector,
    clip: Rectangle,
    scrolled: Option<(Vector, Rectangle)>,
    /// Where the focus is that a field told before what it holds, as a pick that is typed in.
    focused: Option<Rectangle>,
}

impl Look {
    /// Notes a widget laid out at `bounds` that shows `text`.
    fn note(
        &mut self,
        text: &str,
        bounds: Rectangle,
        is_field: bool,
    ) {
        let bounds = bounds + self.moved;
        self.seen
            .push(Seen {
                text: text.to_string(),
                bounds,
                is_field,
                is_focused: false,
                is_shown: bounds.intersects(&self.clip),
            });
    }
}

impl Operation for Look {
    fn traverse(
        &mut self,
        operate: &mut dyn FnMut(&mut dyn Operation),
    ) {
        let (moved, clip) = (self.moved, self.clip);
        // a scrolled list tells of itself before it goes through its content, not its siblings
        if let Some(scrolled) = self.scrolled.take() {
            (self.moved, self.clip) = scrolled;
        }
        operate(self);
        (self.moved, self.clip) = (moved, clip);
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        _content: Size,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        self.scrolled = Some((
            self.moved - translation,
            self.clip
                .intersection(&(bounds + self.moved))
                .unwrap_or_default(),
        ));
    }

    fn text(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        state: &mut dyn Text,
    ) {
        self.note(&state.text(), bounds, false);
    }

    fn text_input(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        state: &mut dyn TextInput,
    ) {
        self.note(&state.text(), bounds, true);
        let field = self
            .seen
            .last_mut()
            .expect("the field was noted");
        field.is_focused = self.focused.take() == Some(field.bounds);
    }

    // a field tells what it holds and then whether it has the focus, or the other way round
    fn focusable(
        &mut self,
        _id: Option<&Id>,
        bounds: Rectangle,
        state: &mut dyn Focusable,
    ) {
        let drawn = bounds + self.moved;
        let field = self
            .seen
            .last_mut()
            .filter(|seen| seen.is_field && seen.bounds == drawn);
        match field {
            Some(field) => field.is_focused = state.is_focused(),
            None => {
                self.focused = state
                    .is_focused()
                    .then_some(drawn)
            }
        }
    }
}

impl Window {
    /// Returns every text and field the window shows.
    pub fn look(&mut self) -> Vec<Seen> {
        let window = self.size;
        self.with(|ui, renderer, _| {
            let mut look = Look {
                seen: Vec::new(),
                moved: Vector::ZERO,
                clip: Rectangle::with_size(window),
                scrolled: None,
                focused: None,
            };
            ui.operate(renderer, &mut look);
            look.seen
        })
    }
}
