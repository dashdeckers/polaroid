//! A board to pan and zoom: keyed cards at their places, built only while they are in view.

mod arrange;
mod draw;
mod state;
mod update;
mod view;

use std::hash::Hash;

use iced::advanced::layout::{Layout, Limits};
use iced::advanced::widget::{Meta, Operation, Tree, tree};
use iced::advanced::{Shell, Widget, mouse, renderer};
use iced::{Element, Event, Fill, Length, Rectangle, Renderer, Size, Theme, Vector};
use state::State;
pub use view::View;

/// A card of a board: its key, which no other card of the board has, and where it lies.
pub struct Card<Key> {
    key: Key,
    bounds: Rectangle,
}

/// Returns a card of `key` that lies at `bounds` among the cards.
pub fn card<Key>(
    key: Key,
    bounds: Rectangle,
) -> Card<Key> {
    Card { key, bounds }
}

/// Returns a board of `cards`, later ones over earlier, each filled by what `content` builds.
pub fn board<'a, Key, Message>(
    cards: impl IntoIterator<Item = Card<Key>>,
    content: impl Fn(&Key) -> Element<'a, Message> + 'a,
) -> Board<'a, Key, Message> {
    Board {
        cards: cards
            .into_iter()
            .collect(),
        content: Box::new(content),
        built: Vec::new(),
        on_move: None,
        on_view: None,
    }
}

/// Cards to pan and zoom, of which the ones in view are built; it keeps its view and a drag.
pub struct Board<'a, Key, Message> {
    cards: Vec<Card<Key>>,
    content: Content<'a, Key, Message>,
    /// The cards in view, from the lowest to the one on top.
    built: Vec<Built<'a, Key, Message>>,
    on_move: Option<Box<dyn Fn(Key, Vector) -> Message + 'a>>,
    on_view: Option<Box<dyn Fn(View) -> Message + 'a>>,
}

/// What builds the content of the card of a key.
type Content<'a, Key, Message> = Box<dyn Fn(&Key) -> Element<'a, Message> + 'a>;

/// A card in view: where it was given, its place in the order, and what it holds.
struct Built<'a, Key, Message> {
    key: Key,
    bounds: Rectangle,
    z: u64,
    content: Element<'a, Message>,
}

impl<'a, Key, Message> Board<'a, Key, Message> {
    /// Tells at its release which card was dragged and how far, among the cards.
    pub fn on_move(
        mut self,
        on_move: impl Fn(Key, Vector) -> Message + 'a,
    ) -> Self {
        self.on_move = Some(Box::new(on_move));
        self
    }

    /// Tells the view once a pan or a zoom has settled.
    pub fn on_view(
        mut self,
        on_view: impl Fn(View) -> Message + 'a,
    ) -> Self {
        self.on_view = Some(Box::new(on_view));
        self
    }
}

impl<Key, Message> Meta for Board<'_, Key, Message> {}

impl<Key, Message> Widget<Message, Theme, Renderer> for Board<'_, Key, Message>
where
    Key: Clone + Eq + Hash + 'static,
{
    fn size(&self) -> Size<Length> {
        Size::new(Fill, Fill)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<Key>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<Key>::default())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &Limits,
    ) {
        self.arrange(tree, renderer, limits);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree
            .state
            .downcast_mut::<State<Key>>();
        operation.container(None, layout.bounds(), viewport);
        operation.traverse(&mut |operation| {
            for built in &mut self.built {
                let place = state.place(&built.key, built.bounds);
                if let Some(tree) = state.tree_mut(&built.key) {
                    let layout = Layout::new(tree.size).move_to(place.position());
                    built
                        .content
                        .operate(tree, layout, viewport, renderer, operation);
                }
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.handle(tree, event, layout, cursor, renderer, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.interaction(tree, layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.paint(tree, renderer, theme, style, layout, cursor, viewport);
    }
}
