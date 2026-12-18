//! One of two drawings of the same thing: the first where there is room for it across, and
//! else the other.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Tree, tree};
use iced::advanced::{Shell, Widget, mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Renderer, Shrink, Size, Theme, Vector};

use crate::leave::is_focused;

/// Returns `first` where the width it is given holds all of it, and `other` where it does
/// not. The first is as wide as what it holds. What holds the focus stays as it is drawn.
pub fn either<'a, Message>(
    first: impl Widget<Message, Theme, Renderer> + 'a,
    other: impl Widget<Message, Theme, Renderer> + 'a,
) -> Either<'a, Message> {
    Either {
        parts: [first._boxed(), other._boxed()],
        is_other: false,
    }
}

/// Two drawings, of which the one its room allows is laid out, drawn and told of events.
pub struct Either<'a, Message> {
    parts: [Element<'a, Message>; 2],
    is_other: bool,
}

impl<Message> Either<'_, Message> {
    /// Shows the other whatever the room where `is_other`: a choice that is made while the
    /// room chose keeps the tree, and with it the focus of what it was made in.
    pub fn other(
        self,
        is_other: bool,
    ) -> Self {
        Self { is_other, ..self }
    }
}

/// Which of the two is shown, as it was last laid out, and whether that holds the focus.
#[derive(Clone, Copy, Default)]
struct State {
    shown: usize,
    is_held: bool,
}

/// Returns which part `tree` shows.
fn shown(tree: &Tree) -> usize {
    tree.state
        .downcast_ref::<State>()
        .shown
}

impl<Message> widget::Meta for Either<'_, Message> {}

impl<Message> Widget<Message, Theme, Renderer> for Either<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Shrink, Shrink)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn diff(
        &mut self,
        tree: &mut Tree,
    ) {
        tree.diff_children(&mut self.parts);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) {
        // the first says how wide it is where nothing holds it in
        let free = layout::Limits {
            infinite: Size::new(
                true,
                limits
                    .infinite
                    .height,
            ),
            ..*limits
        };
        self.parts[0].layout(&mut tree.children[0], renderer, &free);
        let fits = tree.children[0]
            .size
            .width
            <= limits
                .bounds()
                .width;
        let state = tree
            .state
            .downcast_mut::<State>();
        // what is typed into does not move under the caret for what is typed
        if self.is_other || !state.is_held {
            state.shown = usize::from(self.is_other || !fits);
        }
        let shown = state.shown;
        if shown == 1 {
            self.parts[1].layout(&mut tree.children[1], renderer, limits);
        }
        tree.children[shown].translation = Vector::ZERO;
        tree.size = tree.children[shown].size;
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        let shown = shown(tree);
        self.parts[shown].operate(
            &mut tree.children[shown],
            layout,
            viewport,
            renderer,
            operation,
        );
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
        let shown = shown(tree);
        let (part, within) = (&mut self.parts[shown], &mut tree.children[shown]);
        part.update(within, event, layout, cursor, renderer, shell, viewport);
        let is_held = is_focused(part, within, layout, viewport, renderer);
        let state = tree
            .state
            .downcast_mut::<State>();
        // once it is left, it is laid out for the room it has
        if state.is_held && !is_held {
            shell.invalidate_layout();
        }
        state.is_held = is_held;
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let shown = shown(tree);
        self.parts[shown].mouse_interaction(
            &tree.children[shown],
            layout,
            cursor,
            viewport,
            renderer,
        )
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
        let shown = shown(tree);
        self.parts[shown].draw(
            &tree.children[shown],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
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
        let shown = shown(tree);
        self.parts[shown].overlay(
            &mut tree.children[shown],
            layout,
            renderer,
            viewport,
            translation,
            window,
        )
    }
}
