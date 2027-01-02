//! A pick that is typed in, in a line of code or in a well: as wide as what it shows, and what it
//! offers is narrowed to what has every word typed, the nearest first, in a list under it.

mod list;

use std::borrow::Cow;

use iced::advanced::layout::{self, Layout};
use iced::advanced::text::editor::Binding;
use iced::advanced::text::{Alignment, Input, Renderer as _, input};
use iced::advanced::widget::operation::Focusable;
use iced::advanced::widget::{self, Tree, tree};
use iced::advanced::{Shell, Text, Widget, mouse, overlay, renderer};
use iced::keyboard::key::Named;
use iced::keyboard::{self, Key};
use iced::widget::text_input::Status;
use iced::{Event, Length, Padding, Point, Rectangle, Renderer, Size, Theme, Vector};

use self::list::{LINE, LINES, List, tall};
use crate::field::{LEAST, ROOM, draw, fit, follow, given, gives};
use crate::measure::set;
use crate::menu::BAR;
use crate::theme::field::{CODE, PAD, Tone, narrowed, typed};
use crate::theme::menu::EDGE;
use crate::theme::{Scheme, font, size, spacing};

/// The room of the arrow of a pick in a well.
const ARROW: f32 = size::TEXT;
/// What a list says in the place of its first line where nothing it offers has what is typed.
const NONE: &str = "nothing by that name";

/// Returns a pick in a well, drawn as a field is whose value stands as `tone`, with an arrow: a
/// pick of code else, so it is typed in to narrow its list, and that lies whole in the window.
pub fn pick<'a, T, Message>(
    placeholder: &str,
    held: Option<T>,
    offered: Vec<T>,
    tone: Tone,
    on_pick: impl Fn(T) -> Message + 'a,
) -> Narrow<'a, T, Message>
where
    T: ToString + Clone,
{
    Narrow {
        well: Some(tone),
        ..typed_pick(placeholder, held.as_ref(), offered, on_pick)
    }
}

/// Returns a pick of code without an arrow or room at its sides, so that the line it stands on
/// reads as it is written: its outline lies about it. It holds `held`, which reads quietly
/// while another is typed in its place, or shows `placeholder`, and is as wide as that; typed
/// in, it has room for the longer of the two and for the caret. Its list is as wide as the
/// longest of what it offers, and the bar that says where its lines are of all it has.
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
        well: None,
        offered: offered.into(),
        on_pick: Box::new(on_pick),
        reads: Box::new(|_| None),
        status: None,
    }
}

/// What is typed where that is something of its own, and no word to pick by: how it will be
/// written, and what that tells.
type Reads<'a, Message> = Box<dyn Fn(&str) -> Option<(String, Message)> + 'a>;

/// A pick: what it shows and holds, what it offers, and what a pick of it tells.
pub struct Narrow<'a, T: Clone, Message> {
    /// What it holds, or its placeholder: what it reads while nothing is typed in it.
    shown: String,
    /// What it holds as it is written, or nothing.
    held: String,
    /// How its value stands, for one that lies in a well with an arrow; one of code has none.
    well: Option<Tone>,
    offered: Cow<'a, [T]>,
    on_pick: Box<dyn Fn(T) -> Message + 'a>,
    reads: Reads<'a, Message>,
    /// How it was drawn last: a frame is asked for when that is no longer so.
    status: Option<Status>,
}

/// What a pick keeps: its text, and what it offers of what is typed in it.
struct State<T> {
    input: Input<Renderer>,
    /// What it holds, as its text was last told to read while it is not typed in.
    held: Option<String>,
    /// Whether it is code that its line has not the room for.
    is_cut: bool,
    /// What has every word typed, the nearest first.
    near: Vec<T>,
    /// The lines of its list: those as they are written, or what is typed as it will be.
    lines: Vec<String>,
    /// The line that Enter takes, and the first that shows.
    marked: usize,
    first: usize,
}

/// Returns those of `offered` that have every word of `typed`, the nearest first: what has all
/// that is typed as it is typed, then the earlier the first word stands in a name the nearer it
/// is, and of two alike the shorter. A word is letters, digits and `@`, of either case, and what
/// has none is looked for as it is.
pub fn nearest<T: ToString + Clone>(
    offered: &[T],
    typed: &str,
) -> Vec<T> {
    let typed = typed.to_lowercase();
    let words: Vec<&str> = typed
        .split(|letter: char| !letter.is_alphanumeric() && letter != '@')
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
            (!words.is_empty() || name.contains(typed.trim()))
                && words
                    .iter()
                    .all(|word| name.contains(word))
        })
        .collect();
    let first = words.first();
    near.sort_by_key(|(name, _)| {
        let apart = !name.contains(typed.trim());
        (apart, first.map(|first| (name.find(first), name.len())))
    });
    near.into_iter()
        .map(|(_, offered)| offered.clone())
        .collect()
}

impl<'a, T: Clone, Message: 'a> Narrow<'a, T, Message> {
    /// Returns the room about what it reads: that of a field, and of the arrow at its right, or
    /// the little that code has.
    fn room(&self) -> Padding {
        match self.well {
            Some(_) => PAD.right(PAD.right + ARROW),
            None => CODE,
        }
    }

    /// Returns where the field of a pick that lies at `bounds` is: a well is all of it, and the
    /// outline of one of code lies about it, on room that is none of the line's.
    fn outlined(
        &self,
        bounds: Rectangle,
    ) -> Rectangle {
        match self.well {
            Some(_) => bounds,
            None => bounds.expand([0.0, CODE.left]),
        }
    }

    /// Asks `reads` of what is typed whether it is something of its own, as a number is where
    /// names are picked: the pick offers it alone meanwhile, as it will be written, and Enter
    /// tells what it reads as. What was asked before is asked first.
    pub fn reads(
        mut self,
        reads: impl Fn(&str) -> Option<(String, Message)> + 'a,
    ) -> Self {
        let first = self.reads;
        self.reads = Box::new(move |typed| first(typed).or_else(|| reads(typed)));
        self
    }

    /// Tells what is typed in the pick of `state` as what it reads as, or else the line that is
    /// marked, and leaves the pick.
    fn take(
        &self,
        state: &mut State<T>,
        shell: &mut Shell<'_, Message>,
    ) {
        let read = (self.reads)(&state.input.value()).map(|(_, told)| told);
        // what it holds is there already: taking it leaves the pick and tells nothing
        let is_held = read.is_none()
            && state
                .lines
                .get(state.marked)
                == Some(&self.held);
        let picked = state
            .near
            .get(state.marked)
            .map(|picked| (self.on_pick)(picked.clone()));
        if let Some(told) = read.or(picked) {
            if !is_held {
                shell.publish(told);
            }
            state
                .input
                .unfocus();
            shell.invalidate_layout();
        }
    }
}

impl<T: Clone, Message> widget::Meta for Narrow<'_, T, Message> {}

impl<T, Message> Widget<Message, Theme, Renderer> for Narrow<'_, T, Message>
where
    T: ToString + Clone + 'static,
    Message: Clone,
{
    fn size(&self) -> Size<Length> {
        let code = gives(fit(&self.held));
        let width = [code, Length::Shrink][usize::from(self.well.is_some())];
        Size::new(width, Length::Shrink)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State<T>>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::<T> {
            input: Input::new(),
            held: None,
            is_cut: false,
            near: Vec::new(),
            lines: Vec::new(),
            marked: 0,
            first: 0,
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
        // the outline of one of code is none of its width
        let about = self
            .well
            .map_or(0.0, |_| self.room().x());
        let wide = width - CODE.x() + about;
        let given = given(wide, limits);
        // a key moves no line aside that has more room than the text before it
        let room = ROOM.min(f32::max(given, f32::max(limits.max.width, LEAST)));
        let field = state.input.layout(
            renderer,
            limits,
            input::Layout {
                width: Length::Fixed(room),
                height: Length::Shrink,
                padding: self.room(),
                placeholder: &self.shown,
                font: Some(font::MONO),
                size: Some(size::TEXT.into()),
                line_height: None,
                alignment: Alignment::Left,
                multiline: None,
                is_secure: false,
            },
        );
        tree.size = Size::new(given, field.height);
        state.is_cut = self.well.is_none() && wide > given;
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
        let (bounds, room) = (self.outlined(layout.bounds()), self.room());
        let was_focused = state
            .input
            .is_focused();
        // what is typed is in no file, so a step back takes it, and it is gone once the pick is left
        let is_typed = !state
            .input
            .value()
            .is_empty();
        let edit = state
            .input
            .update(event, bounds, cursor, shell, |press| {
                let held = press.modifiers;
                match Binding::from_key_press(press)? {
                    Binding::Undo if is_typed && !held.shift() => Some(Binding::Sequence(vec![
                        Binding::SelectAll,
                        Binding::Backspace,
                    ])),
                    Binding::Undo | Binding::Redo => None,
                    // a key typed with the command key is a shortcut, for whoever listens
                    Binding::Insert(_) if held.command() && !held.alt() => None,
                    binding => Some(binding),
                }
            });
        let is_focused = state
            .input
            .is_focused();
        // pressed, it is empty to be typed in, and left, it reads what it holds again
        if was_focused != is_focused {
            let text = [self.held.as_str(), ""][usize::from(is_focused)];
            state
                .input
                .overwrite(text);
            // so `diff` has it read what it holds again, whatever takes the focus from it
            state.held = None;
        }
        if edit.is_some() || was_focused != is_focused {
            let typed = state.input.value();
            // what reads as something of its own is the one line, and no name is near it
            let read = (self.reads)(&typed).map(|(written, _)| vec![written]);
            state.near = match read {
                Some(_) => Vec::new(),
                None => nearest(&self.offered, &typed),
            };
            let names = state
                .near
                .iter()
                .map(T::to_string);
            state.lines = read.unwrap_or_else(|| names.collect());
            // what it holds is marked while nothing is typed, so Enter takes no other
            let held = state
                .lines
                .iter()
                .position(|line| typed.is_empty() && *line == self.held);
            (state.marked, state.first) = (held.unwrap_or(0), 0);
            shell.invalidate_layout();
            shell.request_redraw();
        }
        // Enter with the command key is for whoever listens beside the widgets
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(key @ (Named::Enter | Named::Tab | Named::ArrowUp | Named::ArrowDown)),
            modifiers,
            ..
        }) = event
            && is_focused
            && !(*key == Named::Enter && modifiers.command())
        {
            let lines = state
                .lines
                .len()
                .max(1);
            match key {
                Named::ArrowUp => state.marked = (state.marked + lines - 1) % lines,
                Named::ArrowDown => state.marked = (state.marked + 1) % lines,
                _ => self.take(state, shell),
            }
            shell.capture_event();
            shell.request_redraw();
        }
        follow(
            &state.input,
            &mut self.status,
            event,
            (bounds, room),
            cursor,
            shell,
        );
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        match cursor.is_over(self.outlined(layout.bounds())) {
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
        let state = tree
            .state
            .downcast_ref::<State<T>>();
        let (bounds, is_cut) = (self.outlined(layout.bounds()), state.is_cut);
        let status = self
            .status
            .unwrap_or(Status::Active);
        let style = match self.well {
            Some(tone) => typed(tone, false)(theme, status),
            None => narrowed(theme, status),
        };
        let cut = is_cut.then(|| bounds.shrink(self.room()));
        draw(&state.input, renderer, style, bounds, viewport, cut);
        if self.well.is_some() {
            let room = Size::new(ARROW, bounds.height);
            let arrow = Text {
                align_x: Alignment::Right,
                ..set(
                    Renderer::ARROW_DOWN_ICON.to_string(),
                    ARROW,
                    Renderer::ICON_FONT,
                    room,
                )
            };
            let at = Point::new(bounds.x + bounds.width - PAD.right, bounds.center_y());
            renderer.fill_text(arrow, at, Scheme::of(theme).on_surface_variant, *viewport);
        }
    }

    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut Tree,
        layout: Layout,
        _renderer: &Renderer,
        _viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'a, Message, Theme, Renderer>> {
        let state = tree
            .state
            .downcast_mut::<State<T>>();
        let typed = state.input.value();
        let mut lines = state.lines.clone();
        // a pick that offers nothing has no list until something is typed in it
        if lines.is_empty() && !typed.is_empty() {
            lines.push(NONE.to_owned());
        }
        if !state
            .input
            .is_focused()
            || lines.is_empty()
        {
            return Vec::new();
        }
        let pick = self.outlined(layout.bounds()) + translation;
        // code is set in a face of one width, so the longest of what is offered is the widest
        let longest = lines
            .iter()
            .max_by_key(|line| line.chars().count())
            .map_or(0.0, |line| fit(line));
        // it lies under its pick where its lines fit there, or where no more of them fit over it
        let (over, under) = (pick.y, window.height - pick.y - pick.height);
        let most = lines
            .len()
            .min(LINES);
        let is_under = tall(most) <= under || over <= under;
        let room = [over, under][usize::from(is_under)];
        let shown = most
            .min(((room - 2.0 * EDGE) / LINE) as usize)
            .max(1);
        // the line that is marked is one of those that show
        let least = (state.marked + 1).saturating_sub(shown);
        state.first = state
            .first
            .clamp(least, state.marked);
        // it has the room left of its lines that it has over them, so they stand under what its
        // pick reads, and lies left of there where it would not end in the window
        let width = EDGE + (longest + BAR).max(pick.width);
        let bounds = Rectangle {
            x: (pick.x + self.room().left - CODE.left - EDGE)
                .min(window.width - width)
                .max(0.0),
            y: match is_under {
                true => pick.y + pick.height,
                false => pick.y - tall(shown),
            },
            width,
            height: tall(shown),
        };
        let list = List {
            pick: self,
            state,
            lines,
            bounds,
            shown,
            window,
        };
        vec![overlay::Element::new(
            Box::new(list),
        )]
    }
}
