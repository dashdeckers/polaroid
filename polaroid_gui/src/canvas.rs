//! The canvas: the cards shown on a board, each ringed as its node stands, and their wires.

mod chip;
pub mod crumbs;
pub mod menu;
mod peek;
mod put;

use std::collections::BTreeSet;

use iced::widget::space;
use iced::{Point, Widget};
use polaroid_core::Name;
use polaroid_edit::Edit;
use polaroid_iced::theme::Scheme;
use polaroid_iced::{Board, Wire, board, card};
use serde_json::Value;

use self::put::{moved, whole, wired};
use crate::card::{self, Typing};
use crate::sidebar::{self, Drawn};
use crate::tags::Tags;
use crate::theme::card::LEAST;
use crate::theme::tile::SIZE;
use crate::theme::{self};
use crate::{Card, Key, Message, Shown, carry, glass};

/// The id of the canvas's board, by which it is asked to show all its cards.
pub const BOARD: &str = "canvas";

/// What lies on the canvas: the card of a node, or the chip of a name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Lies {
    Card(Key),
    Chip(Name),
}

impl Lies {
    /// Returns the key of the card it is; none for a chip.
    fn key(&self) -> Option<Key> {
        match self {
            Lies::Card(key) => Some(*key),
            Lies::Chip(_) => None,
        }
    }
}

/// Returns the board of what is `shown`, its rings in the colours of `scheme`, with what is
/// typed, and with the chips as the sidebar is `drawn`, which shows the same entries. The cards
/// that use the chip the cursor is on, `peek`, are ringed for it.
pub fn view<'a>(
    shown: &'a Shown,
    typing: &'a Option<Typing>,
    glass: &'a glass::State,
    scheme: &Scheme,
    selected: &'a BTreeSet<Key>,
    drawn: Drawn<'a>,
    peek: Option<&Name>,
) -> Board<'a, Lies, Message> {
    let (chain, help) = (drawn.chain, drawn.help);
    let tags = Tags {
        state: drawn.tags,
        document: drawn.document,
    };
    let spread =
        |ports: usize| (1..=ports).map(move |port| SIZE.height * port as f32 / (ports + 1) as f32);
    let peeked = peek
        .filter(|name| {
            shown
                .chips
                .contains_key(*name)
        })
        .map(|name| {
            (
                peek::using(tags.document, name),
                peek::hue(tags.document, name, scheme),
            )
        });
    // a stack is one card to the board, by the first of its cards, and shows the one on top
    let on_top = move |key: Key| {
        let top = shown.top(key);
        Some((
            top,
            shown
                .cards
                .get(&top)?,
        ))
    };
    let cards = shown
        .cards
        .keys()
        .filter(|key| shown.base(**key) == **key)
        .filter_map(move |key| Some((key, on_top(*key)?.1)))
        .map(move |(key, facts)| {
            let mut marks = glass.rings(facts, tags.document);
            let using = peeked
                .as_ref()
                .filter(|(nodes, _)| peek::is_among(&facts.spot, nodes));
            marks.extend(using.map(|(_, hue)| *hue));
            let card = card(Lies::Card(*key), facts.bounds)
                .inputs(spread(facts.inputs.len()))
                .outputs(spread(facts.outputs.len()))
                .ring(theme::ring(facts.status, scheme))
                .marks(marks)
                .selected(selected.contains(key));
            match facts.is_open {
                true => card.resizable(LEAST),
                false => card,
            }
        });
    let is_open = move |name: &Name| {
        drawn
            .state
            .is_open(name)
    };
    let chips = shown
        .chips
        .iter()
        .map(move |(name, facts)| {
            card(Lies::Chip(name.clone()), chip::bounds(facts, is_open(name)))
        });
    let content = move |lies: &Lies| {
        let card = lies
            .key()
            .and_then(on_top)
            .map(|(key, facts)| {
                let typed = typing
                    .as_ref()
                    .filter(|typing| typing.key == key);
                let chain = chain.within(key);
                card::view(facts, typed, &shown.frames, tags, chain, drawn.carry, help)
                    .map(move |message| Message::Card(key, message))
                    .boxed()
            });
        let chip = match lies {
            Lies::Chip(name) => shown
                .chips
                .get_key_value(name),
            Lies::Card(_) => None,
        };
        let chip = chip.map(|(name, facts)| chip::view(name, facts, is_open(name), drawn));
        card.or(chip)
            .unwrap_or_else(|| space().boxed())
    };
    // a card that is gone by the time the board tells of it changes nothing
    let nothing = || Edit::All(Vec::new());
    let of = move |lies: Lies, edit: &dyn Fn(&Card) -> Edit| {
        let card = lies
            .key()
            .and_then(on_top);
        Message::Edit(card.map_or_else(nothing, |(_, card)| edit(card)))
    };
    let end = |(key, port): (Key, usize)| (Lies::Card(shown.base(key)), port);
    let wire = |wire: &Wire<Key>| Wire {
        from: end(wire.from),
        to: end(wire.to),
    };
    let board = board(cards.chain(chips), content)
        .id(BOARD)
        .on_view(Message::View)
        .on_move(move |lies, by| match &lies {
            Lies::Chip(name) => {
                let chip = shown
                    .chips
                    .get(name);
                Message::Edit(chip.map_or_else(nothing, |chip| chip::moved(name, chip, by)))
            }
            Lies::Card(key) => Message::Edit(moved(shown, selected, *key, by)),
        })
        .on_select(|lies| {
            let cards = lies
                .iter()
                .filter_map(Lies::key);
            Message::Selected(cards.collect())
        })
        .on_resize(move |key, size| {
            of(key, &|card| {
                whole(card, ["/ui/w", "/ui/h"], [size.width, size.height])
            })
        })
        // the card of a group shows what is in it, as it is laid open by its arrow alone
        .on_double_press(move |lies| {
            let card = lies
                .key()
                .and_then(on_top);
            match (lies, card.and_then(|(_, card)| card.opens.clone())) {
                (Lies::Chip(name), _) => Message::Sidebar(sidebar::Message::Toggle(name)),
                (_, Some(canvas)) => Message::Show(canvas),
                (lies, None) => of(lies, &|card| card.set("/ui/open", !card.is_open)),
            }
        })
        .on_wire(move |wire| Message::Edit(wired(shown, &wire).unwrap_or_else(nothing)))
        // two cards stack where they are of one kind, which a note is not
        .on_stack(move |lies, on| {
            let (key, on) = (on_top(lies.key()?)?, on_top(on.key()?)?);
            let is_alike = key.1.kind.is_some() && key.1.kind == on.1.kind;
            is_alike.then_some(Message::Stack(key.0, on.0))
        })
        .on_menu(|at, among| Message::Menu(menu::Message::At(Some((at, among)))))
        .on_unwire(move |key, input| {
            of(key, &|card| {
                card.put(&format!("/inputs/{input}"), Some(Value::Null))
            })
        })
        .wires(
            shown
                .wires
                .iter()
                .map(wire),
        );
    // what is carried is let go on the canvas where no card of a node lies, which a note is not
    let on_canvas = move |(at, lies): (Point, Option<Lies>)| {
        let node = lies
            .as_ref()
            .and_then(Lies::key)
            .and_then(on_top);
        node.is_none_or(|(_, card)| card.sheet.is_some())
            .then_some(at)
    };
    match drawn
        .carry
        .carried()
    {
        Some(_) => board
            .on_hover(move |over| Message::Carry(carry::Message::Canvas(over.and_then(on_canvas)))),
        None => board,
    }
}
