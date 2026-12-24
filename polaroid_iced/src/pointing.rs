//! A widget under another pointer than its own, where it shows one.
//!
//! WORKAROUND, to look at whenever iced is updated: at the pinned revision `98bd48f` a slider
//! shows the hand that grabs (`mouse_interaction` in `widget/src/slider.rs`) and cannot be told
//! another pointer, and on a board that hand is the pointer of a card that is dragged.
//! `pointing` is the widget to all else. Once iced takes a pointer for a slider, this file goes,
//! and with it `mouse_interaction` of `Behaviour` in `wrap.rs`.

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::advanced::{Widget, mouse};
use iced::{Element, Rectangle, Renderer, Theme};

use crate::wrap::{Behaviour, wrap};

/// Returns `content`, which shows the pointer `shown` wherever it would show one of its own.
/// To all else it is `content`, tree and all.
pub fn pointing<'a, Message: 'a>(
    content: impl Widget<Message, Theme, Renderer> + 'a,
    shown: mouse::Interaction,
) -> impl Widget<Message, Theme, Renderer> + 'a {
    wrap(content, Pointing { shown })
}

/// The pointer a widget shows in place of its own.
struct Pointing {
    shown: mouse::Interaction,
}

impl<Message> Behaviour<Message> for Pointing {
    fn mouse_interaction(
        &self,
        content: &Element<'_, Message>,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let own = content.mouse_interaction(tree, layout, cursor, viewport, renderer);
        match own {
            mouse::Interaction::None => own,
            _ => self.shown,
        }
    }
}
