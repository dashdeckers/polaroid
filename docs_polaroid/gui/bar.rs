//! The bar: what stands on it, the end of its switch, Delay's wait, Clear, and Help.

use std::time::Duration;

use iced::{Event, Point, Rectangle, mouse};
use polaroid_gui::theme::bar::{END, HELD};
use polaroid_gui::toolbar::bytes;
use polaroid_gui::{Command, Editor, Message};
use polaroid_iced::theme::{DARK, LIGHT, Scheme, control, font, light, size, spacing};
use polaroid_iced::width_of;
use polaroid_work::{Answer, Ask};
use serde_json::json;

use crate::chain::seen;
use crate::form::{CROSS, laid_open};
use crate::iced_tests::kit::{WINDOW, drag, frame, is_alike, left, moved, now, shot, simulator};
use crate::mode::{click, collects, says, take};
use crate::run::{file, ran, run, table};
use crate::{BAR, Result, SOUND, answered, document, opened, press, questions};

/// Checks whether the window of `editor` shows what is said under `at` while the cursor rests
/// there: a tooltip, in the colour that stands out against all others.
fn is_said_under(
    editor: &Editor,
    at: (f32, f32),
    name: &str,
) -> Result<bool> {
    let mut simulator = simulator(editor.view());
    let position = Point::from(at);
    simulator.point_at(position);
    simulator.simulate([Event::Mouse(
        mouse::Event::CursorMoved { position },
    )]);
    let shot = shot(&mut simulator, &light(), name)?;
    // in the room around what is said, a little under what says it
    Ok(is_alike(shot.at(at.0, at.1 + 24.0), LIGHT.inverse_surface))
}

/// Returns the middle of the sun or moon, given where what Save reads ends.
fn moon(save: f32) -> (f32, f32) {
    let middle = save + spacing::XS + spacing::XS + control::M / 2.0;
    (middle, BAR / 2.0)
}

/// Drags what reads `every` up by `up` points in the window of `editor`, and lets it go; tells
/// the editor what came of that, and returns it.
fn scrubbed(
    editor: &mut Editor,
    every: &str,
    up: f32,
) -> Result<Vec<Message>> {
    let mut simulator = simulator(editor.view());
    let middle = simulator
        .find(every)?
        .bounds()
        .center();
    let (x, y) = (middle.x, middle.y);
    drag(&mut simulator, (x, y), &[(x, y), (x, y - up)], false);
    simulator.simulate([frame(now()), left(false)]);
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    for message in &told {
        editor.update(message.clone());
    }
    Ok(told)
}

#[test]
fn the_bar_reads_from_names_and_help_to_the_files_and_fits_a_window_800_wide() -> Result {
    let (editor, _) = opened(file())?;
    let mut simulator = simulator(editor.view());
    let labels = [
        "Names",
        "Help",
        "Live",
        "Every 3.0s",
        "Run",
        "Clear",
        "New",
        "Reset",
        "Load",
        "Save",
    ];
    let mut ends = Vec::new();
    for label in labels {
        let bounds = simulator
            .find(label)?
            .bounds();
        ends.push(bounds.x + bounds.width);
    }
    assert!(ends.is_sorted());
    // right of what Save reads: the room in its pill, then the sun or moon with room around it
    let (x, y) = moon(ends[9]);
    // the sum is the window's width, but for the error of the floats
    assert!(x + control::M / 2.0 + spacing::XS <= WINDOW.width + 0.01);
    assert_eq!(y, BAR / 2.0);
    assert!(ends[2] - ends[1] > ends[1] - ends[0]);
    Ok(())
}

/// Returns where the texts of the bar of `editor` lie, of which Delay's stop reads `every`.
fn lie(
    editor: &Editor,
    every: &str,
) -> Result<Vec<Rectangle>> {
    let mut simulator = simulator(editor.view());
    let mut lie = Vec::new();
    for label in [
        "Live", every, "Clear", "New", "Save",
    ] {
        lie.push(
            simulator
                .find(label)?
                .bounds(),
        );
    }
    Ok(lie)
}

#[test]
fn no_button_of_the_bar_moves_when_a_text_on_it_changes() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    let before = lie(&editor, "Every 3.0s")?;
    // a Run of 1234 seconds, after which the runner holds as many bytes as take the most room
    let asks = run(&mut editor)?;
    editor.clocked(Duration::ZERO);
    for ask in asks {
        let mut answer = worker.answer(ask);
        if let Answer::Collected { size, .. } = &mut answer {
            *size = 99_900_000;
        }
        editor.update(Message::Told(Ok(answer)));
    }
    editor.clocked(Duration::from_secs(1234));
    // let go over no stop, the drag chooses none, and the end reads Manual only in another mode
    scrubbed(&mut editor, "Every 3.0s", 6000.0)?;
    click(&mut editor, "Every 60.0s")?;
    for long in ["Manual", "1234s", "99.9 MB"] {
        assert!(says(&editor, long), "{long}");
    }
    assert_eq!(lie(&editor, "Every 60.0s")?, before);
    // a text too wide for its room would be squeezed there, and move nothing
    let time = spacing::XS + width_of("1234s", size::FINE, font::SANS);
    assert!(width_of("Manual", size::TITLE, font::SANS) + time <= END);
    assert!(width_of("99.9 MB", size::FINE, font::SANS) <= HELD);
    Ok(())
}

#[test]
fn choosing_manual_runs_nothing_and_the_end_of_the_switch_is_its_button_then() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    let asks = click(&mut editor, "Live")?;
    answered(&mut editor, &mut worker, asks);
    assert!(says(&editor, "Manual") && !says(&editor, "Run"));
    assert_eq!(click(&mut editor, "Manual")?, []);
    assert!(says(&editor, "Run") && !says(&editor, "Manual"));
    assert_eq!(collects(&click(&mut editor, "Run")?).len(), 1);
    Ok(())
}

#[test]
fn in_live_and_delay_the_end_of_the_switch_reads_manual_also_while_a_collect_is_out() -> Result {
    let (mut editor, mut worker) = opened(file())?;
    let asks = click(&mut editor, "Live")?;
    assert_eq!(collects(&asks).len(), 1);
    assert!(says(&editor, "Manual") && !says(&editor, "Stop"));
    // the press ends nothing: what is out comes and is shown
    assert_eq!(click(&mut editor, "Manual")?, []);
    assert!(says(&editor, "Stop"));
    answered(&mut editor, &mut worker, asks);
    assert!(says(&editor, "Run"));
    assert!(
        table(&editor)?
            .rows
            .is_some()
    );

    let (mut editor, _) = opened(file())?;
    click(&mut editor, "Every 3.0s")?;
    // the program tells it once the wait is over
    let asks = questions(editor.update(Message::Waited(0)));
    assert_eq!(collects(&asks).len(), 1);
    assert!(says(&editor, "Manual") && !says(&editor, "Stop"));
    Ok(())
}

#[test]
fn check_asks_for_no_check_beside_the_one_that_is_out() -> Result {
    // a worker that never answers
    let (mut editor, deeds) = Editor::open(document(file())?, None, Vec::new());
    assert!(matches!(
        questions(deeds)[..],
        [
            Ask::Open { .. },
            Ask::Check { .. }
        ]
    ));
    assert_eq!(editor.update(Message::Mode(polaroid_gui::Mode::Manual)), []);
    assert_eq!(click(&mut editor, "Check")?, []);
    Ok(())
}

#[test]
fn delays_wait_is_dragged_up_to_a_minute_at_the_most_and_down_to_half_a_second_at_the_least()
-> Result {
    let (mut editor, _) = opened(file())?;
    // three steps of six pixels, each a tenth of a second, let go on its stop, which chooses it
    let delay = Message::Mode(polaroid_gui::Mode::Delay);
    let told = scrubbed(&mut editor, "Every 3.0s", 18.0)?;
    assert_eq!(told, [Message::Wait(3), delay]);
    assert!(says(&editor, "Every 3.3s"));
    assert_eq!(editor.waits(), Some((Duration::from_millis(3300), 0)));
    scrubbed(&mut editor, "Every 3.3s", -600.0)?;
    assert!(says(&editor, "Every 0.5s"));
    scrubbed(&mut editor, "Every 0.5s", 6000.0)?;
    assert!(says(&editor, "Every 60.0s"));
    Ok(())
}

#[test]
fn clear_reads_beside_its_name_how_much_memory_the_runner_holds() -> Result {
    let (editor, _) = opened(file())?;
    let mut simulator = simulator(editor.view());
    let clear = simulator
        .find("Clear")?
        .bounds();
    let held = simulator
        .find(bytes(0).as_str())?
        .bounds();
    assert!(held.x >= clear.x + clear.width);
    assert!((clear.y..clear.y + clear.height).contains(&held.center().y));
    Ok(())
}

#[test]
fn a_figure_on_the_bar_stands_on_the_line_of_the_word_it_is_beside() -> Result {
    let (editor, _) = opened(file())?;
    let mut simulator = simulator(editor.view());
    let word = simulator
        .find("Clear")?
        .bounds();
    let figure = simulator
        .find(bytes(0).as_str())?
        .bounds();
    let shot = shot(&mut simulator, &light(), "gui-bar-line")?;
    // the lowest row of the picture with ink of what is said at `said`, in points
    let foot = |said: Rectangle| {
        let (top, tall, wide) = (
            (2.0 * said.y) as u16,
            (2.0 * said.height) as u16,
            (2.0 * said.width) as u16,
        );
        let ground = shot.at(said.x - 1.0, said.y);
        (top..=top + tall)
            .rev()
            .map(|row| f32::from(row) / 2.0)
            .find(|&y| {
                (0..wide)
                    .any(|column| !is_alike(shot.at(said.x + f32::from(column) / 2.0, y), ground))
            })
            .ok_or("nothing is said there")
    };
    // no more than what a renderer rounds
    assert!((foot(word)? - foot(figure)?).abs() <= 0.5);
    Ok(())
}

#[test]
fn while_help_is_on_what_the_cursor_rests_on_says_what_it_is_for() -> Result {
    let (mut editor, _) = opened(file())?;
    let reset = simulator(editor.view())
        .find("Reset")?
        .bounds()
        .center();
    let reset = (reset.x, reset.y + 6.0);
    // the small table of the first tile, beside its plate
    let keep = (SOUND.0 + 148.0, SOUND.1 + 24.0);
    assert!(!is_said_under(&editor, reset, "gui-help-off")?);
    assert!(!is_said_under(&editor, keep, "gui-help-off")?);
    click(&mut editor, "Help")?;
    assert!(is_said_under(&editor, reset, "gui-help-bar")?);
    assert!(is_said_under(&editor, keep, "gui-help-card")?);
    // the Help button says what Help does and lists the shortcuts, over a file not saved
    take(&mut editor, 1);
    let help = simulator(editor.view())
        .find("Help")?
        .bounds()
        .center();
    assert!(is_said_under(&editor, (help.x, help.y), "gui-help-keys")?);
    click(&mut editor, "Help")?;
    assert!(!is_said_under(&editor, reset, "gui-help-off")?);
    Ok(())
}

#[test]
fn the_help_button_says_which_polaroid_this_is() -> Result {
    let (mut editor, _) = opened(file())?;
    click(&mut editor, "Help")?;
    let help = seen(&editor, "Help")?;
    let mut simulator = simulator(editor.view());
    moved(&mut simulator, help);
    let (says, keys) = (Command::Help.says(), Command::keys());
    let version = env!("CARGO_PKG_VERSION");
    simulator.find(format!("{says}\n\n{keys}\n\npolaroid {version}"))?;
    shot(&mut simulator, &light(), "gui-help-version")?;
    Ok(())
}

#[test]
fn while_help_is_on_the_cross_of_a_line_of_a_form_says_what_it_does() -> Result {
    let (mut editor, _) = laid_open("drop", json!({ "columns": [5] }))?;
    let cross = (CROSS, seen(&editor, "5")?.1);
    assert!(!is_said_under(&editor, cross, "gui-help-cross-off")?);
    click(&mut editor, "Help")?;
    assert!(is_said_under(&editor, cross, "gui-help-cross")?);
    Ok(())
}

#[test]
fn the_moon_at_the_end_of_the_bar_turns_the_window_dark_and_the_sun_there_light_again() -> Result {
    let (mut editor, _) = ran(file())?;
    let save = simulator(editor.view())
        .find("Save")?
        .bounds();
    let moon = moon(save.x + save.width);
    assert!(!Scheme::of(&editor.theme()).is_dark);
    assert_eq!(press(&mut editor, &[moon]), []);
    assert!(Scheme::of(&editor.theme()).is_dark);
    // the window is drawn in the dark scheme, down to its background
    let shot = shot(&mut simulator(editor.view()), &editor.theme(), "gui-dark")?;
    assert!(is_alike(shot.at(400.0, 590.0), DARK.surface));
    press(&mut editor, &[moon]);
    assert!(!Scheme::of(&editor.theme()).is_dark);
    Ok(())
}
