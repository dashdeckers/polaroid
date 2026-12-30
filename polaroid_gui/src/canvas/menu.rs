//! The menu of the canvas: the blocks by category, the groups and the names, each of which is
//! put where the menu was opened.

use iced::Point;
use polaroid_core::{Document, Name};
use polaroid_edit::{Around, Carried, Edit, List, Onto, Place, Root, added, copied_in, dropped};
use polaroid_iced::{Item, Menu, menu};
use polaroid_work::Known;
use serde_json::json;

use crate::catalog::{CATEGORIES, OTHER, PORTS, category, is_sheet};
use crate::{Command, sidebar};

/// What a line of the menu stands for.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    /// A node of this block, or a card of the group of this name.
    Block(String),
    /// The nodes of this group, as a copy that follows no later edit of the group.
    Copy(Name),
    /// The chip of this expression or value.
    Chip(Name),
    /// A command of the selected cards.
    Command(Command),
}

/// The commands that the menu lists last, each where it can be done: of the clipboard, and
/// of the selected cards.
const COMMANDS: [(&str, [Command; 3]); 2] = [
    (
        "Clipboard",
        [
            Command::Paste,
            Command::Copy,
            Command::Cut,
        ],
    ),
    (
        "Selection",
        [
            Command::Delete,
            Command::Group,
            Command::Ungroup,
        ],
    ),
];

/// What happens to the menu.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// A right press asked for it, at this point among the cards.
    At(Point),
    Pick(Pick),
}

/// Returns the menu at `at` of the window: the blocks that are `known` by category, the groups,
/// each as a card and as a copy, the expressions and values of `document` as the sidebar lists
/// them, and the commands it `takes` now. Among the nodes of a group, which `list` says, its
/// ends are offered with the groups, and no chip, as the chips lie beside the file's.
/// Among those of a plugin's group nothing is added, so the commands stand alone.
pub fn view(
    at: Point,
    document: &Document,
    known: Option<&Known>,
    takes: impl Fn(Command) -> bool,
    list: &List,
) -> Menu<crate::Message> {
    let is_file = *list == List::File;
    let item = |label: String, pick: Pick| Item {
        label,
        aside: String::new(),
        message: crate::Message::Menu(Message::Pick(pick)),
    };
    let block = |name: &str| item(name.to_owned(), Pick::Block(name.to_owned()));
    let offered = || {
        known
            .into_iter()
            .flat_map(|known| known.blocks.keys())
            .map(String::as_str)
    };
    let categories = CATEGORIES
        .iter()
        .map(|(category, blocks)| {
            let known = blocks
                .iter()
                .filter(|block| offered().any(|offered| offered == **block));
            (
                *category,
                known
                    .map(|name| block(name))
                    .collect(),
            )
        });
    // what the catalog has no line for, as a plugin's block: but the ends of a group
    let other = offered()
        .filter(|name| category(name) == OTHER && !PORTS.contains(name))
        .map(block);
    let ends = PORTS
        .into_iter()
        .filter(|_| !is_file)
        .map(block);
    let groups = sidebar::List::Groups
        .shown(document)
        .into_iter()
        .map(Name::as_str)
        .chain(
            known
                .into_iter()
                .flat_map(|known| known.groups.keys())
                .map(String::as_str),
        )
        .flat_map(|name| {
            [
                block(name),
                item(format!("{name} as a copy"), Pick::Copy(name.into())),
            ]
        });
    let chips = |list: sidebar::List| {
        let names = list.shown(document);
        (
            list.title(),
            names
                .into_iter()
                .filter(|_| is_file)
                .map(|name| item(name.to_string(), Pick::Chip(name.clone())))
                .collect(),
        )
    };
    let command = |command: Command| Item {
        label: command
            .name()
            .to_owned(),
        aside: command
            .key()
            .to_owned(),
        message: crate::Message::Menu(Message::Pick(Pick::Command(command))),
    };
    let commands = COMMANDS.map(|(label, commands)| {
        let taken = commands
            .into_iter()
            .filter(|command| takes(*command));
        (
            label,
            taken
                .map(command)
                .collect(),
        )
    });
    let lists = categories
        .chain([
            (OTHER, other.collect()),
            (
                sidebar::List::Groups.title(),
                ends.chain(groups)
                    .collect(),
            ),
            chips(sidebar::List::Expressions),
            chips(sidebar::List::Functions),
            chips(sidebar::List::Values),
        ])
        .filter(|_| list.is_own())
        .chain(commands)
        .filter(|(_, items): &(_, Vec<_>)| !items.is_empty())
        .map(|(label, items)| (label.to_owned(), items));
    menu(at, lists.collect()).on_close(crate::Message::Back)
}

/// Returns the edit that puts what `pick` stands for at `at` among the cards of `list`.
pub fn picked(
    pick: &Pick,
    at: Point,
    document: &Document,
    around: &Around,
    list: &List,
) -> Option<Edit> {
    let at = (at.x.round() as i64, at.y.round() as i64);
    match pick {
        Pick::Command(_) => None,
        // a note is added to be written, and a block of a pipeline to be wired
        Pick::Block(block) if is_sheet(block) => {
            let open = Place {
                root: Root::Node(list.end(document)),
                at: "/ui/open".into(),
            };
            Some(Edit::All(vec![
                added(document, list, block, at),
                Edit::Put(open, Some(json!(true))),
            ]))
        }
        Pick::Block(block) => Some(added(document, list, block, at)),
        Pick::Copy(name) => Some(copied_in(document, list, name, at)),
        Pick::Chip(name) => {
            let (carried, onto) = (Carried::Name(name.clone()), Onto::Canvas(list.clone(), at));
            dropped(document, around, &carried, &onto, false)
        }
    }
}
