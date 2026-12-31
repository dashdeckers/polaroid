//! What a card opens over the window, as a list to pick from: drawn zoomed as its card is.

use std::hash::Hash;

use iced::advanced::layout::Layout;
use iced::advanced::overlay::{self, Overlay};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Renderer as _, Shell, Widget, mouse, renderer};
use iced::{Event, Point, Rectangle, Renderer, Size, Theme, Transformation, Vector};

use super::Board;
use super::placed::Placed;
use super::state::State;

impl<Key, Message> Board<'_, Key, Message>
where
    Key: Clone + Eq + Hash + 'static,
{
    /// Returns what the cards in view open over the window, each zoomed as its card is.
    pub(super) fn opened<'a>(
        &'a mut self,
        tree: &'a mut Tree,
        layout: Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'a, Message, Theme, Renderer>> {
        let state = tree
            .state
            .downcast_ref::<State<Key>>();
        let bounds = layout.bounds();
        let view = state.view(self.given(bounds.size()));
        let scale = Transformation::scale(view.zoom);
        // what opens lays itself out from the window's corner, as far from it as its card is drawn
        let corner = bounds.position() + translation + view.pan;
        let moved = (corner - Point::ORIGIN) * scale.inverse();
        let seen = *viewport * scale.inverse() - moved;
        self.built
            .iter_mut()
            .zip(&mut tree.children)
            .flat_map(|(built, tree)| {
                let place = state
                    .place(&built.card)
                    .position()
                    - Point::ORIGIN;
                let layout = Layout::new(tree.size);
                built
                    .content
                    .overlay(
                        tree,
                        layout,
                        renderer,
                        &(seen - place),
                        moved + place,
                        window * scale.inverse(),
                    )
            })
            .map(|opened| overlay::Element::new(Box::new(Scaled { opened, scale })))
            .collect()
    }
}

/// What a card opens over the window, drawn and pressed as large as its card is zoomed.
struct Scaled<'a, Message> {
    opened: overlay::Element<'a, Message, Theme, Renderer>,
    scale: Transformation,
}

impl<Message> Overlay<Message, Theme, Renderer> for Scaled<'_, Message> {
    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        cursor: mouse::Cursor,
    ) {
        let cursor = cursor * self.scale.inverse();
        renderer.with_transformation(self.scale, |renderer| {
            self.opened
                .as_overlay()
                .draw(renderer, theme, style, cursor);
        });
    }

    fn operate(
        &mut self,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let onto = self.scale;
        self.opened
            .as_overlay_mut()
            .operate(renderer, &mut Placed { operation, onto });
    }

    fn update(
        &mut self,
        event: &Event,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        let event = seen(event, self.scale.inverse());
        self.opened
            .as_overlay_mut()
            .update(&event, cursor * self.scale.inverse(), renderer, shell);
    }

    fn mouse_interaction(
        &self,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.opened
            .as_overlay()
            .mouse_interaction(cursor * self.scale.inverse(), renderer)
    }

    fn overlay<'a>(
        &'a mut self,
        renderer: &Renderer,
    ) -> Vec<overlay::Element<'a, Message, Theme, Renderer>> {
        let scale = self.scale;
        self.opened
            .as_overlay_mut()
            .overlay(renderer)
            .into_iter()
            .map(|opened| overlay::Element::new(Box::new(Scaled { opened, scale })))
            .collect()
    }

    fn index(&self) -> f32 {
        self.opened
            .as_overlay()
            .index()
    }
}

/// Returns `event` as what lies under `inverse` sees it: a move of the cursor is to where it is.
pub(super) fn seen(
    event: &Event,
    inverse: Transformation,
) -> Event {
    match event {
        Event::Mouse(mouse::Event::CursorMoved { position }) => {
            Event::Mouse(mouse::Event::CursorMoved {
                position: *position * inverse,
            })
        }
        _ => event.clone(),
    }
}
