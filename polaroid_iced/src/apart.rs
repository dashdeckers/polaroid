//! Layers that hear every event: one that something else took is still handed down them.

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, Widget, mouse, shell};
use iced::{Element, Event, Rectangle, Renderer, Theme};

use crate::wrap::{Behaviour, wrap};

/// Returns `layered`, which is handed every event as one that nothing has taken yet.
/// To all else it is `layered`, tree and all.
pub fn apart<'a, Message: 'a>(
    layered: impl Widget<Message, Theme, Renderer> + 'a
) -> impl Widget<Message, Theme, Renderer> + 'a {
    wrap(layered, Apart)
}

/// What hands layers every event, also one taken before it comes to them.
struct Apart;

impl<Message> Behaviour<Message> for Apart {
    fn update(
        &mut self,
        layered: &mut Element<'_, Message>,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        // iced's stack hands an event no further down once it is taken, by whatever took it
        let mut told = shell::Bus::new();
        let mut within = shell.local(&mut told);
        layered.update(tree, event, layout, cursor, renderer, &mut within, viewport);
        shell.merge(within, |message| message);
    }
}
