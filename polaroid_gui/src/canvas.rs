//! The canvas: the cards shown on a board, each ringed as its node stands, and their wires.

mod chip;
pub mod crumbs;
pub mod menu;
mod peek;
pub mod put;

use std::collections::BTreeSet;

use iced::Widget;
use iced::widget::space;
use polaroid_core::Name;
use polaroid_edit::{Carried, Edit, List};
use polaroid_iced::theme::Scheme;
use polaroid_iced::{Board, Told, Wire, board, card};

use self::put::{moved, whole, wired};
use crate::card::{self, Typing};
use crate::sidebar::{self, Drawn};
use crate::theme::card::LEAST;
use crate::theme::tile::SIZE;
use crate::theme::{self};
use crate::{Card, Key, Message, Shown, carry, glass};

/// The id of the canvas's board, by which it is given the focus.
pub const BOARD: &str = "canvas";

/// What lies on the canvas: the card of a node, or the chip of a name.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Lies {
    Card(Key),
    Chip(Name),
}

impl Lies {
    /// Returns the key of the card it is; none for a chip.
    pub fn key(&self) -> Option<Key> {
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
    selected: &'a BTreeSet<Lies>,
    drawn: Drawn<'a>,
    peek: Option<&Name>,
) -> Board<'a, Lies, Message> {
    let (chain, help, carry) = (drawn.chain, drawn.help, drawn.carry);
    let document = drawn.document;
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
                peek::using(document, name),
                peek::hue(document, name, scheme),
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
            let mut marks = glass.rings(facts, document);
            let using = peeked
                .as_ref()
                .filter(|(nodes, _)| peek::is_among(&facts.spot, nodes));
            marks.extend(using.map(|(_, hue)| *hue));
            let card = card(Lies::Card(*key), facts.bounds)
                .inputs(spread(facts.inputs.len()))
                .outputs(spread(facts.outputs.len()))
                .ring(theme::ring(facts.status, scheme))
                .marks(marks)
                .selected(selected.contains(&Lies::Card(*key)));
            match facts.is_open {
                true => card.resizable(LEAST),
                false => card,
            }
        });
    let is_open = move |name: &Name| sidebar::is_open(document, name);
    let chips = shown
        .chips
        .iter()
        .map(move |(name, facts)| {
            let lies = Lies::Chip(name.clone());
            let is_selected = selected.contains(&lies);
            card(lies, chip::bounds(facts, is_open(name))).selected(is_selected)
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
                card::view(facts, typed, &shown.frames, document, chain, carry, help)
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
    // the canvas is bare where nothing lies, or a note, or the chip carried, or one that it moves
    let lifted = carry.lifted();
    let is_bare = move |lies: &Lies| match lies {
        Lies::Card(key) => {
            on_top(*key).is_some_and(|(_, card)| card.sheet.is_some() && !card.is_open)
        }
        Lies::Chip(_) => match lifted.map(|lifted| (&lifted.carried, lifted.lies)) {
            Some((Carried::Name(name), Some(_))) => {
                let chip = &Lies::Chip(name.clone());
                lies == chip || !carry.is_copy && selected.contains(chip) && selected.contains(lies)
            }
            _ => false,
        },
    };
    let tells = move |told: Told<Lies>| {
        Some(match told {
            Told::Viewed(view) => Message::View(view),
            Told::Moved(lies, by) => Message::Edit(moved(shown, selected, &lies, by)),
            Told::Selected(lies) => Message::Selected(lies),
            Told::Resized(key, size) => of(key, &|card| {
                whole(card, ["/ui/w", "/ui/h"], [size.width, size.height])
            }),
            // the card of a group shows what is in it, as it is laid open by its arrow alone
            Told::Pressed(lies) => {
                let card = lies
                    .key()
                    .and_then(on_top);
                match (lies, card.and_then(|(_, card)| card.opens.clone())) {
                    (Lies::Chip(name), _) => Message::Sidebar(sidebar::Message::Toggle(name)),
                    (_, Some(canvas)) => Message::Show(canvas),
                    (lies, None) => of(lies, &|card| card.set("/ui/open", !card.is_open)),
                }
            }
            Told::Wired(wire) => Message::Edit(wired(shown, &wire).unwrap_or_else(nothing)),
            // two cards stack where they are of one kind, which a note is not
            Told::Stacked(lies, on) => {
                let (key, on) = (on_top(lies.key()?)?, on_top(on.key()?)?);
                let is_alike = key.1.kind.is_some() && key.1.kind == on.1.kind;
                is_alike.then_some(Message::Stack(key.0, on.0))?
            }
            Told::Unwired(key, input) => of(key, &|card| card.wire(input, None)),
            // nothing is added to a plugin's group: its menu has the commands of the selected alone
            Told::Menu(at) => {
                let has_menu = shown.list.is_own() || !selected.is_empty();
                has_menu.then_some(Message::Menu(menu::Message::At(at)))?
            }
            Told::Released(over) => {
                let at = carry
                    .is_held()
                    .then_some(over)?
                    .filter(|(_, lies)| {
                        shown.list == List::File
                            && lies
                                .as_ref()
                                .is_none_or(is_bare)
                    })
                    .map(|(at, _)| at);
                Message::Carry(at.map_or(carry::Message::Back, carry::Message::Canvas))
            }
        })
    };
    board(cards.chain(chips), content, tells)
        .id(BOARD)
        .wires(
            shown
                .wires
                .iter()
                .map(wire),
        )
}
