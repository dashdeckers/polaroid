//! The switch: a press chooses a stop, the thumb is dragged to one, and may be a button there.

use iced::widget::text;
use iced_test::Simulator;
use polaroid_iced::theme::{LIGHT, light};
use polaroid_iced::{scrub, switch};

use super::{Result, drag, frame, is_alike, left, now, shot, simulator};

#[derive(Debug, Clone, PartialEq)]
enum Told {
    Choose(usize),
    Press,
    Steps(i32),
}

/// Returns a switch at the stop `chosen`: a stop, one that is dragged up, and one that is a button.
fn scene(chosen: usize) -> Simulator<'static, Told> {
    let end = match chosen {
        2 => "Go",
        _ => "Third",
    };
    let second = scrub(text("The second")).on_scrub(Told::Steps);
    let switch = switch(chosen)
        .stop(text("First"), Told::Choose(0), |scheme| scheme.success)
        .stop(second, Told::Choose(1), |scheme| scheme.warning)
        .button(text(end), Told::Choose(2), Told::Press, |scheme| {
            scheme.primary
        });
    simulator(switch)
}

/// Returns the middle of the stop that reads `label`.
fn middle(
    simulator: &mut Simulator<'static, Told>,
    label: &str,
) -> Result<(f32, f32)> {
    let middle = simulator
        .find(label)?
        .bounds()
        .center();
    Ok((middle.x, middle.y))
}

/// Returns what a click on the stop that reads `label` tells, with the thumb at `chosen`.
fn clicked(
    chosen: usize,
    label: &str,
) -> Result<Vec<Told>> {
    let mut simulator = scene(chosen);
    simulator.click(label)?;
    Ok(simulator
        .into_messages()
        .collect())
}

#[test]
fn a_press_on_another_stop_chooses_it() -> Result {
    assert_eq!(clicked(0, "The second")?, [Told::Choose(1)]);
    assert_eq!(clicked(1, "First")?, [Told::Choose(0)]);
    assert_eq!(clicked(0, "Third")?, [Told::Choose(2)]);
    Ok(())
}

#[test]
fn a_press_on_the_chosen_stop_tells_nothing_unless_it_is_a_button() -> Result {
    assert_eq!(clicked(0, "First")?, []);
    assert_eq!(clicked(1, "The second")?, []);
    assert_eq!(clicked(2, "Go")?, [Told::Press]);
    Ok(())
}

#[test]
fn a_press_let_go_off_its_stop_tells_nothing() -> Result {
    let mut simulator = scene(0);
    let (x, y) = middle(&mut simulator, "Third")?;
    drag(&mut simulator, (x, y), &[(x, y + 200.0)], true);
    let told: Vec<Told> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, []);
    Ok(())
}

#[test]
fn the_thumb_dragged_across_goes_to_the_stop_it_is_let_go_nearest() -> Result {
    let mut simulator = scene(0);
    let first = middle(&mut simulator, "First")?;
    let third = middle(&mut simulator, "Third")?;
    // a little short of the last stop
    let path = [
        (first.0 + 20.0, first.1),
        (third.0 - 10.0, third.1),
    ];
    drag(&mut simulator, first, &path, true);
    let told: Vec<Told> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Told::Choose(2)]);
    Ok(())
}

#[test]
fn what_a_stop_shows_takes_a_drag_up_and_the_thumb_does_not_follow() -> Result {
    let mut simulator = scene(1);
    let (x, y) = middle(&mut simulator, "The second")?;
    // up by three steps and across by a stop, which would choose the first if the thumb followed
    let path = [(x, y), (x - 90.0, y - 18.0)];
    drag(&mut simulator, (x, y), &path, false);
    simulator.simulate([frame(now()), left(false)]);
    let told: Vec<Told> = simulator
        .into_messages()
        .collect();
    assert_eq!(told, [Told::Steps(3)]);
    Ok(())
}

#[test]
fn every_stop_is_as_wide_as_the_widest() -> Result {
    let mut simulator = scene(0);
    let mut widths = Vec::new();
    for label in ["First", "The second", "Third"] {
        let stop = simulator.find(label)?;
        widths.push(stop.bounds().width);
    }
    assert_eq!(widths[0], widths[1]);
    assert_eq!(widths[1], widths[2]);
    Ok(())
}

#[test]
fn the_thumb_is_filled_in_the_colour_of_its_stop_and_the_other_stops_lie_in_the_track() -> Result {
    let mut simulator = scene(1);
    let first = middle(&mut simulator, "First")?;
    let second = middle(&mut simulator, "The second")?;
    let width = simulator
        .find("First")?
        .bounds()
        .width;
    let shot = shot(&mut simulator, &light(), "switch")?;
    // left of what a stop shows, where nothing is written
    let beside = |(x, y): (f32, f32)| shot.at(x - width / 2.0 + 6.0, y);
    assert!(is_alike(beside(second), LIGHT.warning.color));
    assert!(is_alike(beside(first), LIGHT.surface_container_highest));
    Ok(())
}
