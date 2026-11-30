//! [`Fault`]: a panic the widget caught while it refreshed a figure, and
//! the message it shows in the plot's place.
//!
//! A figure can hold its author's code, such as a tick format, which runs
//! whenever the widget resolves and draws it. A panic there is caught, the
//! widget's state starts afresh, and the widget calls nothing of that
//! figure again. A figure of another id ends the fault.

use std::any::Any;

use iced_core::text::{self, Text};
use iced_core::{Color, Rectangle, Vector, alignment};
use zink_figure::Id;

/// What a panic's payload says when it is not text.
const UNSAID: &str = "The figure's code panicked.";

/// Logical px between the widget's edge and the message.
const PADDING: f32 = 8.0;

/// A panic of figure `figure`'s code, and what it said.
#[derive(Debug, Clone)]
pub(crate) struct Fault {
    figure: Id,
    message: String,
}

impl Fault {
    /// The fault of figure `figure` whose panic carried `payload`.
    pub(crate) fn new(
        figure: Id,
        payload: &(dyn Any + Send),
    ) -> Self {
        let message = match payload.downcast_ref::<&str>() {
            Some(text) => (*text).to_owned(),
            None => payload
                .downcast_ref::<String>()
                .cloned()
                .unwrap_or_else(|| UNSAID.to_owned()),
        };
        Fault { figure, message }
    }

    /// Whether the fault is figure `figure`'s.
    pub(crate) fn is_of(
        &self,
        figure: Id,
    ) -> bool {
        self.figure == figure
    }

    /// The panic's text, or a fixed sentence when it had none.
    pub(crate) fn get_message(&self) -> &str {
        &self.message
    }

    /// Writes the message in `color` at the top left of `bounds`, wrapped
    /// to their width.
    pub(crate) fn draw<Renderer>(
        &self,
        renderer: &mut Renderer,
        bounds: Rectangle,
        color: Color,
    ) where
        Renderer: text::Renderer,
    {
        let inner = bounds.shrink(PADDING);
        renderer.fill_text(
            Text {
                content: self.message.clone(),
                bounds: inner.size(),
                size: renderer.text_size(),
                line_height: renderer.line_height(),
                font: renderer.font(),
                align_x: text::Alignment::Default,
                align_y: alignment::Vertical::Top,
                shaping: text::Shaping::Advanced,
                wrapping: text::Wrapping::WordOrGlyph,
                ellipsis: text::Ellipsis::None,
                hint_factor: renderer.hint_factor(),
            },
            bounds.position() + Vector::new(PADDING, PADDING),
            color,
            bounds,
        );
    }
}

#[cfg(test)]
mod tests {
    use std::any::Any;

    use zink_figure::Figure;

    use super::{Fault, UNSAID};

    #[test]
    fn the_message_is_the_panics_text_or_a_fixed_sentence() {
        let id = Figure::new().get_id();
        let said: Box<dyn Any + Send> = Box::new("no tick");
        assert_eq!(Fault::new(id, said.as_ref()).get_message(), "no tick");
        let formatted: Box<dyn Any + Send> = Box::new(format!("tick {}", 3));
        assert_eq!(Fault::new(id, formatted.as_ref()).get_message(), "tick 3");
        let unsaid: Box<dyn Any + Send> = Box::new(7_u8);
        assert_eq!(Fault::new(id, unsaid.as_ref()).get_message(), UNSAID);
    }
}
