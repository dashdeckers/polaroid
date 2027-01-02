//! Fields: one to type in and one to pick from, each drawn as its value stands.

use iced::advanced::widget::operation::focusable::focus;
use iced::event::Status;
use iced::keyboard::key::Named;
use iced::keyboard::{self, Key, Modifiers};
use iced::mouse::ScrollDelta;
use iced::widget::{column, container, row, space, text};
use iced::{Element, Event, Fill, Point, Rectangle, Size, Vector, Widget};
use polaroid_iced::theme::field::{CODE, Tone};
use polaroid_iced::theme::{LIGHT, font, light, size, spacing};
use polaroid_iced::{
    View,
    board,
    card,
    either,
    field,
    fitted,
    nearest,
    pick,
    typed_pick,
    width_of,
    word,
};

use super::kit::{Shot, WINDOW};
use super::{Result, drag, focused, is_alike, pressed, shot, simulator, step_back};

/// The height of a line of fields in a picture.
const LINE: f32 = 40.0;

/// What a field tells in these tests.
#[derive(Clone, Debug, PartialEq)]
enum Message {
    Typed(String),
    Left,
    Picked(&'static str),
}

/// What a pick that is typed in offers in these tests.
const OFFERED: [&str; 3] = [
    "alias",
    "str.len_chars",
    "str.to_uppercase",
];

#[test]
fn a_field_tells_what_is_typed_into_it_and_that_it_is_left_when_it_loses_the_focus() -> Result {
    let typed = field("id", "sound", Tone::Given)
        .on_input(Message::Typed)
        .on_leave(Message::Left);
    let other = field("other", "", Tone::Given).on_input(Message::Typed);
    let mut simulator = simulator(column![typed, other]);
    simulator.click("sound")?;
    simulator.typewrite("x");
    // a press on what is not the field takes the focus from it
    simulator.click("other")?;
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    let [
        Message::Typed(typed),
        Message::Left,
    ] = told.as_slice()
    else {
        return Err(format!("the field told {told:?}").into());
    };
    assert_eq!(
        (
            typed.len(),
            typed
                .replace('x', "")
                .as_str()
        ),
        (6, "sound")
    );
    Ok(())
}

#[test]
fn a_field_that_never_had_the_focus_is_not_left() -> Result {
    let typed = field("id", "sound", Tone::Given)
        .on_input(Message::Typed)
        .on_leave(Message::Left);
    let other = field("other", "", Tone::Given).on_input(Message::Typed);
    let mut simulator = simulator(column![typed, other]);
    simulator.click("other")?;
    assert_eq!(
        simulator
            .into_messages()
            .count(),
        0
    );
    Ok(())
}

#[test]
fn a_field_whose_text_is_replaced_is_a_new_one_with_the_focus_it_had_and_the_caret_at_the_end()
-> Result {
    let shown = |text| field("id", text, Tone::Given).on_input(Message::Typed);
    // neither a step back nor a key over what was selected leads into the text before
    let rubbed_out = pressed(Named::Backspace, Modifiers::empty());
    for (press, then) in [
        (step_back(), "ab"),
        (rubbed_out, "b"),
    ] {
        let mut simulator = simulator(shown(""));
        simulator.click("id")?;
        simulator.typewrite("sound");
        simulator.simulate([pressed(
            Named::Home,
            Modifiers::SHIFT,
        )]);
        simulator
            .drain()
            .for_each(drop);
        let mut simulator = simulator
            .rebuild(shown("sound"))
            .rebuild(shown("a"));
        assert_eq!(focused(&mut simulator), 1);
        simulator.simulate([press]);
        simulator.typewrite("b");
        let told = simulator
            .into_messages()
            .last();
        assert_eq!(told, Some(Message::Typed(then.to_owned())));
    }
    Ok(())
}

#[test]
fn a_step_back_in_a_field_lets_go_what_is_selected() -> Result {
    let typed = field("id", "", Tone::Given).on_input(Message::Typed);
    let mut simulator = simulator(typed);
    simulator.click("id")?;
    simulator.typewrite("abc");
    simulator.simulate([
        pressed(Named::ArrowLeft, Modifiers::SHIFT),
        step_back(),
    ]);
    simulator.typewrite("d");
    let told = simulator
        .into_messages()
        .last();
    assert_eq!(told, Some(Message::Typed("abd".to_owned())));
    Ok(())
}

#[test]
fn a_step_back_with_shift_held_is_one_forward() -> Result {
    let typed = field("id", "", Tone::Given).on_input(Message::Typed);
    let mut simulator = simulator(typed);
    simulator.click("id")?;
    simulator.typewrite("ab");
    let forward = pressed(
        Key::Character("z".into()),
        Modifiers::COMMAND | Modifiers::SHIFT,
    );
    simulator.simulate([step_back(), forward]);
    simulator.typewrite("c");
    let told = simulator
        .into_messages()
        .last();
    assert_eq!(told, Some(Message::Typed("abc".to_owned())));
    Ok(())
}

#[test]
fn a_field_that_tells_when_it_is_left_leaves_the_keys_of_a_step_to_others_and_one_that_tells_nothing_has_steps_of_its_own()
-> Result {
    let typed = || field("id", "", Tone::Given).on_input(Message::Typed);
    for (typed, status) in [
        (typed().on_leave(Message::Left), Status::Ignored),
        (typed(), Status::Captured),
    ] {
        let mut simulator = simulator(typed);
        simulator.click("id")?;
        simulator.typewrite("ab");
        assert_eq!(simulator.simulate([step_back()]), [status]);
    }
    Ok(())
}

#[test]
fn enter_with_the_command_key_is_left_by_a_field_and_by_a_pick_of_code() -> Result {
    let typed = field("id", "", Tone::Given)
        .on_input(Message::Typed)
        .on_submit(Message::Left);
    let picked = typed_pick("+", None, &OFFERED[..], Message::Picked);
    let mut simulator = simulator(column![typed, picked]);
    for place in ["id", "+"] {
        simulator.click(place)?;
        let enter = pressed(Named::Enter, Modifiers::COMMAND);
        assert_eq!(simulator.simulate([enter]), [Status::Ignored]);
        assert_eq!(focused(&mut simulator), 1);
    }
    assert_eq!(
        simulator
            .into_messages()
            .count(),
        0
    );
    Ok(())
}

#[test]
fn a_key_with_the_command_key_types_nothing_in_a_field_or_a_pick_unless_alt_is_held_as_well()
-> Result {
    // the window sends the point with its text, whatever is held with it
    let point = |held: Modifiers| {
        let mut press = pressed(Key::Character(".".into()), held);
        if let Event::Keyboard(keyboard::Event::KeyPressed { text, .. }) = &mut press {
            *text = Some(".".into());
        }
        press
    };
    let typed = field("id", "", Tone::Given).on_input(Message::Typed);
    let picked = typed_pick("+", None, &OFFERED[..], Message::Picked);
    let mut simulator = simulator(column![typed, picked]);
    for place in ["id", "+"] {
        simulator.click(place)?;
        let shortcut = point(Modifiers::COMMAND);
        assert_eq!(simulator.simulate([shortcut]), [Status::Ignored]);
        // it reads what it reads with nothing typed, and has the focus
        simulator.find(place)?;
        assert_eq!(focused(&mut simulator), 1);
        let character = point(Modifiers::COMMAND | Modifiers::ALT);
        assert_eq!(simulator.simulate([character]), [Status::Captured]);
        simulator.find(".")?;
    }
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Message::Typed(".".to_owned())]);
    Ok(())
}

#[test]
fn a_pick_shows_its_placeholder_until_it_holds_one_of_what_it_offers_and_tells_a_pick() -> Result {
    let offered = vec!["first", "second"];
    let mut simulator = simulator(pick("none", None, offered, Tone::Given, Message::Picked));
    simulator.click("none")?;
    simulator.click("second")?;
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Message::Picked("second")]);
    Ok(())
}

#[test]
fn a_pick_opens_the_list_that_a_pick_of_code_has() -> Result {
    let names = [
        "utils.split_1/train",
        "utils.split_1/test",
    ];
    // at the right end of the window, high in it and low
    for (above, is_under) in [(0.0, true), (570.0, false)] {
        let pick = pick(
            "unwired",
            None,
            names.to_vec(),
            Tone::Refused,
            Message::Picked,
        );
        let line = container(pick).align_right(Fill);
        let mut simulator = simulator(column![space().height(above), line]);
        let pick = simulator
            .click("unwired")?
            .bounds();
        for name in names {
            let line = simulator
                .find(name)?
                .bounds();
            assert!(line.width >= width_of(name, size::TEXT, font::MONO));
            assert!(line.x + line.width <= WINDOW.width);
            assert_eq!(line.y > pick.y, is_under);
        }
        simulator.typewrite("test");
        assert!(
            simulator
                .find(names[0])
                .is_err()
        );
        simulator.tap_key(Named::Enter);
        let told = simulator
            .into_messages()
            .last();
        assert_eq!(told, Some(Message::Picked(names[1])));
    }
    Ok(())
}

#[test]
fn a_field_is_outlined_as_its_value_stands_and_a_default_is_written_quietly() -> Result {
    let tones = [
        Tone::Given,
        Tone::Default,
        Tone::Unsaved,
        Tone::Refused,
    ];
    let line = |tone| {
        let typed = container(field::<Message>("", "written", tone)).width(120);
        let offered = vec!["written"];
        row![
            typed,
            pick("", Some("written"), offered, tone, Message::Picked)
        ]
        .height(LINE)
        .boxed()
    };
    let mut simulator = simulator(column(tones.map(line)));
    let shot = shot(&mut simulator, &light(), "fields")?;
    // a point on the left outline of the field of each line
    let outline = |nth: f32| shot.at(0.5, nth * LINE + 12.0);
    assert!(is_alike(outline(0.0), LIGHT.outline_variant));
    assert!(is_alike(outline(1.0), LIGHT.outline_variant));
    assert!(is_alike(outline(2.0), LIGHT.warning.color));
    assert!(is_alike(outline(3.0), LIGHT.error.color));
    Ok(())
}

#[test]
fn a_field_and_a_pick_of_code_are_as_wide_as_what_they_show() -> Result {
    let wide = |shown: &'static str| -> Result<f32> {
        let line = row![
            fitted("value", shown, Tone::Given).on_input(Message::Typed),
            typed_pick(
                "method",
                Some(&shown),
                vec![shown, "a_far_longer_one"],
                Message::Picked
            )
        ];
        let mut simulator = simulator(line);
        let field = simulator
            .find(shown)?
            .bounds();
        Ok(field.width)
    };
    assert!(wide("n")? < wide("many")?);
    // a pick is as wide as what it shows, whatever else it offers; a field has room for the caret
    let line = row![typed_pick(
        "method",
        Some(&"many"),
        vec!["a_far_longer_one"],
        Message::Picked
    )];
    let mut simulator = simulator(line);
    let pick = simulator
        .find("many")?
        .bounds();
    assert_eq!(pick.width + CODE.x() + spacing::XS, wide("many")?);
    Ok(())
}

#[test]
fn what_a_field_of_code_shows_stands_in_its_middle() -> Result {
    let mut simulator = simulator(row![fitted::<Message>(
        "value",
        "0",
        Tone::Given
    )]);
    let field = simulator
        .find("0")?
        .bounds();
    let drawn = shot(&mut simulator, &light(), "field-middle")?;
    // the nought is looked for on the line through the middle of the field, inside its outline
    let ground = drawn.at(400.0, 300.0);
    let is_inked = |x: &f32| !is_alike(drawn.at(*x, field.center_y()), ground);
    let across = || (4..2 * field.width as usize - 4).map(|half| field.x + half as f32 / 2.0);
    let first = across()
        .find(is_inked)
        .ok_or("the field shows nothing")?;
    let last = across()
        .rev()
        .find(is_inked)
        .ok_or("the field shows nothing")?;
    let (before, after) = (first - field.x, field.x + field.width - last);
    assert!((before - after).abs() < 1.0);
    Ok(())
}

#[test]
fn a_field_of_code_shows_all_of_what_is_typed_into_it() -> Result {
    let shown = |held: &str, is_free: bool| {
        let line = row![fitted("value", held, Tone::Given).on_input(Message::Typed)];
        match is_free {
            // the first of the two is laid out where nothing holds it in
            true => either(line, text("other")).boxed(),
            false => line.boxed(),
        }
    };
    // also a text that reads from the right
    for (first, whole, is_free) in [
        ("0", "000", false),
        ("0", "000", true),
        ("א", "אאא", false),
        ("א", "אאא", true),
    ] {
        let mut typed = simulator(shown(first, is_free));
        typed.click(first)?;
        typed.tap_key(Named::End);
        typed.typewrite(&whole[first.len()..]);
        // the window shows what the field told, and Escape takes the caret out of the picture
        let mut typed = typed.rebuild(shown(whole, is_free));
        typed.tap_key(Named::Escape);
        let mut given = simulator(shown(whole, is_free));
        let field = given
            .find(whole)?
            .bounds();
        assert_eq!(
            typed
                .find(whole)?
                .bounds(),
            field
        );
        let (typed, given) = (
            shot(&mut typed, &light(), "field-typed")?,
            shot(&mut given, &light(), "field-given")?,
        );
        // the line through the middle of the field, inside its outline, half a point at a time
        let across = || {
            (4..2 * field.width as usize - 4)
                .map(|half| (field.x + half as f32 / 2.0, field.center_y()))
        };
        assert!(across().all(|(x, y)| is_alike(typed.at(x, y), given.at(x, y))));
        let ground = given.at(400.0, 300.0);
        assert!(across().any(|(x, y)| !is_alike(given.at(x, y), ground)));
    }
    Ok(())
}

/// Returns a field of code or a pick that holds `held`, on a line of 120 points.
fn cut(
    held: &'static str,
    is_pick: bool,
) -> Element<'static, Message> {
    let value = match is_pick {
        true => typed_pick("", Some(&held), vec![held], |_| Message::Left).boxed(),
        false => fitted("", held, Tone::Given)
            .on_input(Message::Typed)
            .boxed(),
    };
    column![
        container(value).width(120),
        text("beside")
    ]
    .boxed()
}

/// Checks whether two pictures are the same on the line through the middle of what lies at `value`.
fn reads_alike(
    one: &Shot,
    other: &Shot,
    value: Rectangle,
) -> bool {
    (4..2 * value.width as usize - 4)
        .map(|half| (value.x + half as f32 / 2.0, value.center_y()))
        .all(|(x, y)| is_alike(one.at(x, y), other.at(x, y)))
}

#[test]
fn a_value_of_code_that_its_line_has_no_room_for_reads_its_two_ends() -> Result {
    let (held, other) = (
        "the_left_mmmmmmmmmmmm_the_right",
        "the_left_wwwwwwwwwwwwwwwww_the_right",
    );
    for is_pick in [false, true] {
        let drawn = |held: &'static str| -> Result<(Shot, Rectangle)> {
            let mut simulator = simulator(cut(held, is_pick));
            let value = simulator
                .find(held)?
                .bounds();
            Ok((shot(&mut simulator, &light(), "field-cut")?, value))
        };
        let ((one, value), (two, _)) = (drawn(held)?, drawn(other)?);
        assert_eq!(value.width, 120.0);
        // what differs in the middle alone reads the same, and what ends otherwise does not
        assert!(reads_alike(&one, &two, value));
        let (ends_otherwise, _) = drawn("the_left_mmmmmmmmmmmm_the_light")?;
        assert!(!reads_alike(&one, &ends_otherwise, value));
        // the blank of the letters that are left out is the same on both sides
        let well = one.at(value.x + 4.0, value.y + 5.0);
        let inked = |x: f32| {
            (10..2 * value.height as usize - 10)
                .any(|half| !is_alike(one.at(x, value.y + half as f32 / 2.0), well))
        };
        let blank = |at: &dyn Fn(f32) -> f32| {
            (6..)
                .map(|half| half as f32 / 2.0)
                .find(|&half| inked(at(half)))
        };
        let (left, right) = (
            blank(&|half| value.x + half),
            blank(&|half| value.x + value.width - half),
        );
        let (Some(left), Some(right)) = (left, right) else {
            panic!("the value is drawn");
        };
        assert!(
            (left - right).abs() <= 2.0,
            "{left} on the left, {right} on the right"
        );
    }
    Ok(())
}

#[test]
fn a_value_that_its_floor_makes_wider_than_its_share_is_typed_in_over_all_its_width() -> Result {
    let held = "a_name_that_is_far_longer_than_half_of_its_line";
    let line = row![
        fitted("", held, Tone::Given).on_input(Message::Typed),
        fitted("", "a_shorter_one_of_two", Tone::Given).on_input(Message::Typed),
    ];
    let mut simulator = simulator(container(either(line, text("laid out"))).width(430));
    simulator.click(held)?;
    simulator.tap_key(Named::End);
    let field = simulator
        .find(held)?
        .bounds();
    assert!(field.width > 430.0 / 2.0);
    // the letters in sight before the caret at the end fill the field
    let first = (field.x + 2.0 * CODE.left, field.center_y());
    drag(&mut simulator, first, &[], true);
    simulator.typewrite("x");
    let told = simulator
        .into_messages()
        .last();
    let Some(Message::Typed(typed)) = told else {
        panic!("the field tells what is typed");
    };
    let seen = typed
        .rsplit('x')
        .next()
        .map_or(0, str::len) as f32;
    let letter = width_of("m", size::TEXT, font::MONO);
    assert!(
        seen * letter > field.width - 3.0 * letter,
        "{seen} letters are in sight"
    );
    Ok(())
}

#[test]
fn a_cut_value_has_all_of_the_line_that_a_short_one_and_a_plus_after_it_leave() -> Result {
    let (held, short) = ("a_name_that_is_far_longer_than_its_line", "a_short_one");
    let plus = typed_pick("+", None::<&&str>, vec!["many"], Message::Picked);
    let line = row![
        fitted("", held, Tone::Given).on_input(Message::Typed),
        fitted("", short, Tone::Given).on_input(Message::Typed),
        plus
    ];
    let mut simulator = simulator(container(line).width(240));
    let mut wide = |shown: &str| -> Result<f32> {
        Ok(simulator
            .find(shown)?
            .bounds()
            .width)
    };
    let (value, short_one, plus) = (wide(held)?, wide(short)?, wide("+")?);
    assert_eq!(
        short_one,
        width_of(short, size::TEXT, font::MONO) + CODE.x() + spacing::XS
    );
    assert_eq!(value + short_one + plus, 240.0);
    Ok(())
}

#[test]
fn a_field_of_code_that_is_typed_in_is_no_wider_than_its_line_and_follows_its_caret() -> Result {
    let held = "a_name_that_is_far_longer_than_its_line";
    let mut simulator = simulator(cut(held, false));
    simulator.click(held)?;
    simulator.tap_key(Named::End);
    let field = simulator
        .find(held)?
        .bounds();
    assert_eq!(field.width, 120.0);
    // with the caret at the end, the first letter in sight is one of the last
    let first = (field.x + 2.0 * CODE.left, field.center_y());
    drag(&mut simulator, first, &[], true);
    simulator.typewrite("x");
    let told = simulator
        .into_messages()
        .last();
    let Some(Message::Typed(typed)) = told else {
        panic!("the field tells what is typed");
    };
    assert!(typed.find('x') > Some(20));
    Ok(())
}

#[test]
fn a_press_after_the_dots_of_a_cut_value_puts_the_caret_at_its_end() -> Result {
    let held = "a_name_that_is_far_longer_than_its_line";
    for (part, is_last) in [(0.9, true), (0.1, false)] {
        let mut simulator = simulator(cut(held, false));
        let field = simulator
            .find(held)?
            .bounds();
        let pressed = (field.x + part * field.width, field.center_y());
        drag(&mut simulator, pressed, &[], true);
        simulator.typewrite("x");
        let told = simulator
            .into_messages()
            .last();
        let Some(Message::Typed(typed)) = told else {
            panic!("the field tells what is typed");
        };
        assert_eq!(typed.ends_with('x'), is_last);
        // before the dots it is where the press was
        assert!(is_last || typed.find('x') < Some(4));
    }
    Ok(())
}

#[test]
fn a_pick_of_code_has_no_room_at_its_sides_and_its_outline_lies_about_it_and_is_pressed_as_it_is()
-> Result {
    let pick = typed_pick("", Some(&"many"), vec!["many"], Message::Picked);
    let mut simulator = simulator(container(pick).padding(20));
    let pick = simulator
        .find("many")?
        .bounds();
    assert_eq!(pick.width, width_of("many", size::TEXT, font::MONO));
    simulator.point_at(pick.center());
    let drawn = shot(&mut simulator, &light(), "field-pick-outline")?;
    // a point on the left of the outline, which lies before the pick
    let outline = (pick.x - CODE.left + 0.5, pick.center_y());
    assert!(is_alike(drawn.at(outline.0, outline.1), LIGHT.outline));
    drag(&mut simulator, outline, &[], true);
    assert_eq!(focused(&mut simulator), 1);
    Ok(())
}

#[test]
fn a_pick_of_code_is_never_cut_short() -> Result {
    const LETTERS: usize = 12;
    const TALL: f32 = 100.0;
    let label = "l".repeat(LETTERS);
    let corner = Point::new(100.0, 100.0);
    let cards = [card(
        0,
        Rectangle::new(corner, Size::new(300.0, TALL)),
    )];
    let scene = board(
        cards,
        |_| {
            let pick = typed_pick("", Some(&label), vec![label.clone()], |_| {
                Message::Picked("")
            });
            container(pick)
                .center_y(Fill)
                .boxed()
        },
        |_| None,
    )
    .view(Some(View::default()));
    let mut simulator = simulator(scene);
    // the wheel zooms about a point off the card, so that the pick is not outlined
    let held = Point::new(90.0, 90.0);
    simulator.point_at(held);
    let pitch = width_of("l", size::TEXT, font::MONO);
    for turn in 1..=20 {
        simulator.scroll(ScrollDelta::Lines { x: 0.0, y: 0.1 });
        let zoom = 1.1_f32.powf(0.1 * turn as f32);
        let drawn = shot(&mut simulator, &light(), "field-zoomed")?;
        let on_screen = |x: f32, y: f32| held + (corner + Vector::new(x, y) - held) * zoom;
        let ground = drawn.at(held.x, held.y);
        // three dots lie low on the line, and the stem of the last letter crosses its middle
        let stem = on_screen((LETTERS - 1) as f32 * pitch, TALL / 2.0);
        let is_whole = (0..(2.0 * pitch * zoom) as usize)
            .any(|half| !is_alike(drawn.at(stem.x + half as f32 / 2.0, stem.y), ground));
        assert!(is_whole, "the pick is cut short at a zoom of {zoom}");
    }
    Ok(())
}

#[test]
fn a_name_that_is_typed_and_picked_stands_where_a_name_that_was_not_typed_does() -> Result {
    let drawn = |held: &'static str| {
        let offered = vec!["list.max", "list.median"];
        container(typed_pick("", Some(&held), offered, Message::Picked)).padding(40)
    };
    let mut typed = simulator(drawn("list.max"));
    typed.click("list.max")?;
    typed.typewrite("list.med");
    typed.tap_key(Named::Enter);
    let mut typed = typed.rebuild(drawn("list.median"));
    let mut plain = simulator(drawn("list.median"));
    let pick = plain
        .find("list.median")?
        .bounds();
    // a press beside them leaves both, and neither is outlined
    drag(&mut typed, (400.0, 400.0), &[], true);
    drag(&mut plain, (400.0, 400.0), &[], true);
    let (typed, plain) = (
        shot(&mut typed, &light(), "field-picked")?,
        shot(&mut plain, &light(), "field-held")?,
    );
    for right in 0..(2.0 * pick.width) as usize {
        for down in 0..(2.0 * pick.height) as usize {
            let at = (pick.x + right as f32 / 2.0, pick.y + down as f32 / 2.0);
            assert!(
                is_alike(typed.at(at.0, at.1), plain.at(at.0, at.1)),
                "{at:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn a_name_that_is_taken_reads_whole_at_once_in_the_place_of_a_shorter_one() -> Result {
    let drawn = |held: &'static str| {
        container(typed_pick(
            "",
            Some(&held),
            vec!["n", "noise"],
            Message::Picked,
        ))
        .padding(40)
    };
    let mut taken = simulator(drawn("n"));
    taken.click("n")?;
    taken.typewrite("noi");
    taken.tap_key(Named::Enter);
    let mut taken = taken.rebuild(drawn("noise"));
    let mut plain = simulator(drawn("noise"));
    let pick = plain
        .find("noise")?
        .bounds();
    assert_eq!(
        taken
            .find("noise")?
            .bounds(),
        pick
    );
    // the pick is not opened again, and no letter of the name is pushed out of it
    drag(&mut taken, (400.0, 400.0), &[], true);
    drag(&mut plain, (400.0, 400.0), &[], true);
    let (taken, plain) = (
        shot(&mut taken, &light(), "field-taken")?,
        shot(&mut plain, &light(), "field-whole")?,
    );
    for right in 0..pick.width as usize {
        for down in 0..pick.height as usize {
            let (x, y) = (pick.x + right as f32, pick.y + down as f32);
            assert!(is_alike(taken.at(x, y), plain.at(x, y)), "{x} {y}");
        }
    }
    Ok(())
}

#[test]
fn a_word_of_code_is_in_the_primary_colour_and_outlined_under_the_cursor_and_tells_its_press()
-> Result {
    let mut simulator = simulator(row![word("True").on_press(Message::Picked("False"))]);
    let word = simulator
        .find("True")?
        .bounds();
    let drawn = shot(&mut simulator, &light(), "field-word")?;
    // the stem of the first letter crosses the middle of the line
    let is_primary = (0..2 * word.width as usize).any(|half| {
        let stem = drawn.at(word.x + half as f32 / 2.0, word.center_y());
        is_alike(stem, LIGHT.primary.color)
    });
    assert!(is_primary);
    // a point on the left outline of the word
    let ground = drawn.at(400.0, 300.0);
    assert!(is_alike(drawn.at(0.5, word.center_y()), ground));
    simulator.point_at(word.center());
    let drawn = shot(&mut simulator, &light(), "field-word")?;
    assert!(is_alike(drawn.at(0.5, word.center_y()), LIGHT.outline));
    simulator.click("True")?;
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Message::Picked("False")]);
    Ok(())
}

#[test]
fn the_list_of_a_pick_of_code_is_as_wide_as_the_longest_of_what_it_offers() -> Result {
    let line = row![typed_pick(
        "method",
        Some(&"n"),
        vec!["n", "a_far_longer_one"],
        Message::Picked
    )];
    let mut simulator = simulator(line);
    let pick = simulator
        .find("n")?
        .bounds();
    simulator.click("n")?;
    let drawn = shot(&mut simulator, &light(), "field-list")?;
    // under the pick and well right of it there is list, and far right of that there is none
    let under = pick.y + pick.height + 12.0;
    assert!(pick.x + pick.width < 60.0);
    assert!(!is_alike(drawn.at(100.0, under), drawn.at(400.0, under)));
    Ok(())
}

#[test]
fn a_list_that_would_not_end_in_the_window_under_its_pick_lies_left_of_there() -> Result {
    let pick = typed_pick(
        "+",
        None,
        vec!["a_name_far_longer_than_the_pick"],
        Message::Picked,
    );
    let mut simulator = simulator(row![space().width(Fill), pick]);
    let pick = simulator
        .click("+")?
        .bounds();
    let line = simulator
        .find("a_name_far_longer_than_the_pick")?
        .bounds();
    assert!(line.x < pick.x - 100.0);
    assert!(line.x + line.width <= WINDOW.width);
    Ok(())
}

/// Returns sixty names for a pick to offer, `n0` the first.
fn sixty() -> Vec<String> {
    (0..60)
        .map(|nth| format!("n{nth}"))
        .collect()
}

#[test]
fn the_list_of_a_pick_of_code_lies_under_it_where_its_lines_fit_there_and_over_it_where_more_of_them_do()
-> Result {
    // a pick low in the window whose three lines fit under it, and one they do not fit under
    for (above, is_under) in [(400.0, true), (560.0, false)] {
        let pick = typed_pick("+", None, &OFFERED[..], Message::Picked);
        let mut simulator = simulator(column![space().height(above), pick]);
        let pick = simulator
            .click("+")?
            .bounds();
        let line = simulator
            .find("alias")?
            .bounds();
        assert_eq!(line.y > pick.y, is_under);
    }
    Ok(())
}

#[test]
fn a_list_shows_eight_lines_at_the_most_and_the_line_that_is_marked_is_one_of_them() -> Result {
    let pick = typed_pick("+", None, sixty(), |_| Message::Left);
    let mut simulator = simulator(row![pick]);
    simulator.click("+")?;
    simulator.find("n7")?;
    assert!(
        simulator
            .find("n8")
            .is_err()
    );
    // the mark goes down to the ninth line, and the list with it
    for _ in 0..8 {
        simulator.tap_key(Named::ArrowDown);
    }
    simulator.find("n8")?;
    assert!(
        simulator
            .find("n0")
            .is_err()
    );
    // and up from the first to the last
    for _ in 0..9 {
        simulator.tap_key(Named::ArrowUp);
    }
    simulator.find("n59")?;
    simulator.find("n52")?;
    Ok(())
}

#[test]
fn a_line_that_is_pressed_is_taken_and_the_wheel_moves_the_list_under_the_cursor() -> Result {
    {
        let pick = typed_pick("+", None, &OFFERED[..], Message::Picked);
        let mut simulator = simulator(row![pick]);
        simulator.click("+")?;
        simulator.click("str.len_chars")?;
        let told: Vec<Message> = simulator
            .into_messages()
            .collect();
        assert_eq!(
            told,
            [Message::Picked(
                "str.len_chars"
            )]
        );
    }
    let pick = typed_pick("+", None, sixty(), |_| Message::Left);
    let mut simulator = simulator(row![pick]);
    simulator.click("+")?;
    let line = simulator
        .find("n1")?
        .bounds();
    simulator.point_at(line.center());
    simulator.scroll(ScrollDelta::Lines { x: 0.0, y: -3.0 });
    simulator.find("n10")?;
    assert!(
        simulator
            .find("n2")
            .is_err()
    );
    Ok(())
}

#[test]
fn a_bar_beside_the_longest_of_what_a_list_offers_says_where_its_lines_are_of_all_it_has() -> Result
{
    let longest = "a_far_longer_one";
    let offered: Vec<_> = [longest]
        .into_iter()
        .chain(["n"; 60])
        .collect();
    let line = row![typed_pick(
        "method",
        Some(&longest),
        offered,
        Message::Picked
    )];
    let mut simulator = simulator(line);
    let pick = simulator
        .find(longest)?
        .bounds();
    simulator.click(longest)?;
    let drawn = shot(&mut simulator, &light(), "field-list-bar")?;
    // the bar is what the first line, which is lit, is drawn another colour as, right of its name
    let (end, first) = (pick.x + pick.width + 2.0, pick.y + pick.height + 12.0);
    let lit = drawn.at(end, first);
    let bar = (0..40)
        .map(|step| end + 0.5 * step as f32)
        .find(|&x| !is_alike(drawn.at(x, first), lit))
        .ok_or("the list has a bar")?;
    assert!(is_alike(drawn.at(bar + 3.0, first), lit));
    // it is as long as the eight lines that show are of the sixty-one, so the fourth has none
    let fourth = first + 3.0 * (pick.height + CODE.y());
    let ground = drawn.at(end, fourth);
    assert!(is_alike(drawn.at(bar + 1.0, fourth), ground));
    Ok(())
}

#[test]
fn a_pick_that_is_typed_in_offers_what_has_every_word_typed_and_enter_and_tab_take_the_first()
-> Result {
    for key in [Named::Enter, Named::Tab] {
        let pick = typed_pick("+", None, &OFFERED[..], Message::Picked);
        let mut simulator = simulator(row![pick]);
        simulator.click("+")?;
        simulator.typewrite("up str");
        simulator.find("str.to_uppercase")?;
        assert!(
            simulator
                .find("str.len_chars")
                .is_err()
        );
        simulator.tap_key(key);
        let told: Vec<Message> = simulator
            .into_messages()
            .collect();
        assert_eq!(
            told,
            [Message::Picked(
                "str.to_uppercase"
            )]
        );
    }
    Ok(())
}

#[test]
fn a_pick_that_is_opened_marks_what_it_holds_and_with_something_typed_the_nearest() -> Result {
    // the arrow goes on from the mark, and with a letter typed that all have the first is marked
    for (key, typed, taken) in [
        (Named::ArrowDown, "", "str.to_uppercase"),
        (Named::ArrowUp, "", "alias"),
        (Named::Shift, "a", "alias"),
    ] {
        let held = OFFERED[1];
        let pick = typed_pick("+", Some(&held), &OFFERED[..], Message::Picked);
        let mut simulator = simulator(row![pick]);
        simulator.click(held)?;
        simulator.typewrite(typed);
        simulator.tap_key(key);
        simulator.tap_key(Named::Enter);
        let told: Vec<Message> = simulator
            .into_messages()
            .collect();
        assert_eq!(told, [Message::Picked(taken)]);
    }
    // a name far down the list is in sight, and the first is not
    let held = "n40".to_owned();
    let pick = typed_pick("+", Some(&held), sixty(), |_| Message::Left);
    let mut simulator = simulator(row![pick]);
    simulator.click("n40")?;
    simulator.find("n39")?;
    assert!(
        simulator
            .find("n0")
            .is_err()
    );
    Ok(())
}

#[test]
fn a_pick_that_takes_what_it_holds_is_left_and_tells_nothing() -> Result {
    let held = OFFERED[2];
    let pick = typed_pick("+", Some(&held), &OFFERED[..], Message::Picked);
    let mut simulator = simulator(row![pick]);
    for key in [
        Some(Named::Enter),
        Some(Named::Tab),
        None,
    ] {
        let read = simulator
            .click(held)?
            .bounds();
        simulator.find("alias")?;
        match key {
            Some(key) => drop(simulator.tap_key(key)),
            // the last line of the list, which is the third under what the pick reads
            None => {
                let first = simulator
                    .find("alias")?
                    .bounds();
                let second = simulator
                    .find(OFFERED[1])?
                    .bounds();
                assert!(first.y > read.y);
                let line = second.center() + (second.center() - first.center());
                drag(&mut simulator, (line.x, line.y), &[], true);
            }
        }
        assert!(
            simulator
                .find("alias")
                .is_err()
        );
        assert_eq!(focused(&mut simulator), 0);
    }
    assert_eq!(
        simulator
            .drain()
            .count(),
        0
    );
    simulator.click(held)?;
    simulator.click("alias")?;
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Message::Picked("alias")]);
    Ok(())
}

#[test]
fn what_is_typed_and_reads_as_something_of_its_own_is_offered_alone_as_it_will_be_written_and_told_at_enter()
-> Result {
    let pick = typed_pick("+", None, &OFFERED[..], Message::Picked).reads(|typed| {
        let read = ("pl.lit(3)".to_owned(), Message::Picked("three"));
        (typed == "3").then_some(read)
    });
    let mut simulator = simulator(row![pick]);
    simulator.click("+")?;
    simulator.find("alias")?;
    simulator.typewrite("3");
    simulator.find("pl.lit(3)")?;
    assert!(
        simulator
            .find("alias")
            .is_err()
    );
    simulator.tap_key(Named::Enter);
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Message::Picked("three")]);
    Ok(())
}

#[test]
fn a_pick_that_has_nothing_by_what_is_typed_says_so_in_its_list_and_takes_nothing() -> Result {
    let none = "nothing by that name";
    let pick = typed_pick("+", None, &OFFERED[..], Message::Picked);
    let mut simulator = simulator(row![pick]);
    simulator.click("+")?;
    simulator.typewrite("zz");
    // no key takes the line, the wheel moves nothing, and a press on it leaves the pick as it is
    for key in [
        Named::ArrowDown,
        Named::ArrowUp,
        Named::Enter,
        Named::Tab,
    ] {
        simulator.tap_key(key);
    }
    simulator.click(none)?;
    let line = simulator
        .find(none)?
        .bounds();
    simulator.point_at(line.center());
    simulator.scroll(ScrollDelta::Lines { x: 0.0, y: -3.0 });
    assert_eq!(focused(&mut simulator), 1);
    // the room under the line is the ground of the list, and so is the end of the line itself
    let drawn = shot(&mut simulator, &light(), "field-pick-none")?;
    let end = line.x + line.width - spacing::S;
    let ground = drawn.at(end, line.y + line.height + 2.0);
    assert!(is_alike(drawn.at(end, line.center_y()), ground));

    for _ in "zz".chars() {
        simulator.find(none)?;
        simulator.simulate([pressed(
            Named::Backspace,
            Modifiers::empty(),
        )]);
    }
    for offered in OFFERED {
        simulator.find(offered)?;
    }
    assert!(
        simulator
            .find(none)
            .is_err()
    );
    assert_eq!(
        simulator
            .into_messages()
            .count(),
        0
    );
    Ok(())
}

#[test]
fn what_is_offered_is_the_nearer_the_earlier_the_first_word_typed_stands_in_it_and_the_shorter_of_two_alike()
 {
    let offered = [
        "alias",
        "filter",
        "arg_max",
        "lt_eq",
        "lt",
        "max",
        "str.len_chars",
    ];
    // a name typed in full is the first, before one that starts with it and one that has it
    assert_eq!(nearest(&offered, "lt"), ["lt", "lt_eq", "filter"]);
    assert_eq!(nearest(&offered, "max"), ["max", "arg_max"]);
    assert_eq!(nearest(&offered, "Chars str"), ["str.len_chars"]);
    // a name is found by its `@`, and no other that has its letters
    assert_eq!(nearest(&["cs.empty", "@empty"], "@empty"), ["@empty"]);
    assert!(nearest(&offered, ">").is_empty());
    // with nothing typed, all is offered as it was given
    assert_eq!(nearest(&offered, ""), offered);
}

#[test]
fn what_has_all_that_is_typed_as_it_is_typed_is_nearer_than_what_has_its_words_apart() {
    let offered = [
        "pl.concat_arr",
        "pl.concat_list",
        "pl.concat_str",
    ];
    // the `l` typed is in the `pl` of them all, and `concat_l` in one alone
    assert_eq!(nearest(&offered, "concat_l")[0], "pl.concat_list");
    assert_eq!(nearest(&offered, "concat_l").len(), 3);
}

#[test]
fn a_pick_that_is_typed_in_is_as_wide_as_what_it_shows_and_has_room_for_what_is_typed_in_it()
-> Result {
    let wide = |typed: &str| -> Result<f32> {
        let pick = typed_pick("+", Some(&"alias"), &OFFERED[..], Message::Picked);
        let mut simulator = simulator(row![pick]);
        simulator.click("alias")?;
        simulator.typewrite(typed);
        // what it holds is its placeholder while nothing is typed in its place
        let shown = [typed, "alias"][usize::from(typed.is_empty())];
        let pick = simulator
            .find(shown)?
            .bounds();
        Ok(pick.width)
    };
    let fit = |shown: &str| width_of(shown, size::TEXT, font::MONO);
    assert_eq!(wide("")?, fit("alias"));
    // typed in, it has room for the longer of the two and for the caret
    assert_eq!(wide("a")?, fit("alias") + spacing::XS);
    assert_eq!(wide("str.len")?, fit("str.len") + spacing::XS);
    Ok(())
}

#[test]
fn a_pick_that_is_typed_in_and_left_with_nothing_picked_shows_what_it_held() -> Result {
    let drawn = || {
        let pick = typed_pick("+", Some(&"alias"), &OFFERED[..], Message::Picked);
        let other = field("other", "", Tone::Given).on_input(Message::Typed);
        column![pick, other]
    };
    let mut simulator = simulator(drawn());
    simulator.click("alias")?;
    simulator.typewrite("zz");
    simulator.find("zz")?;
    simulator.click("other")?;
    simulator.find("alias")?;

    // the program gives the focus to something else, and the window is drawn anew after it
    simulator.click("alias")?;
    simulator.typewrite("zz");
    simulator.operate(&mut focus::<()>("another".into()));
    let mut simulator = simulator.rebuild(drawn());
    simulator.find("alias")?;
    assert_eq!(
        simulator
            .into_messages()
            .count(),
        0
    );
    Ok(())
}

#[test]
fn a_step_back_in_a_pick_takes_all_that_was_typed_in_it_and_is_left_to_others_where_nothing_is()
-> Result {
    let pick = typed_pick("+", Some(&"alias"), &OFFERED[..], Message::Picked);
    let mut simulator = simulator(pick);
    simulator.click("alias")?;
    simulator.typewrite("zz");
    assert_eq!(simulator.simulate([step_back()]), [Status::Captured]);
    assert!(
        simulator
            .find("zz")
            .is_err()
    );
    for offered in OFFERED {
        simulator.find(offered)?;
    }
    assert_eq!(simulator.simulate([step_back()]), [Status::Ignored]);
    simulator.typewrite("zz");
    simulator.simulate([pressed(
        Named::Escape,
        Modifiers::empty(),
    )]);
    simulator.click("alias")?;
    assert_eq!(simulator.simulate([step_back()]), [Status::Ignored]);
    simulator.typewrite("zz");
    simulator.find("zz")?;
    Ok(())
}
