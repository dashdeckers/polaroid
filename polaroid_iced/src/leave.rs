//! A field that tells when it is left, which is when it loses the focus that it had, and that is a
//! new one when its text is replaced.

use std::borrow::Cow;

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::operation::{self, Focusable, Operation, Outcome, focusable};
use iced::advanced::widget::{self, Id, Tree, tree};
use iced::advanced::{Shell, Widget, mouse, overlay, renderer};
use iced::keyboard::{self, Key};
use iced::widget::TextInput;
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

/// Returns `field`, which tells `on_leave` when it is left, and is a new one for a replaced text.
/// One that tells nothing has steps back of its own; any other leaves their keys to the window.
pub fn leave<'a, Message: Clone + 'a>(
    field: TextInput<'a, Message>,
    on_leave: impl Into<Option<Message>>,
) -> Leave<'a, Message> {
    Leave {
        field: field._boxed(),
        on_leave: on_leave.into(),
    }
}

/// A field, and what it tells when it is left; to all else it is the field, tree and all.
pub struct Leave<'a, Message> {
    field: Element<'a, Message>,
    on_leave: Option<Message>,
}

/// Checks whether `field` has the focus.
pub(crate) fn is_focused<Message>(
    field: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout,
    viewport: &Rectangle,
    renderer: &Renderer,
) -> bool {
    let mut count = focusable::count();
    field.operate(
        tree,
        layout,
        viewport,
        renderer,
        &mut operation::black_box(&mut count),
    );
    matches!(
        count.finish(),
        Outcome::Some(focusable::Count {
            focused: Some(_),
            ..
        })
    )
}

/// Checks whether `event` is a key that iced's field takes as a step back or forward of its own.
fn is_step(event: &Event) -> bool {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            physical_key,
            modifiers,
            ..
        }) => modifiers.command() && matches!(key.to_latin(*physical_key), Some('z' | 'y')),
        _ => false,
    }
}

/// A visit to a field: what it finds there, and whether it gives the field the focus.
#[derive(Default)]
struct Visit {
    text: String,
    had_focus: bool,
    gives_focus: bool,
}

impl Operation for Visit {
    fn traverse(
        &mut self,
        operate: &mut dyn FnMut(&mut dyn Operation),
    ) {
        operate(self);
    }

    fn focusable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        field: &mut dyn Focusable,
    ) {
        self.had_focus = field.is_focused();
        if self.gives_focus {
            field.focus();
        }
    }

    fn text_input(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        field: &mut dyn operation::TextInput,
    ) {
        // a field without a text lends its placeholder
        if let Cow::Owned(text) = field.text() {
            self.text = text;
        }
        if self.gives_focus {
            field.move_cursor_to_end();
        }
    }
}

impl<Message> Leave<'_, Message> {
    /// Returns what a visit to the field finds, which has the focus then if this `gives_focus`.
    fn visit(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        gives_focus: bool,
    ) -> Visit {
        let mut visit = Visit {
            gives_focus,
            ..Visit::default()
        };
        let layout = Layout::new(tree.size);
        self.field
            .operate(tree, layout, &Rectangle::INFINITE, renderer, &mut visit);
        visit
    }
}

impl<Message> widget::Meta for Leave<'_, Message> {}

impl<Message: Clone> Widget<Message, Theme, Renderer> for Leave<'_, Message> {
    fn size(&self) -> Size<Length> {
        self.field.size()
    }

    fn tag(&self) -> tree::Tag {
        self.field.tag()
    }

    fn state(&self) -> tree::State {
        self.field.state()
    }

    fn diff(
        &mut self,
        tree: &mut Tree,
    ) {
        self.field
            .diff(tree);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) {
        let before = self.visit(tree, renderer, false);
        self.field
            .layout(tree, renderer, limits);
        let after = self.visit(tree, renderer, false);
        if after.text != before.text {
            *tree = Tree::empty();
            tree.diff(&mut self.field);
            self.field
                .layout(tree, renderer, limits);
            self.visit(tree, renderer, before.had_focus);
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        self.field
            .operate(tree, layout, viewport, renderer, operation);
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
        if self
            .on_leave
            .is_some()
            && is_step(event)
        {
            return;
        }
        let was_focused = is_focused(&mut self.field, tree, layout, viewport, renderer);
        let mut event = Cow::Borrowed(event);
        // the step would keep what is selected, which may lie past the end of the text it leaves
        if was_focused && is_step(&event) {
            self.visit(tree, renderer, true);
            // iced takes a step back with Shift held for one more back
            if let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) =
                event.to_mut()
                && modifiers.shift()
            {
                *key = Key::Character("y".into());
            }
        }
        self.field
            .update(tree, &event, layout, cursor, renderer, shell, viewport);
        if was_focused
            && !is_focused(&mut self.field, tree, layout, viewport, renderer)
            && let Some(told) = &self.on_leave
        {
            shell.publish(told.clone());
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.field
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        self.field
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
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
        self.field
            .overlay(tree, layout, renderer, viewport, translation, window)
    }
}
