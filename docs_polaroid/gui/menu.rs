//! The menu of the canvas: opened by a right press, it puts what is picked where it was opened.

use iced::Point;
use iced::event::Status;
use iced::keyboard::key::Named;
use polaroid_gui::{Command, Editor, Lies, Message};
use polaroid_iced::theme::light;
use serde_json::json;

use crate::iced_tests::kit::{shot, simulator};
use crate::sidebar::named;
use crate::tags::right;
use crate::{BAR, Result, after, opened, press};

/// Where the menu is opened in these tests, under the cards: a point of the window, and that
/// point among the cards.
const AT: (f32, f32) = (300.0, 420.0 + BAR);
const AMONG: Point = Point::new(300.0, 420.0);

/// The keys that light `select` in the menu: the second category, and the second block of it.
const SELECT: [Named; 4] = [
    Named::ArrowDown,
    Named::ArrowDown,
    Named::ArrowRight,
    Named::ArrowDown,
];

/// Opens the menu `right_of` `AT` in the window of `editor`, and presses each of `keys` in it.
fn picked(
    editor: &mut Editor,
    right_of: f32,
    keys: &[Named],
) -> Result {
    right(editor, (AT.0 + right_of, AT.1))?;
    after(editor, |simulator| {
        for key in keys {
            simulator.tap_key(*key);
        }
        Ok(())
    })?;
    Ok(())
}

/// Returns the id, the block and the place of the last card of `editor`.
fn last(editor: &Editor) -> Option<(&str, &str, Point)> {
    let card = editor
        .shown()
        .cards
        .values()
        .last()?;
    let lies = card
        .bounds
        .position();
    Some((card.id.as_str(), card.block.as_str(), lies))
}

#[test]
fn a_right_press_on_the_background_opens_the_menu_and_a_block_picked_is_added_where_it_was_opened()
-> Result {
    let (mut editor, _) = opened(named())?;
    picked(&mut editor, 0.0, &[&SELECT[..], &[Named::Enter]].concat())?;
    assert_eq!(last(&editor), Some(("select_1", "select", AMONG)));
    let cards = &editor.shown().cards;
    let selected: Vec<_> = editor
        .selected()
        .iter()
        .filter_map(Lies::key)
        .map(|key| {
            cards[&key]
                .id
                .as_str()
        })
        .collect();
    assert_eq!(selected, ["select_1"]);
    // the menu is closed by the pick, so a key is no one's
    picked_nothing(&mut editor)
}

#[test]
fn the_blocks_come_first_so_a_card_that_is_selected_leaves_each_at_its_line() -> Result {
    let (mut editor, _) = opened(named())?;
    let add = [&SELECT[..], &[Named::Enter]].concat();
    picked(&mut editor, 0.0, &add)?;
    assert_eq!(
        editor
            .selected()
            .len(),
        1
    );
    picked(&mut editor, 200.0, &add)?;
    let beside = Point::new(AMONG.x + 200.0, AMONG.y);
    assert_eq!(last(&editor), Some(("select_2", "select", beside)));
    Ok(())
}

#[test]
fn the_menu_offers_each_group_as_a_card_and_as_a_copy_and_each_name_as_a_chip() -> Result {
    let mut file = named();
    file["groups"]["trim"]["nodes"] =
        json!([{ "id": "few", "block": "limit", "ui": { "x": 5, "y": 5 } }]);
    let (mut editor, _) = opened(file)?;
    // from the last list up: the values, the functions, the expressions, the groups
    let groups = [Named::ArrowUp; 4];
    let card = [
        Named::ArrowRight,
        Named::Enter,
    ];
    picked(&mut editor, 0.0, &[&groups[..], &card[..]].concat())?;
    assert_eq!(last(&editor), Some(("trim_1", "trim", AMONG)));
    let copy = [
        Named::ArrowRight,
        Named::ArrowDown,
        Named::Enter,
    ];
    // what was added is selected, and its commands and the clipboard's are the last two lists
    let commands = [Named::ArrowUp; 2];
    // each beside the last, as a card has no menu; the copy of a node takes an id that is free
    let beside = |by: f32| Point::new(AMONG.x + by, AMONG.y);
    picked(
        &mut editor,
        200.0,
        &[
            &commands[..],
            &groups[..],
            &copy[..],
        ]
        .concat(),
    )?;
    assert_eq!(last(&editor), Some(("few_2", "limit", beside(200.0))));
    picked(
        &mut editor,
        -200.0,
        &[
            &commands[..],
            &groups[..1],
            &card[..],
        ]
        .concat(),
    )?;
    let chip = editor.shown().chips["most"]
        .bounds
        .position();
    assert_eq!(chip, beside(-200.0));
    Ok(())
}

#[test]
fn a_command_picked_in_the_menu_is_told_as_its_shortcut_tells_it() -> Result {
    let (mut editor, _) = opened(named())?;
    editor.update(Message::Command(Command::SelectAll));
    right(&mut editor, AT)?;
    let mut window = simulator(editor.view());
    // the list above that of the selected cards, whose first line is Copy while nothing was copied
    for key in [
        Named::ArrowUp,
        Named::ArrowUp,
        Named::ArrowRight,
        Named::Enter,
    ] {
        window.tap_key(key);
    }
    let told: Vec<Message> = window
        .into_messages()
        .collect();
    assert!(told.contains(&Message::Command(Command::Copy)));
    editor.update(Message::Command(Command::Copy));
    picked_nothing(&mut editor)
}

#[test]
fn a_press_beside_the_menu_closes_it_and_the_menu_is_pictured() -> Result {
    let (mut editor, _) = opened(named())?;
    right(&mut editor, AT)?;
    let mut window = simulator(editor.view());
    // the second list of the menu, and the second line of it
    for key in SELECT {
        window.tap_key(key);
    }
    shot(&mut window, &light(), "gui-menu")?;
    drop(window);
    let cards = editor
        .shown()
        .cards
        .len();
    press(&mut editor, &[(AT.0 - 100.0, AT.1 - 100.0)]);
    picked_nothing(&mut editor)?;
    let after = editor
        .shown()
        .cards
        .len();
    assert_eq!(after, cards);
    Ok(())
}

#[test]
fn a_canvas_with_nothing_on_it_says_how_a_block_is_added() -> Result {
    let begins = "Right-click here to add a block.";
    let (mut editor, _) = opened(json!({ "nodes": [] }))?;
    simulator(editor.view()).find(begins)?;
    picked(&mut editor, 0.0, &[&SELECT[..], &[Named::Enter]].concat())?;
    assert_eq!(last(&editor), Some(("select_1", "select", AMONG)));
    assert!(
        simulator(editor.view())
            .find(begins)
            .is_err()
    );
    Ok(())
}

/// Presses Enter in the window of `editor`, which no open menu takes.
fn picked_nothing(editor: &mut Editor) -> Result {
    after(editor, |simulator| {
        assert_eq!(simulator.tap_key(Named::Enter), Status::Ignored);
        Ok(())
    })?;
    Ok(())
}
