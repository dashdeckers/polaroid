//! Fields to type in, each drawn as its value stands.

use iced::advanced::layout::{self, Layout};
use iced::advanced::shell::Tracking;
use iced::advanced::text::editor::{Binding, Motion};
use iced::advanced::text::{Alignment, Fragment, Input, IntoFragment, Renderer as _, input};
use iced::advanced::widget::operation::{self, Focusable, Outcome, TextInput, focusable};
use iced::advanced::widget::{self, Operation, Tree, tree};
use iced::advanced::{Renderer as _, Shell, Text, Widget, mouse, renderer};
use iced::widget::text::Wrapping;
use iced::widget::text_input::{self, Status};
use iced::widget::{Button, button, text};
use iced::{Element, Event, Font, Length, Padding, Rectangle, Renderer, Size, Theme, window};

use crate::measure::set;
use crate::theme::field::{CODE, PAD, Tone, typed};
use crate::theme::{self, font, size, spacing};
use crate::width_of;

/// The room the line of a field or a pick of code has where its parent gives as much. It is
/// wider than any text, and has an end, from which a text that reads from the right is laid out.
pub(crate) const ROOM: f32 = 100_000.0;

/// Returns the width of code that is `wide` whole: that, and no more than its line leaves. What is
/// short has nothing to give, and takes no share from what gives way.
pub(crate) fn gives(wide: f32) -> Length {
    let gives = Length::Fit.stack(Length::Fill.max(0.0));
    [Length::Fit, gives][usize::from(wide > LEAST)]
}

/// The width that a value of code keeps where its line is measured: about twelve letters.
pub(crate) const LEAST: f32 = 12.0 * 0.6 * size::TEXT;

/// Returns how wide a value of code is under `limits` that is `wide` whole. Where nothing holds its
/// line in, the line is measured, and the value gives way lightly: by a quarter at the most.
pub(crate) fn given(
    wide: f32,
    limits: &layout::Limits,
) -> f32 {
    let layout::Limits { max, infinite, .. } = limits;
    let light = f32::max(0.75 * wide, LEAST);
    let least = [0.0, light][usize::from(infinite.width)];
    wide.min(f32::max(max.width, least))
}

/// Returns a field to type in that holds `value`, or shows `placeholder` while it is empty.
pub fn field<'a, Message>(
    placeholder: &'a str,
    value: impl IntoFragment<'a>,
    tone: Tone,
) -> Field<'a, Message> {
    Field {
        id: None,
        placeholder,
        value: value.into_fragment(),
        tone,
        is_code: false,
        font: None,
        multiline: None,
        on_input: None,
        on_submit: None,
        on_leave: None,
        status: None,
    }
}

/// A field to type in, on the line of text that iced's own field stands on. A text it is given and
/// does not hold makes it a new field. One that tells nothing when it is left has steps back and
/// forward of its own; any other leaves their keys to whoever listens beside the widgets.
pub struct Field<'a, Message> {
    id: Option<widget::Id>,
    placeholder: &'a str,
    value: Fragment<'a>,
    tone: Tone,
    is_code: bool,
    font: Option<Font>,
    multiline: Option<Wrapping>,
    on_input: Option<Box<dyn Fn(String) -> Message + 'a>>,
    on_submit: Option<Message>,
    on_leave: Option<Message>,
    /// How it was drawn last: a frame is asked for when that is no longer so.
    status: Option<Status>,
}

/// What a field keeps from one view to the next: its line, and what it told last.
struct State {
    input: Input<Renderer>,
    told: Option<Tracking>,
    /// Whether its text is wider than its line lets it be.
    is_cut: bool,
}

impl<'a, Message> Field<'a, Message> {
    /// Names the field, for whoever gives the focus to a widget by its name.
    pub fn id(
        mut self,
        id: impl Into<widget::Id>,
    ) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Sets the font of what the field holds.
    pub fn font(
        mut self,
        font: Font,
    ) -> Self {
        self.font = Some(font);
        self
    }

    /// Gives the field several lines, wrapped as `wrapping` says, where there is one: Enter begins
    /// the next.
    pub fn multiline(
        mut self,
        wrapping: Option<Wrapping>,
    ) -> Self {
        self.multiline = wrapping;
        self
    }

    /// Has the field tell what it holds after each key that changes it. A field that is given
    /// none is not typed in.
    pub fn on_input(
        mut self,
        on_input: impl Fn(String) -> Message + 'a,
    ) -> Self {
        self.on_input = Some(Box::new(on_input));
        self
    }

    /// Has the field tell `on_submit` when Enter is pressed in it.
    pub fn on_submit(
        mut self,
        on_submit: Message,
    ) -> Self {
        self.on_submit = Some(on_submit);
        self
    }

    /// Has the field tell `on_leave` when it loses the focus that it had.
    pub fn on_leave(
        mut self,
        on_leave: Message,
    ) -> Self {
        self.on_leave = Some(on_leave);
        self
    }

    /// Returns the room about what the field holds.
    fn room(&self) -> Padding {
        // half of the room for the caret lies before a text of code, which so stands in the middle
        let code = CODE.left(CODE.left + spacing::XS / 2.0);
        [PAD, code][usize::from(self.is_code)]
    }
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

/// Asks for what the line `input` of a field at `bounds` needs after `event`, and keeps how it was
/// `drawn`: a frame where it is drawn otherwise now, and there the input method at its caret.
pub(crate) fn follow<Message>(
    input: &Input<Renderer>,
    drawn: &mut Option<Status>,
    event: &Event,
    (bounds, room): (Rectangle, Padding),
    cursor: mouse::Cursor,
    shell: &mut Shell<'_, Message>,
) {
    let is_hovered = cursor.is_over(bounds);
    let status = match (input.is_focused(), is_hovered) {
        (true, _) => Status::Focused { is_hovered },
        (false, true) => Status::Hovered,
        (false, false) => Status::Active,
    };
    if let Event::Window(window::Event::RedrawRequested(_)) = event {
        *drawn = Some(status);
        let at = bounds
            .shrink(room)
            .position();
        shell.request_input_method(&input.input_method(at));
    } else if *drawn != Some(status) {
        shell.request_redraw();
    }
}

/// Draws the field of the line `input` at `bounds` in `style`: its well, its outline and its text.
/// Code that is `cut` to a room reads its two ends in the middle of it until it is typed in.
pub(crate) fn draw(
    input: &Input<Renderer>,
    renderer: &mut Renderer,
    style: text_input::Style,
    bounds: Rectangle,
    viewport: &Rectangle,
    cut: Option<Rectangle>,
) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border: style.border,
            ..renderer::Quad::default()
        },
        style.background,
    );
    if let Some(within) = cut
        && !input.is_focused()
    {
        let held = input
            .text()
            .into_owned();
        let dotted = Text {
            align_x: Alignment::Center,
            ellipsis: text::Ellipsis::Middle,
            ..set(held, size::TEXT, font::MONO, within.size())
        };
        return renderer.fill_text(dotted, within.center(), style.value, *viewport);
    }
    input.draw(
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

impl<Message> widget::Meta for Field<'_, Message> {}

impl<Message: Clone> Widget<Message, Theme, Renderer> for Field<'_, Message> {
    fn size(&self) -> Size<Length> {
        let code = gives(fit(&self.value));
        let width = [Length::Fill, code][usize::from(self.is_code)];
        Size::new(width, Length::Fit)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            input: Input::new(),
            told: None,
            is_cut: false,
        })
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) {
        let state = tree
            .state
            .downcast_mut::<State>();
        let had_focus = state
            .input
            .is_focused();
        // a text it is given and did not tell is the text of a new field
        let is_new = state
            .told
            .as_ref()
            .is_none_or(Tracking::is_processed)
            && state.input.value() != self.value;
        if is_new {
            state.input = Input::new();
            state
                .input
                .overwrite(&self.value);
        }
        let wide = fit(&state.input.text()) + spacing::XS;
        let given = given(wide, limits);
        // a line of code has the room of its field at the least, or what is typed would scroll early
        let room = ROOM.min(f32::max(given, f32::max(limits.max.width, LEAST)));
        let (width, alignment) = match self.is_code {
            true => (Length::Fixed(room), Alignment::Left),
            false => (Length::Fill, Alignment::Default),
        };
        tree.size = state.input.layout(
            renderer,
            limits,
            input::Layout {
                width,
                height: Length::Fit,
                padding: self.room(),
                placeholder: self.placeholder,
                font: self.font,
                size: Some(size::TEXT.into()),
                line_height: None,
                alignment,
                multiline: self.multiline,
                is_secure: false,
            },
        );
        if is_new && had_focus {
            state.input.focus();
            state
                .input
                .move_cursor_to_end();
        }
        if self.is_code {
            tree.size.width = given;
            state.is_cut = wide > given;
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        _viewport: &Rectangle,
        _renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let state = tree
            .state
            .downcast_mut::<State>();
        operation.text_input(self.id.as_ref(), layout.bounds(), &mut state.input);
        operation.focusable(self.id.as_ref(), layout.bounds(), &mut state.input);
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
            .downcast_mut::<State>();
        let bounds = layout.bounds();
        let had_focus = state
            .input
            .is_focused();
        let is_told = self
            .on_leave
            .is_some();
        if let Some(on_input) = &self.on_input {
            let edit = state
                .input
                .update(event, bounds, cursor, shell, |press| {
                    let held = press.modifiers;
                    match Binding::from_key_press(press)? {
                        // Enter with the command key is for whoever listens beside the widgets
                        Binding::Enter if held.command() => None,
                        Binding::Enter => self
                            .on_submit
                            .clone()
                            .map(Binding::Custom)
                            .or(Some(Binding::Enter)),
                        // what it tells is written somewhere, and there the steps are kept
                        Binding::Undo | Binding::Redo if is_told => None,
                        step @ (Binding::Undo | Binding::Redo) => {
                            // iced takes a step back with Shift held for one more back
                            let step = [step, Binding::Redo][usize::from(held.shift())].clone();
                            // it would keep what is selected, also past the end of what it leaves
                            Some(Binding::Sequence(vec![
                                Binding::Move(Motion::DocumentEnd),
                                step,
                            ]))
                        }
                        // a key typed with the command key is a shortcut, for whoever listens
                        Binding::Insert(_) if held.command() && !held.alt() => None,
                        binding => Some(binding),
                    }
                });
            if edit.is_some() {
                state.told = Some(shell.publish_and_track(on_input(state.input.value())));
            }
        }
        let input = &mut state.input;
        // after the dots stand the last letters, and not those that lie there while it is typed in
        let is_after = matches!(cursor.position(), Some(at) if at.x > bounds.center_x());
        if state.is_cut && !had_focus && input.is_focused() && is_after {
            input.move_cursor_to_end();
        }
        if had_focus
            && !input.is_focused()
            && let Some(told) = &self.on_leave
        {
            shell.publish(told.clone());
        }
        let place = (bounds, self.room());
        follow(&state.input, &mut self.status, event, place, cursor, shell);
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        match cursor.is_over(layout.bounds()) {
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
            .downcast_ref::<State>();
        let status = self
            .status
            .unwrap_or(Status::Active);
        let style = typed(self.tone, self.is_code)(theme, status);
        let (bounds, is_cut) = (layout.bounds(), state.is_cut);
        let cut = is_cut.then(|| bounds.shrink(self.room()));
        draw(&state.input, renderer, style, bounds, viewport, cut);
    }
}

/// Returns how wide a pick is that shows `shown` as code.
pub(crate) fn fit(shown: &str) -> f32 {
    width_of(shown, size::TEXT, font::MONO) + CODE.x()
}

/// Returns a field of code as wide as what it shows: `value`, or `placeholder` while it is empty.
pub fn fitted<'a, Message>(
    placeholder: &'a str,
    value: &str,
    tone: Tone,
) -> Field<'a, Message> {
    Field {
        is_code: true,
        font: Some(font::MONO),
        ..field(placeholder, value.to_owned(), tone)
    }
}

/// Returns a word of code that a press turns into another, as `True` into `False`: it has the
/// room of a pick of code about it, and no well.
pub fn word<'a, Message: Clone + 'a>(shown: &'a str) -> Button<'a, Message> {
    let shown = text(shown)
        .font(font::MONO)
        .size(size::TEXT);
    button(shown._boxed())
        .padding(CODE)
        .style(theme::button::word)
}
