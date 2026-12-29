//! A menu: the group under the cursor opens beside it, and the cursor may cross others to it.

use iced::event::Status;
use iced::keyboard::Key;
use iced::keyboard::key::Named;
use iced::mouse::ScrollDelta;
use iced::{Event, Point, mouse};
use iced_test::Simulator;
use polaroid_iced::theme::menu::{EDGE, LINE, MARK, SIDE, TEXT};
use polaroid_iced::theme::{LIGHT, font, light};
use polaroid_iced::{Item, Menu, menu, width_of};

use super::kit::WINDOW;
use super::{Result, is_alike, left, moved, shot, simulator};

/// What a menu tells in these tests.
#[derive(Clone, Debug, PartialEq)]
enum Message {
    Picked(&'static str),
    Closed,
}

/// Returns a menu of three groups at `at`: two sources, three transforms, and a note.
fn offered(at: (f32, f32)) -> Menu<Message> {
    let item = |label: &'static str| Item {
        label: label.to_owned(),
        aside: String::new(),
        message: Message::Picked(label),
    };
    let group = |label: &str, items: &[&'static str]| {
        let items = items
            .iter()
            .copied()
            .map(item);
        (label.to_owned(), items.collect())
    };
    let groups = vec![
        group("Sources", &["scan_csv", "scan_parquet"]),
        group("Transform", &["select", "filter", "sort"]),
        group("Notes", &["note"]),
    ];
    menu(Point::from(at), groups).on_close(Message::Closed)
}

/// Returns the width of the list of the groups.
fn groups() -> f32 {
    width_of("Transform", TEXT, font::SANS) + 2.0 * SIDE + MARK
}

/// Returns the middle of the line at `line` of a list that starts at `top`.
fn middle(
    top: f32,
    line: usize,
) -> f32 {
    top + EDGE + (line as f32 + 0.5) * LINE
}

/// Presses and lets go the left button where the cursor is.
fn press(simulator: &mut Simulator<'_, Message>) -> Vec<Status> {
    simulator.simulate([left(true), left(false)])
}

/// Returns what `simulator` was told.
fn told(simulator: Simulator<'_, Message>) -> Vec<Message> {
    simulator
        .into_messages()
        .collect()
}

#[test]
fn the_group_under_the_cursor_opens_its_items_beside_it_and_a_press_on_one_tells_it() -> Result {
    let mut simulator = simulator(offered((100.0, 100.0)));
    moved(&mut simulator, (110.0, middle(100.0, 1)));
    // the items stand beside the list, the first level with its group
    let beside = 100.0 + groups() + 10.0;
    moved(&mut simulator, (beside, middle(100.0 + LINE, 1)));
    let shot = shot(&mut simulator, &light(), "menu")?;
    let secondary = LIGHT
        .secondary
        .container;
    assert!(is_alike(
        shot.at(102.0 + SIDE / 2.0, middle(100.0, 1)),
        secondary
    ));
    assert!(is_alike(
        shot.at(beside - 6.0, middle(100.0 + LINE, 1)),
        secondary
    ));
    press(&mut simulator);
    assert_eq!(told(simulator), [Message::Picked("filter")]);
    Ok(())
}

#[test]
fn a_cursor_on_its_way_to_the_items_may_cross_other_groups() -> Result {
    let mut simulator = simulator(offered((100.0, 100.0)));
    let beside = 100.0 + groups() + 10.0;
    moved(&mut simulator, (110.0, middle(100.0, 0)));
    // down and to the right, over the line of the next group, towards the items of the first
    moved(&mut simulator, (beside - 30.0, middle(100.0, 1)));
    moved(&mut simulator, (beside, middle(100.0, 1)));
    press(&mut simulator);
    // straight down from a group is on no way to its items
    moved(&mut simulator, (110.0, middle(100.0, 0)));
    moved(&mut simulator, (110.0, middle(100.0, 1)));
    moved(&mut simulator, (beside, middle(100.0 + LINE, 0)));
    press(&mut simulator);
    let picked = ["scan_parquet", "select"].map(Message::Picked);
    assert_eq!(told(simulator), picked);
    Ok(())
}

#[test]
fn a_press_beside_the_lists_closes_the_menu_and_a_right_press_there_is_left_to_what_lies_under()
-> Result {
    let mut simulator = simulator(offered((100.0, 100.0)));
    simulator.point_at(Point::new(600.0, 400.0));
    assert_eq!(press(&mut simulator).first(), Some(&Status::Captured));
    let right = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right));
    assert_eq!(simulator.simulate([right.clone()]), [Status::Ignored]);
    // on a list, a press on no line and a right press are the menu's, and tell nothing
    simulator.point_at(Point::new(110.0, 101.0));
    assert_eq!(press(&mut simulator).first(), Some(&Status::Captured));
    assert_eq!(simulator.simulate([right]), [Status::Captured]);
    assert_eq!(
        told(simulator),
        [
            Message::Closed,
            Message::Closed
        ]
    );
    Ok(())
}

#[test]
fn the_arrow_keys_move_along_the_lists_enter_tells_and_escape_closes() -> Result {
    let mut simulator = simulator(offered((100.0, 100.0)));
    let keys = [
        // to the second group, into its items, to the second of them
        Named::ArrowDown,
        Named::ArrowDown,
        Named::ArrowRight,
        Named::ArrowDown,
        Named::Enter,
        // back, up to the first group, into its items, and up around their end
        Named::ArrowLeft,
        Named::ArrowUp,
        Named::Enter,
        Named::ArrowUp,
        Named::Enter,
        Named::Escape,
    ];
    for key in keys {
        assert_eq!(simulator.tap_key(key), Status::Captured);
    }
    let told = told(simulator);
    let picked = [
        Message::Picked("filter"),
        Message::Picked("scan_parquet"),
        Message::Closed,
    ];
    assert_eq!(told, picked);
    Ok(())
}

#[test]
fn while_a_menu_is_open_every_key_is_its_own() {
    let mut simulator = simulator(offered((100.0, 100.0)));
    let taken = simulator.tap_key(Key::Character("s".into()));
    assert_eq!(taken, Status::Captured);
    assert_eq!(told(simulator), []);
}

#[test]
fn the_lists_are_moved_to_lie_inside_the_room_and_the_items_open_on_the_side_that_has_it() -> Result
{
    let mut simulator = simulator(offered((WINDOW.width - 10.0, WINDOW.height - 10.0)));
    let (left, top) = (
        WINDOW.width - groups(),
        WINDOW.height - 3.0 * LINE - 2.0 * EDGE,
    );
    moved(&mut simulator, (left + 10.0, middle(top, 0)));
    moved(&mut simulator, (left - 10.0, middle(top, 0)));
    press(&mut simulator);
    // the items of the last group would end under the room, and are moved up to end in it
    moved(&mut simulator, (left + 10.0, middle(top, 2)));
    moved(
        &mut simulator,
        (left - 10.0, WINDOW.height - EDGE - LINE / 2.0),
    );
    press(&mut simulator);
    let picked = ["scan_csv", "note"].map(Message::Picked);
    assert_eq!(told(simulator), picked);
    Ok(())
}

#[test]
fn a_list_longer_than_its_room_shows_the_lines_that_fit_and_the_wheel_and_the_keys_move_it()
-> Result {
    let all = "abcdefghijklmnopqrstuvwxyz0123456789";
    let items = (0..all.len()).map(|nth| Item {
        label: all[nth..=nth].to_owned(),
        aside: String::new(),
        message: Message::Picked(&all[nth..=nth]),
    });
    let groups = vec![("All".to_owned(), items.collect())];
    let mut simulator = simulator(menu(Point::new(100.0, 100.0), groups).on_close(Message::Closed));
    // the items fill the room as whole lines, and end where it ends
    let shown = ((WINDOW.height - 2.0 * EDGE) / LINE) as usize;
    let top = WINDOW.height - shown as f32 * LINE - 2.0 * EDGE;
    let beside = 100.0 + width_of("All", TEXT, font::SANS) + 2.0 * SIDE + MARK + 10.0;
    let wheel = |y: f32| {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: ScrollDelta::Lines { x: 0.0, y },
        })
    };
    moved(&mut simulator, (110.0, middle(100.0, 0)));
    moved(&mut simulator, (beside, middle(top, 3)));
    simulator.simulate([wheel(-2.0)]);
    press(&mut simulator);
    // no further than the last line, and a key past it goes around to the first
    simulator.simulate([wheel(-100.0)]);
    moved(&mut simulator, (beside, middle(top, shown - 1)));
    press(&mut simulator);
    simulator.tap_key(Named::ArrowDown);
    simulator.tap_key(Named::Enter);
    moved(&mut simulator, (beside, middle(top, 0)));
    press(&mut simulator);
    assert_eq!(told(simulator), ["f", "9", "a", "a"].map(Message::Picked));
    Ok(())
}

#[test]
fn the_items_are_no_wider_than_the_side_they_open_on_so_the_groups_stay_in_sight() -> Result {
    let long = concat!(
        "a name that is longer than the window is wide, and that goes on and on, ",
        "until no side of any list in any window of this size has the room for it, ",
        "nor would a window that is wider by half have the room for all of it",
    );
    assert!(width_of(long, TEXT, font::SANS) > WINDOW.width);
    let item = |label: &'static str| Item {
        label: label.to_owned(),
        aside: String::new(),
        message: Message::Picked(label),
    };
    let groups = vec![
        ("Long".to_owned(), vec![item(long), item("short")]),
        ("Last".to_owned(), vec![item("note")]),
    ];
    let mut simulator = simulator(menu(Point::new(300.0, 100.0), groups).on_close(Message::Closed));
    moved(&mut simulator, (310.0, middle(100.0, 0)));
    // the items end at the edge of the room, and the second group is not under them
    moved(&mut simulator, (WINDOW.width - 5.0, middle(100.0, 0)));
    press(&mut simulator);
    moved(&mut simulator, (310.0, middle(100.0, 0)));
    moved(&mut simulator, (310.0, middle(100.0, 1)));
    simulator.tap_key(Named::ArrowRight);
    simulator.tap_key(Named::Enter);
    assert_eq!(told(simulator), [long, "note"].map(Message::Picked));
    Ok(())
}
