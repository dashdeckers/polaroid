//! What the reserved keys are never pressed for: a press of one is left to the window.

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, Widget, mouse};
use iced::keyboard::{self, Key, Modifiers};
use iced::{Element, Event, Rectangle, Renderer, Theme};

use crate::wrap::{Behaviour, wrap};

/// Returns `content`, which is never handed the press of a key that `is_reserved`: no widget
/// of it takes that key for itself.
/// To all else it is `content`, tree and all.
pub fn reserve<'a, Message: 'a>(
    content: impl Widget<Message, Theme, Renderer> + 'a,
    is_reserved: fn(&Key, Modifiers) -> bool,
) -> impl Widget<Message, Theme, Renderer> + 'a {
    wrap(content, Reserve { is_reserved })
}

/// The keys that are never pressed for what a window shows.
struct Reserve {
    is_reserved: fn(&Key, Modifiers) -> bool,
}

impl<Message> Behaviour<Message> for Reserve {
    fn update(
        &mut self,
        content: &mut Element<'_, Message>,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        // a key that is reserved is pressed for whoever listens around the widgets
        if let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event
            && (self.is_reserved)(key, *modifiers)
        {
            return;
        }
        content.update(tree, event, layout, cursor, renderer, shell, viewport);
    }
}
