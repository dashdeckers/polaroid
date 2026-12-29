//! A menu at a point: a list of groups, and beside it the items of the group that is open.

mod draw;
mod lists;
mod update;

use iced::advanced::layout::{Layout, Limits};
use iced::advanced::widget::{Meta, Tree, tree};
use iced::advanced::{Shell, Widget, mouse, renderer};
use iced::{Event, Fill, Length, Point, Rectangle, Renderer, Size, Theme};

pub(crate) use self::draw::{BAR, bar};
use self::lists::Hit;
pub(crate) use self::lists::turned;
use crate::theme::font;
use crate::theme::menu::{GAP, MARK, SIDE, TEXT};
use crate::width_of;

/// A line that tells something: what it reads, what is said at its end, and what it tells.
#[derive(Clone, Debug, PartialEq)]
pub struct Item<Message> {
    pub label: String,
    /// What is said at the end of its line, as its shortcut: nothing where it is empty.
    pub aside: String,
    pub message: Message,
}

/// Returns a menu of `groups`, each a label over its items, at the point `at` of its room.
pub fn menu<Message>(
    at: Point,
    groups: Vec<(String, Vec<Item<Message>>)>,
) -> Menu<Message> {
    let wide = |text: &str| width_of(text, TEXT, font::SANS);
    // a list is as wide as the widest of its lines, each with what is said at its end
    let line = |item: &Item<Message>| match item.aside.as_str() {
        "" => wide(&item.label),
        aside => wide(&item.label) + GAP + wide(aside),
    };
    let widest = |widths: &mut dyn Iterator<Item = f32>| widths.fold(0.0, f32::max) + 2.0 * SIDE;
    let width = widest(
        &mut groups
            .iter()
            .map(|(label, _)| wide(label)),
    );
    let widths = groups
        .iter()
        .map(|(_, items)| {
            widest(
                &mut items
                    .iter()
                    .map(line),
            )
        })
        .collect();
    Menu {
        at,
        groups,
        width: width + MARK,
        widths,
        on_close: None,
    }
}

/// The groups in a list, and the items of the one that is open in a list beside it: both are
/// moved to lie inside the room of the menu, which is all that it is given.
pub struct Menu<Message> {
    at: Point,
    groups: Vec<(String, Vec<Item<Message>>)>,
    /// The width of the list of the groups, and of the list of the items of each.
    width: f32,
    widths: Vec<f32>,
    on_close: Option<Message>,
}

impl<Message> Menu<Message> {
    /// Tells `on_close` at a press beside the lists, and at Escape.
    pub fn on_close(
        mut self,
        on_close: Message,
    ) -> Self {
        self.on_close = Some(on_close);
        self
    }

    /// Returns the items of the group at `group`, or none for a group it has not.
    fn items_of(
        &self,
        group: Option<usize>,
    ) -> &[Item<Message>] {
        group
            .and_then(|group| {
                self.groups
                    .get(group)
            })
            .map_or(&[], |(_, items)| items)
    }
}

/// What a menu keeps: the group whose items are shown, the item of it that is lit, where the
/// cursor last was, and the first line in sight of the groups and of the items.
#[derive(Default)]
struct State {
    open: Option<usize>,
    item: Option<usize>,
    last: Option<Point>,
    first: (usize, usize),
}

impl<Message> Meta for Menu<Message> {}

impl<Message: Clone> Widget<Message, Theme, Renderer> for Menu<Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Fill, Fill)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        _renderer: &Renderer,
        limits: &Limits,
    ) {
        tree.size = limits.resolve(Fill, Fill, Size::ZERO);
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
        self.handle(state, event, layout.bounds(), cursor, shell);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        let state = tree
            .state
            .downcast_ref::<State>();
        let hit = cursor
            .position_over(bounds)
            .map(|point| self.hit(state, point, bounds));
        match hit {
            Some(Hit::Group(_) | Hit::Item(_)) => mouse::Interaction::Pointer,
            // over a list, what lies under it is not under the cursor
            Some(Hit::Edge) => mouse::Interaction::Idle,
            Some(Hit::Beside) | None => mouse::Interaction::None,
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
        _viewport: &Rectangle,
    ) {
        let state = tree
            .state
            .downcast_ref::<State>();
        self.paint(state, renderer, theme, layout.bounds());
    }
}
