//! A field that tells the notches it is turned by while it has the focus: of the wheel over it,
//! and of the arrow keys up and down.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Tree, tree};
use iced::advanced::{Shell, Widget, mouse, overlay, renderer};
use iced::keyboard::key::Named;
use iced::keyboard::{self, Key, Modifiers};
use iced::mouse::ScrollDelta;
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

use crate::leave::is_focused;

/// Returns `field`, which asks `on_notch` what the notches it is turned by tell: over none up,
/// under none down, and ten for one while Shift is held. Where that is nothing, the wheel and
/// the keys are the field's and its surroundings' as ever.
pub fn notch<'a, Message: 'a>(
    field: impl Widget<Message, Theme, Renderer> + 'a,
    on_notch: impl Fn(i32) -> Option<Message> + 'a,
) -> Notch<'a, Message> {
    Notch {
        field: [field._boxed()],
        on_notch: Box::new(on_notch),
    }
}

/// A field, and what its notches tell.
pub struct Notch<'a, Message> {
    field: [Element<'a, Message>; 1],
    on_notch: Box<dyn Fn(i32) -> Option<Message> + 'a>,
}

/// Returns the notches `event` turns a field by, before Shift; the wheel counts only while
/// `is_over`.
fn notches(
    event: &Event,
    is_over: bool,
) -> i32 {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::ArrowUp),
            ..
        }) => 1,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::ArrowDown),
            ..
        }) => -1,
        // with Shift held some systems turn the wheel sideways
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: ScrollDelta::Lines { x, y } | ScrollDelta::Pixels { x, y },
        }) if is_over => (x + y).signum() as i32,
        _ => 0,
    }
}

impl<Message> widget::Meta for Notch<'_, Message> {}

impl<Message> Widget<Message, Theme, Renderer> for Notch<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Modifiers>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Modifiers::default())
    }

    fn diff(
        &mut self,
        tree: &mut Tree,
    ) {
        tree.diff_children(&mut self.field);
    }

    fn size(&self) -> Size<Length> {
        let [field] = &self.field;
        field.size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) {
        for (field, child) in self
            .field
            .iter_mut()
            .zip(&mut tree.children)
        {
            field.layout(child, renderer, limits);
            tree.size = child.size;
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
        for (field, (layout, tree)) in self
            .field
            .iter_mut()
            .zip(layout.iter_mut(&mut tree.children))
        {
            field.operate(tree, layout, viewport, renderer, operation);
        }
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
        let held = tree
            .state
            .downcast_mut::<Modifiers>();
        if let Event::Keyboard(keyboard::Event::ModifiersChanged(now)) = event {
            *held = *now;
        }
        let notches = notches(event, cursor.is_over(layout.bounds()))
            * match held.shift() {
                true => 10,
                false => 1,
            };
        for (field, (layout, tree)) in self
            .field
            .iter_mut()
            .zip(layout.iter_mut(&mut tree.children))
        {
            let told = (notches != 0 && is_focused(field, tree, layout, viewport, renderer))
                .then(|| (self.on_notch)(notches))
                .flatten();
            // a notch that tells something is no one else's: nothing scrolls or zooms for it
            match told {
                Some(told) => {
                    shell.publish(told);
                    shell.capture_event();
                }
                None => field.update(tree, event, layout, cursor, renderer, shell, viewport),
            }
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
            .iter()
            .zip(layout.iter(&tree.children))
            .map(|(field, (layout, tree))| {
                field.mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .next()
            .unwrap_or_default()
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
        for (field, (layout, tree)) in self
            .field
            .iter()
            .zip(layout.iter(&tree.children))
        {
            field.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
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
            .iter_mut()
            .zip(layout.iter_mut(&mut tree.children))
            .flat_map(|(field, (layout, tree))| {
                field.overlay(tree, layout, renderer, viewport, translation, window)
            })
            .collect()
    }
}
