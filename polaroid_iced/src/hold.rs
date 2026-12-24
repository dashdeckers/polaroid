//! What scrolls and holds the wheel: turned over it, the wheel is never what it lies on.

use iced::advanced::layout::Layout;
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, Widget, mouse};
use iced::{Element, Event, Rectangle, Renderer, Theme};

use crate::wrap::{Behaviour, wrap};

/// Returns `scrolled`, which takes the wheel turned over it while it has more than is in view.
/// To all else it is `scrolled`, tree and all.
pub fn hold<'a, Message: 'a>(
    scrolled: impl Widget<Message, Theme, Renderer> + 'a
) -> impl Widget<Message, Theme, Renderer> + 'a {
    wrap(scrolled, Hold)
}

/// What takes the wheel turned over what scrolls.
struct Hold;

impl<Message> Behaviour<Message> for Hold {
    fn update(
        &mut self,
        scrolled: &mut Element<'_, Message>,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        scrolled.update(tree, event, layout, cursor, renderer, shell, viewport);
        let seen = layout.size();
        let is_more =
            |inner: &Tree| inner.size.width > seen.width || inner.size.height > seen.height;
        // iced's scrollable leaves the wheel at its end once it has lain still
        if matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. }))
            && cursor.is_over(layout.bounds())
            && tree
                .children
                .iter()
                .any(is_more)
        {
            shell.capture_event();
        }
    }
}
