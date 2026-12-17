//! A pick of code that is typed in: as wide as what it shows, and what it offers is narrowed
//! to what has every word typed, the nearest first.

use std::borrow::Cow;

use iced::advanced::layout::{self, Layout};
use iced::advanced::text::editor::Binding;
use iced::advanced::text::{Alignment, Input, input};
use iced::advanced::widget::operation::Focusable;
use iced::advanced::widget::{self, Tree, tree};
use iced::advanced::{Shell, Widget, mouse, overlay, renderer};
use iced::keyboard::key::Named;
use iced::keyboard::{self, Key};
use iced::overlay::menu::{self, Menu};
use iced::widget::text::Ellipsis;
use iced::widget::text_input::Status;
use iced::{Event, Length, Rectangle, Renderer, Size, Theme, Vector, window};

use crate::field::fit;
use crate::theme::field::{CODE, narrowed};
use crate::theme::{font, size, spacing};

/// How wide the bar is that iced lays over the right of a menu too long for its window.
const BAR: f32 = 10.0;

/// Returns where the field of a pick that lies at `bounds` on its line is: about it, on the
/// room of its outline, which is none of the line's.
fn outlined(bounds: Rectangle) -> Rectangle {
    bounds.expand([0.0, CODE.left])
}

/// Returns a pick of code without an arrow or room at its sides, so that the line it stands on
/// reads as it is written: its outline lies about it. It holds `held`, which reads quietly
/// while another is typed in its place, or shows `placeholder`, and is as wide as that; typed
/// in, it has room for the longer of the two and for the caret. Its menu is as wide as the
/// longest of what it offers, and the bar it is scrolled by.
pub fn typed_pick<'a, T, Message>(
    placeholder: &str,
    held: Option<&T>,
    offered: impl Into<Cow<'a, [T]>>,
    on_pick: impl Fn(T) -> Message + 'a,
) -> Narrow<'a, T, Message>
where
    T: ToString + Clone,
{
    let held = held.map(T::to_string);
    Narrow {
        shown: held
            .clone()
            .unwrap_or_else(|| placeholder.to_owned()),
        held: held.unwrap_or_default(),
        offered: offered.into(),
        on_pick: Box::new(on_pick),
        reads: Box::new(|_| None),
        menu: Box::new(menu::default),
        status: None,
    }
}

/// What is told of what is typed where that is something of its own, and no word to pick by.
type Reads<'a, Message> = Box<dyn Fn(&str) -> Option<Message> + 'a>;

/// A pick of code: what it shows and holds, what it offers, and what a pick of it tells.
pub struct Narrow<'a, T: Clone, Message> {
    /// What it holds, or its placeholder: what it reads while nothing is typed in it.
    shown: String,
    /// What it holds as it is written, or nothing.
    held: String,
    offered: Cow<'a, [T]>,
    on_pick: Box<dyn Fn(T) -> Message + 'a>,
    reads: Reads<'a, Message>,
    menu: menu::StyleFn<'a, Theme>,
    /// How it was drawn last: a frame is asked for when that is no longer so.
    status: Option<Status>,
}

/// What a pick keeps: its text, its menu, and what it offers of what is typed in it.
struct State<T> {
    input: Input<Renderer>,
    menu: menu::State,
    /// What it holds, as its text was last told to read while it is not typed in.
    held: Option<String>,
    /// What has every word typed, the nearest first.
    near: Vec<T>,
    /// The one of them that Enter takes.
    marked: Option<usize>,
}

/// Returns those of `offered` that have every word of `typed`, the nearest first: the earlier
/// the first word stands in a name the nearer it is, and of two alike the shorter. A word is
/// letters and digits, of either case, and what stands between two of them is not looked for.
pub fn nearest<T: ToString + Clone>(
    offered: &[T],
    typed: &str,
) -> Vec<T> {
    let typed = typed.to_lowercase();
    let words: Vec<&str> = typed
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let mut near: Vec<(String, &T)> = offered
        .iter()
        .map(|offered| {
            (
                offered
                    .to_string()
                    .to_lowercase(),
                offered,
            )
        })
        .filter(|(name, _)| {
            words
                .iter()
                .all(|word| name.contains(word))
        })
        .collect();
    let first = words.first();
    near.sort_by_key(|(name, _)| first.map(|first| (name.find(first), name.len())));
    near.into_iter()
        .map(|(_, offered)| offered.clone())
        .collect()
}

impl<'a, T: Clone, Message> Narrow<'a, T, Message> {
    /// Asks `reads` of what is typed whether it is something of its own, as a number is where
    /// names are picked: Enter tells what it reads as, and the pick offers nothing meanwhile.
    pub fn reads(
        mut self,
        reads: impl Fn(&str) -> Option<Message> + 'a,
    ) -> Self {
        self.reads = Box::new(reads);
        self
    }
}

impl<T: Clone, Message> widget::Meta for Narrow<'_, T, Message> {}

impl<T, Message> Widget<Message, Theme, Renderer> for Narrow<'_, T, Message>
where
    T: ToString + Clone + 'static,
    Message: Clone,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<T>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<T> {
            input: Input::new(),
            menu: menu::State::new(),
            held: None,
            near: Vec::new(),
            marked: None,
        })
    }

    fn diff(
        &mut self,
        tree: &mut Tree,
    ) {
        let state = tree
            .state
            .downcast_mut::<State<T>>();
        // what it holds is its text until it is typed in, and again once it holds another
        if state
            .held
            .as_deref()
            != Some(&self.held)
            && !state
                .input
                .is_focused()
        {
            state
                .input
                .overwrite(&self.held);
            state.held = Some(self.held.clone());
        }
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) {
        let state = tree
            .state
            .downcast_mut::<State<T>>();
        let typed = state.input.value();
        let width = match state
            .input
            .is_focused()
            && !typed.is_empty()
        {
            true => fit(&self.shown).max(fit(&typed)) + spacing::XS,
            false => fit(&self.shown),
        };
        let field = state.input.layout(
            renderer,
            limits,
            input::Layout {
                width: Length::Fixed(width),
                height: Length::Shrink,
                padding: CODE,
                placeholder: &self.shown,
                font: Some(font::MONO),
                size: Some(size::TEXT.into()),
                line_height: None,
                alignment: Alignment::Default,
                multiline: None,
                is_secure: false,
            },
        );
        tree.size = Size::new(field.width - CODE.x(), field.height);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        _viewport: &Rectangle,
        _renderer: &Renderer,
        operation: &mut dyn widget::Operation,
    ) {
        let state = tree
            .state
            .downcast_mut::<State<T>>();
        operation.focusable(None, layout.bounds(), &mut state.input);
        operation.text_input(None, layout.bounds(), &mut state.input);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree
            .state
            .downcast_mut::<State<T>>();
        let bounds = outlined(layout.bounds());
        let was_focused = state
            .input
            .is_focused();
        let edit = state
            .input
            .update(event, bounds, cursor, shell, Binding::from_key_press);
        let is_focused = state
            .input
            .is_focused();
        // pressed, it is empty to be typed in, and left, it reads what it holds again
        if was_focused != is_focused {
            let text = [self.held.as_str(), ""][usize::from(is_focused)];
            state
                .input
                .overwrite(text);
        }
        if edit.is_some() || was_focused != is_focused {
            let typed = state.input.value();
            state.near = match (self.reads)(&typed) {
                Some(_) => Vec::new(),
                None => nearest(&self.offered, &typed),
            };
            state.marked = Some(0);
            shell.invalidate_layout();
            shell.request_redraw();
        }
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(key @ (Named::Enter | Named::Tab | Named::ArrowUp | Named::ArrowDown)),
            ..
        }) = event
            && is_focused
        {
            let lines = state
                .near
                .len()
                .max(1);
            let marked = state
                .marked
                .unwrap_or_default();
            match key {
                Named::ArrowUp => state.marked = Some((marked + lines - 1) % lines),
                Named::ArrowDown => state.marked = Some((marked + 1) % lines),
                // Enter and Tab take what is typed as what it reads as, or the one that is marked
                _ => {
                    let read = (self.reads)(&state.input.value());
                    let picked = state
                        .near
                        .get(marked)
                        .map(|picked| (self.on_pick)(picked.clone()));
                    if let Some(told) = read.or(picked) {
                        shell.publish(told);
                        state
                            .input
                            .unfocus();
                        state.held = None;
                        shell.invalidate_layout();
                    }
                }
            }
            shell.capture_event();
            shell.request_redraw();
        }
        let is_hovered = cursor.is_over(bounds);
        let status = match (
            state
                .input
                .is_focused(),
            is_hovered,
        ) {
            (true, _) => Status::Focused { is_hovered },
            (false, true) => Status::Hovered,
            (false, false) => Status::Active,
        };
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            self.status = Some(status);
            let at = bounds
                .shrink(CODE)
                .position();
            shell.request_input_method(
                &state
                    .input
                    .input_method(at),
            );
        } else if self.status != Some(status) {
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        match cursor.is_over(outlined(layout.bounds())) {
            true => mouse::Interaction::Text,
            false => mouse::Interaction::None,
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;

        let state = tree
            .state
            .downcast_ref::<State<T>>();
        let bounds = outlined(layout.bounds());
        let status = self
            .status
            .unwrap_or(Status::Active);
        let style = narrowed(theme, status);
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: style.border,
                ..renderer::Quad::default()
            },
            style.background,
        );
        state.input.draw(
            renderer,
            bounds,
            *viewport,
            input::Style {
                value: style.value,
                selection: style.selection,
                placeholder: style.placeholder,
            },
        );
    }

    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut Tree,
        layout: Layout,
        renderer: &Renderer,
        _viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'a, Message, Theme, Renderer>> {
        let State {
            input,
            menu,
            held,
            near,
            marked,
        } = tree
            .state
            .downcast_mut::<State<T>>();
        if !input.is_focused() || near.is_empty() {
            return Vec::new();
        }
        // code is set in a face of one width, so the longest of what is offered is the widest
        let longest = near
            .iter()
            .map(T::to_string)
            .max_by_key(|name| name.chars().count());
        let width = fit(&longest.unwrap_or_default()) + BAR;
        let on_pick = &self.on_pick;
        let on_pick = move |picked| {
            input.unfocus();
            *held = None;
            on_pick(picked)
        };
        let bounds = outlined(layout.bounds());
        let menu = Menu::new(menu, near, marked, &T::to_string, on_pick, None, &self.menu)
            .width(width.max(bounds.width))
            .padding(CODE)
            .font(font::MONO)
            .text_size(size::TEXT)
            .ellipsis(Ellipsis::None);
        vec![menu.overlay(
            renderer,
            bounds.position() + translation,
            window,
            bounds.height,
        )]
    }
}
