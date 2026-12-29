//! A board to pan and zoom: keyed cards at their places, built only while they are in view.

mod adorn;
mod arrange;
mod card;
mod draw;
mod ends;
mod gesture;
mod operate;
mod placed;
mod rest;
mod scaled;
mod state;
mod tell;
mod update;
mod view;
mod wire;

use std::hash::Hash;

pub use card::{Card, card};
use iced::advanced::layout::{Layout, Limits};
use iced::advanced::widget::{Id, Meta, Operation, Tree, tree};
use iced::advanced::{Shell, Widget, mouse, overlay, renderer};
use iced::{Element, Event, Fill, Length, Point, Rectangle, Renderer, Size, Theme, Vector};
pub use operate::fit;
use state::State;
pub use view::View;
pub use wire::Wire;

/// Returns a board of `cards`, later ones over earlier, each filled by what `content` builds.
pub fn board<'a, Key, Message>(
    cards: impl IntoIterator<Item = Card<Key>>,
    content: impl Fn(&Key) -> Element<'a, Message> + 'a,
) -> Board<'a, Key, Message> {
    Board {
        id: None,
        view: View::default(),
        cards: cards
            .into_iter()
            .collect(),
        content: Box::new(content),
        wires: Vec::new(),
        built: Vec::new(),
        on_move: None,
        on_double_press: None,
        on_hover: None,
        on_view: None,
        on_resize: None,
        on_select: None,
        on_stack: None,
        on_wire: None,
        on_unwire: None,
        on_menu: None,
    }
}

/// Cards to pan and zoom, of which the ones in view are built; it keeps a drag, and no view.
pub struct Board<'a, Key, Message> {
    id: Option<Id>,
    view: View,
    cards: Vec<Card<Key>>,
    content: Content<'a, Key, Message>,
    wires: Vec<Wire<Key>>,
    /// The cards in view, from the lowest to the one on top, as the widget tree has their states.
    built: Vec<Built<'a, Key, Message>>,
    on_move: Option<Box<dyn Fn(Key, Vector) -> Message + 'a>>,
    on_double_press: Option<Box<dyn Fn(Key) -> Message + 'a>>,
    on_hover: Option<Hovers<'a, Key, Message>>,
    on_view: Option<Box<dyn Fn(View) -> Message + 'a>>,
    on_resize: Option<Box<dyn Fn(Key, Size) -> Message + 'a>>,
    on_select: Option<Box<dyn Fn(Vec<Key>) -> Message + 'a>>,
    on_stack: Option<Stacks<'a, Key, Message>>,
    on_wire: Option<Box<dyn Fn(Wire<Key>) -> Message + 'a>>,
    on_unwire: Option<Box<dyn Fn(Key, usize) -> Message + 'a>>,
    on_menu: Option<Box<dyn Fn(Point, Point) -> Message + 'a>>,
}

/// What gives the message for where in the board the cursor is and the card under it, or for
/// the cursor off the board.
type Hovers<'a, Key, Message> = Box<dyn Fn(Option<(Point, Option<Key>)>) -> Message + 'a>;

/// What gives the message for a card stacked on another, if the two stack.
type Stacks<'a, Key, Message> = Box<dyn Fn(Key, Key) -> Option<Message> + 'a>;

/// What builds the content of the card of a key.
type Content<'a, Key, Message> = Box<dyn Fn(&Key) -> Element<'a, Message> + 'a>;

/// A card in view, and what it holds.
struct Built<'a, Key, Message> {
    card: Card<Key>,
    content: Element<'a, Message>,
}

impl<'a, Key, Message> Board<'a, Key, Message> {
    /// Names it, for an operation such as [`fit`] to find it by.
    pub fn id(
        mut self,
        id: impl Into<Id>,
    ) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Shows the cards from `view`; a board that is given none shows them from its corner.
    pub fn view(
        mut self,
        view: View,
    ) -> Self {
        self.view = view;
        self
    }

    /// Draws each of `wires` under the cards, between the ports that its cards were given.
    pub fn wires(
        mut self,
        wires: impl IntoIterator<Item = Wire<Key>>,
    ) -> Self {
        self.wires = Vec::from_iter(wires);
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

    fn diff(
        &mut self,
        _tree: &mut Tree,
    ) {
        // the states of the cards are matched to their keys when they are laid out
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
        self.pass(tree, layout, viewport, renderer, operation);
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

    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut Tree,
        layout: Layout,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'a, Message, Theme, Renderer>> {
        self.opened(tree, layout, renderer, viewport, translation, window)
    }
}
