//! The table under a simulator: how tall it is, its rows asked for, cells selected and copied.

use std::cell::Cell;
use std::fmt::{self, Display, Formatter};
use std::fs;
use std::path::{Path, PathBuf};

use iced::advanced::widget::operation::focusable::focus;
use iced::event::Status;
use iced::keyboard::{self, Key, Modifiers};
use iced::mouse::ScrollDelta;
use iced::widget::container;
use iced::{Event, Point, Widget, mouse, padding};
use iced_test::Simulator;
use iced_test::simulator::press_key;
use polaroid_iced::{Asked, Heading, Table, table, theme};

use super::{Result, drag, focused, frame, is_alike, now, shot, simulator};

/// Returns what heads this many columns.
fn headings(columns: usize) -> Vec<Heading<'static>> {
    ["a", "b", "c", "d", "e"]
        .into_iter()
        .take(columns)
        .map(|name| Heading {
            name,
            kind: "text",
            is_numeric: false,
        })
        .collect()
}

/// Returns a table of this many columns and rows, of which it holds the first `held`: a cell
/// says its row and its column.
fn cells<'a>(
    columns: usize,
    rows: usize,
    held: usize,
) -> Table<'a> {
    table(headings(columns)).rows(rows, 0..held, |row, column| Some(format!("{row}:{column}")))
}

/// Returns the table at the corner of the window, 600 wide: three of its columns start in view.
fn scene<'a>(table: Table<'a>) -> impl Widget<Asked> + use<'a> {
    let height = table
        .tall()
        .min(38.0 + 5.0 * 21.0);
    container(table)
        .width(600)
        .height(height)
}

/// Returns the middle of a cell in view: a column is 200 wide, a row 21 high below a header of
/// 38, right of the numbers of the rows, which are less than 60 wide.
fn cell(
    row: usize,
    column: usize,
) -> (f32, f32) {
    (100.0 + 200.0 * column as f32, 48.0 + 21.0 * row as f32)
}

/// Presses Ctrl+C and returns the rows and columns the table then asks to have copied.
fn copied(simulator: &mut Simulator<'_, Asked>) -> Vec<Asked> {
    let mut press = press_key(Key::Character("c".into()), None);
    if let Event::Keyboard(keyboard::Event::KeyPressed { modifiers, .. }) = &mut press {
        *modifiers = Modifiers::COMMAND;
    }
    simulator.simulate([press]);
    simulator
        .drain()
        .filter(|asked| matches!(asked, Asked::Copy { .. }))
        .collect()
}

/// Turns the wheel this many notches over the first cell, and returns whether the table took it.
fn wheel(
    simulator: &mut Simulator<'_, Asked>,
    notches: f32,
) -> Option<Status> {
    simulator.point_at(Point::from(cell(0, 0)));
    let delta = ScrollDelta::Lines { x: 0.0, y: notches };
    simulator
        .simulate([Event::Mouse(
            mouse::Event::WheelScrolled { delta },
        )])
        .first()
        .copied()
}

/// Presses at a cell in view and returns what the table asks for at that.
fn pressed(
    simulator: &mut Simulator<'_, Asked>,
    at: (f32, f32),
) -> Vec<Asked> {
    drag(simulator, at, &[], true);
    simulator
        .drain()
        .collect()
}

/// Returns an empty folder of this name for the pictures of a test.
fn pictures(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    folder
}

/// Checks whether a table whose one cell is `text` is drawn as the first one was that `folder`
/// was given.
fn is_same(
    folder: &Path,
    text: Option<&'static str>,
) -> Result<bool> {
    let heading = Heading {
        name: "title",
        kind: "str",
        is_numeric: false,
    };
    let said = table(vec![heading]).rows(1, 0..1, move |_, _| text);
    let mut simulator = simulator(scene(said));
    Ok(simulator
        .snapshot(&theme::light())?
        .matches_hash(folder.join("cell"))?)
}

/// A text without an end, which counts how often a part of it is taken.
struct Endless<'a>(&'a Cell<usize>);

impl Display for Endless<'_> {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> fmt::Result {
        self.0.set(0);
        loop {
            self.0
                .set(self.0.get() + 1);
            f.write_str("a long text, ")?;
        }
    }
}

#[test]
fn it_says_how_tall_it_is_with_all_its_rows_in_view() {
    assert_eq!(cells(1, 0, 0).tall(), 38.0 + 21.0);
    assert_eq!(cells(1, 3, 3).tall(), 38.0 + 3.0 * 21.0);
    assert_eq!(cells(1, 40, 40).tall(), 38.0 + 40.0 * 21.0);
    // a table never given rows is its header alone
    assert_eq!(table(Vec::new()).tall(), 38.0);
}

#[test]
fn the_cells_selected_are_asked_to_be_copied_as_their_rows_and_columns() {
    let mut simulator = simulator(scene(cells(3, 40, 40)));
    let square = Asked::Copy {
        rows: 0..2,
        columns: 0..2,
    };
    drag(&mut simulator, cell(0, 0), &[cell(1, 1)], true);
    assert_eq!(copied(&mut simulator), std::slice::from_ref(&square));
    drag(&mut simulator, cell(1, 1), &[cell(0, 0)], true);
    assert_eq!(copied(&mut simulator), [square]);

    let one = Asked::Copy {
        rows: 2..3,
        columns: 1..2,
    };
    drag(&mut simulator, cell(2, 1), &[], true);
    assert_eq!(copied(&mut simulator), [one]);

    // a press beside the table takes Ctrl+C from it
    drag(&mut simulator, (700.0, 400.0), &[], true);
    assert_eq!(copied(&mut simulator), []);
}

#[test]
fn a_table_has_the_focus_from_a_press_on_it_until_a_press_beside_it_or_until_something_else_is_given_the_focus()
 {
    let mut simulator = simulator(scene(cells(3, 40, 40)));
    assert_eq!(focused(&mut simulator), 0);
    drag(&mut simulator, cell(0, 0), &[], true);
    assert_eq!(focused(&mut simulator), 1);
    drag(&mut simulator, (700.0, 400.0), &[], true);
    assert_eq!(focused(&mut simulator), 0);

    drag(&mut simulator, cell(2, 1), &[], true);
    simulator.operate(&mut focus::<()>("another".into()));
    assert_eq!(focused(&mut simulator), 0);
    assert_eq!(copied(&mut simulator), []);
}

#[test]
fn the_wheel_scrolls_three_rows_a_notch_and_sideways_with_shift() {
    let mut simulator = simulator(scene(cells(5, 40, 40)));
    assert_eq!(wheel(&mut simulator, -1.0), Some(Status::Captured));
    assert_eq!(pressed(&mut simulator, cell(0, 0)), [Asked::Row(3)]);

    wheel(&mut simulator, 5.0);
    assert_eq!(pressed(&mut simulator, cell(0, 0)), [Asked::Row(0)]);

    // three notches with Shift are 189 to the right, which puts the second column under the first
    let shift = keyboard::Event::ModifiersChanged(Modifiers::SHIFT);
    simulator.simulate([Event::Keyboard(shift)]);
    wheel(&mut simulator, -3.0);
    drag(&mut simulator, cell(0, 0), &[], true);
    let second = Asked::Copy {
        rows: 0..1,
        columns: 1..2,
    };
    assert_eq!(copied(&mut simulator), [second]);
}

#[test]
fn a_table_that_is_all_in_view_leaves_the_wheel_to_what_it_lies_on() {
    let mut simulator = simulator(scene(cells(2, 3, 3)));
    assert_eq!(wheel(&mut simulator, -1.0), Some(Status::Ignored));
}

#[test]
fn a_press_on_a_cell_asks_for_its_row_and_on_the_header_for_none() {
    let mut simulator = simulator(scene(cells(3, 40, 40)));
    wheel(&mut simulator, -1.0);
    drag(&mut simulator, cell(1, 2), &[cell(2, 2)], true);
    drag(&mut simulator, (100.0, 10.0), &[], true);
    let asked: Vec<_> = simulator
        .drain()
        .collect();
    assert_eq!(asked, [Asked::Row(4)]);
}

#[test]
fn a_dimmed_table_still_scrolls_and_asks_for_a_pressed_row() {
    let mut simulator = simulator(scene(cells(3, 40, 40).dimmed(true)));
    assert_eq!(wheel(&mut simulator, -1.0), Some(Status::Captured));
    assert_eq!(pressed(&mut simulator, cell(1, 2)), [Asked::Row(4)]);
}

#[test]
fn the_rows_in_view_that_it_does_not_hold_are_asked_for_once() {
    // five rows and a part of the sixth are in view, of the ten it holds
    let mut simulator = simulator(scene(cells(3, 40, 10)));
    let drawn = |simulator: &mut Simulator<'_, Asked>| -> Vec<Asked> {
        simulator.simulate([frame(now())]);
        simulator
            .drain()
            .collect()
    };
    assert_eq!(drawn(&mut simulator), []);

    // two notches down, rows six to eleven are in view: asked for at the next frame, then no more
    wheel(&mut simulator, -2.0);
    assert_eq!(drawn(&mut simulator), [Asked::Rows(6..12)]);
    assert_eq!(drawn(&mut simulator), []);

    wheel(&mut simulator, 5.0);
    assert_eq!(drawn(&mut simulator), []);
    wheel(&mut simulator, -2.0);
    assert_eq!(drawn(&mut simulator), [Asked::Rows(6..12)]);
}

#[test]
fn a_table_of_the_same_key_stays_where_it_is_scrolled_to_when_its_rows_change() {
    let mut simulator = simulator(scene(cells(2, 40, 40).key("one")));
    wheel(&mut simulator, -1.0);
    assert_eq!(pressed(&mut simulator, cell(4, 0)), [Asked::Row(7)]);

    let mut simulator = simulator.rebuild(scene(cells(2, 30, 30).key("one")));
    assert_eq!(copied(&mut simulator).len(), 1);
    assert_eq!(pressed(&mut simulator, cell(4, 0)), [Asked::Row(7)]);

    // of six rows the last five are as far down as it goes, and the row selected is gone
    let mut simulator = simulator.rebuild(scene(cells(2, 6, 6).key("one")));
    assert_eq!(copied(&mut simulator), []);
    assert_eq!(pressed(&mut simulator, cell(0, 0)), [Asked::Row(1)]);

    // two notches down, rows seven to twelve are in view, and it holds ten
    let mut simulator = simulator.rebuild(scene(cells(4, 40, 10).key("one")));
    wheel(&mut simulator, -2.0);
    let asked = [
        Asked::Row(7),
        Asked::Rows(7..13),
    ];
    assert_eq!(pressed(&mut simulator, cell(0, 0)), asked);

    // the wheel over it while its rows are away leaves it at its row
    let bare = container(table(headings(4)).key("one"))
        .width(400)
        .height(143);
    let mut simulator = simulator.rebuild(bare);
    assert_eq!(wheel(&mut simulator, 1.0), Some(Status::Captured));

    // of another count of rows they are asked for once more
    let mut simulator = simulator.rebuild(scene(cells(4, 41, 10).key("one")));
    assert_eq!(pressed(&mut simulator, cell(0, 0)), asked);
    assert_eq!(pressed(&mut simulator, cell(0, 0)), [Asked::Row(7)]);
}

#[test]
fn a_table_of_another_key_starts_unscrolled_with_nothing_selected() {
    let mut simulator = simulator(scene(cells(3, 40, 40).key("one")));
    wheel(&mut simulator, -1.0);
    assert_eq!(pressed(&mut simulator, cell(0, 0)), [Asked::Row(3)]);

    // the same table built again is where it was
    let mut simulator = simulator.rebuild(scene(cells(3, 40, 40).key("one")));
    assert_eq!(copied(&mut simulator).len(), 1);
    assert_eq!(pressed(&mut simulator, cell(0, 0)), [Asked::Row(3)]);

    let mut simulator = simulator.rebuild(scene(cells(3, 40, 40).key("other")));
    assert_eq!(copied(&mut simulator), []);
    assert_eq!(pressed(&mut simulator, cell(0, 0)), [Asked::Row(0)]);
}

#[test]
fn a_cell_of_several_lines_is_drawn_on_one() -> Result {
    let folder = pictures("iced-table-lines");
    // the first is kept, and the second is the same picture
    assert!(is_same(&folder, Some("one two"))? && is_same(&folder, Some("one\ntwo"))?);
    Ok(())
}

#[test]
fn a_time_to_its_second_and_a_number_of_19_digits_are_read_whole() -> Result {
    let folder = pictures("iced-table-whole");
    // where the end of a text is in view, one more character makes another picture
    let is_whole = |text: &'static str, longer| -> Result<bool> {
        let folder = folder.join(
            text.len()
                .to_string(),
        );
        assert!(is_same(&folder, Some(text))?);
        Ok(!is_same(&folder, Some(longer))?)
    };
    assert!(is_whole("2024-02-29 23:59:59", "2024-02-29 23:59:590")?);
    assert!(is_whole("-9223372036854775808", "-92233720368547758080")?);
    let millionth = [
        "2024-02-29 23:59:59.123456",
        "2024-02-29 23:59:59.1234560",
    ];
    assert!(is_whole(millionth[0], millionth[1])?);
    // a time to its ninth decimal is cut
    let billionth = [
        "2024-02-29 23:59:59.123456789",
        "2024-02-29 23:59:59.1234567890",
    ];
    assert!(!is_whole(billionth[0], billionth[1])?);
    Ok(())
}

#[test]
fn a_null_is_told_from_an_empty_text_and_from_the_word() -> Result {
    let folder = pictures("iced-table-null");
    assert!(is_same(&folder, None)?);
    assert!(!is_same(&folder, Some(""))? && !is_same(&folder, Some("null"))?);
    Ok(())
}

#[test]
fn no_more_of_a_cell_is_read_than_its_column_can_show() {
    let taken = Cell::new(0);
    let heading = Heading {
        name: "title",
        kind: "str",
        is_numeric: false,
    };
    let endless = table(vec![heading]).rows(1, 0..1, |_, _| Some(Endless(&taken)));
    simulator(scene(endless)).draw(&theme::light());
    // enough to fill the column, and no more than a line
    assert!((4..100).contains(&taken.get()), "{}", taken.get());
}

/// Returns whether the number of a row is drawn in a table that lies `left` from the edge of the
/// window: as the kind of the column is, which is written as the number is.
fn is_numbered(left: f32) -> Result<bool> {
    let heading = Heading {
        name: "",
        kind: "0",
        is_numeric: true,
    };
    let one = table(vec![heading]).rows(1, 0..1, |_, _| Some("7"));
    let lies = container(scene(one)).padding(padding::left(left));
    let name = format!("table-numbers-{left}");
    let shot = shot(&mut simulator(lies), &theme::light(), &name)?;
    // each point left of the first row, and the one a column to the right and a row higher
    let right = cell(0, 1).0 - cell(0, 0).0;
    let points = (0..60_u16).flat_map(|x| (38..58_u16).map(move |y| (f32::from(x), f32::from(y))));
    let pairs: Vec<_> = points
        .map(|(x, y)| (shot.at(left + x, y), shot.at(left + x + right, y - 21.0)))
        .collect();
    let (blank, _) = pairs[0];
    let is_drawn = pairs
        .iter()
        .any(|(number, _)| !is_alike(*number, blank));
    Ok(is_drawn
        && pairs
            .iter()
            .all(|(number, kind)| is_alike(*number, *kind)))
}

#[test]
fn the_rows_are_numbered_from_0() -> Result {
    assert!(is_numbered(0.0)?);
    Ok(())
}

#[test]
fn no_number_of_a_row_is_cut_wherever_the_table_lies() -> Result {
    // at each of them the sum of a width and the place is not exact
    for left in [8.4, 40.5, 100.0, 239.35] {
        assert!(is_numbered(left)?, "{left}");
    }
    Ok(())
}
