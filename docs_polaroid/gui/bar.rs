//! The bar: what stands on it, the end of its switch, Delay's wait, Clear, and Help.

use std::time::Duration;

use iced::{Event, Point, Rectangle, mouse};
use polaroid_gui::toolbar::bytes;
use polaroid_gui::{Editor, Message};
use polaroid_iced::theme::{DARK, LIGHT, Scheme, control, light, spacing};
use polaroid_work::Ask;

use crate::iced_tests::kit::{WINDOW, drag, frame, is_alike, left, now, shot, simulator};
use crate::mode::{click, collects, says, take};
use crate::run::{file, ran};
use crate::{BAR, Result, SOUND, answered, document, opened, press};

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

/// Returns the middle of the sun or moon, given where what Help reads ends.
fn moon(help: f32) -> (f32, f32) {
    let middle = help + spacing::XS + spacing::XS + control::M / 2.0;
    (middle, BAR / 2.0)
}

#[test]
fn the_bar_reads_from_names_to_the_history_and_fits_a_window_800_wide() -> Result {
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
    // right of what Save reads: the room in its pill, then the history with room around it
    assert!(ends[9] + spacing::XS + spacing::S + control::M + spacing::S <= WINDOW.width);
    assert!(ends[2] - ends[1] > ends[1] - ends[0]);
    Ok(())
}

#[test]
fn the_bar_fits_a_window_800_wide_in_live_after_a_run_too() -> Result {
    let (mut editor, mut worker) = ran(file())?;
    let asks = click(&mut editor, "Live")?;
    answered(&mut editor, &mut worker, asks);
    let mut simulator = simulator(editor.view());
    let mut bounds = |label: &str| -> Result<Rectangle> {
        let found = simulator.find(label)?;
        Ok(found.bounds())
    };
    let (help, live, save) = (bounds("Help")?, bounds("Live")?, bounds("Save")?);
    // the moon between Help and the switch gives way first
    let (moon, _) = moon(help.x + help.width);
    assert!(
        moon + control::M / 2.0 + spacing::S <= live.x,
        "{moon} {live:?}"
    );
    assert!(
        save.x + save.width + spacing::XS + spacing::S + control::M + spacing::S <= WINDOW.width
    );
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
fn check_asks_for_the_check_again() -> Result {
    // a worker that never answers
    let (mut editor, asks) = Editor::open(document(file())?, None, Vec::new());
    assert!(matches!(
        asks[..],
        [
            Ask::Open { .. },
            Ask::Check { .. }
        ]
    ));
    assert_eq!(editor.update(Message::Mode(polaroid_gui::Mode::Manual)), []);
    let asks = click(&mut editor, "Check")?;
    assert!(matches!(asks[..], [Ask::Check { .. }]));
    Ok(())
}

#[test]
fn delays_wait_is_dragged_up_for_longer_and_down_to_no_less_than_half_a_second() -> Result {
    let (mut editor, _) = opened(file())?;
    let mut simulator = simulator(editor.view());
    let middle = simulator
        .find("Every 3.0s")?
        .bounds()
        .center();
    let (x, y) = (middle.x, middle.y);
    // three steps of six pixels, each a tenth of a second
    drag(&mut simulator, (x, y), &[(x, y), (x, y - 18.0)], false);
    simulator.simulate([frame(now()), left(false)]);
    let told: Vec<Message> = simulator
        .into_messages()
        .collect();
    // let go on its stop, which chooses it
    let delay = Message::Mode(polaroid_gui::Mode::Delay);
    assert_eq!(told, [Message::Wait(3), delay]);
    for message in told {
        editor.update(message);
    }
    assert!(says(&editor, "Every 3.3s"));
    assert_eq!(editor.waits(), Some((Duration::from_millis(3300), 0)));
    editor.update(Message::Wait(-100));
    assert!(says(&editor, "Every 0.5s"));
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
fn the_moon_beside_help_turns_the_window_dark_and_the_sun_there_light_again() -> Result {
    let (mut editor, _) = ran(file())?;
    let help = simulator(editor.view())
        .find("Help")?
        .bounds();
    let moon = moon(help.x + help.width);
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
