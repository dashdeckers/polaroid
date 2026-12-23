//! The split: a side beside a main part, with an edge between them that is dragged.

use iced::Fill;
use iced::widget::{container, text};
use iced_test::Simulator;
use polaroid_iced::split;
use polaroid_iced::theme::{extent, stroke};

use super::{Result, drag, simulator};

/// Returns a side and a main part, each reading its name at its left, the side shown or not.
fn scene(is_shown: bool) -> Simulator<'static, ()> {
    let part = |name: &'static str| container(text(name)).width(Fill);
    simulator(split(part("side"), part("main")).shown(is_shown))
}

/// Returns where the main part begins.
fn main(scene: &mut Simulator<'static, ()>) -> Result<f32> {
    Ok(scene
        .find("main")?
        .bounds()
        .x)
}

#[test]
fn the_side_is_as_wide_as_a_pane_and_the_main_part_has_the_rest() -> Result {
    let mut scene = scene(true);
    assert_eq!(
        scene
            .find("side")?
            .bounds()
            .x,
        0.0
    );
    assert_eq!(main(&mut scene)?, extent::XL + stroke::THIN);
    Ok(())
}

#[test]
fn the_edge_is_dragged_to_make_the_side_wider_or_narrower() -> Result {
    let mut scene = scene(true);
    drag(&mut scene, (extent::XL, 300.0), &[(400.0, 300.0)], true);
    assert_eq!(main(&mut scene)?, 400.0 + stroke::THIN);
    // let go, the edge stays where it was dragged to
    drag(&mut scene, (200.0, 300.0), &[(250.0, 300.0)], true);
    assert_eq!(main(&mut scene)?, 400.0 + stroke::THIN);
    drag(&mut scene, (400.0, 300.0), &[(250.0, 300.0)], true);
    assert_eq!(main(&mut scene)?, 250.0 + stroke::THIN);
    Ok(())
}

#[test]
fn neither_part_is_dragged_narrower_than_the_least_of_a_pane() -> Result {
    let mut scene = scene(true);
    drag(&mut scene, (extent::XL, 300.0), &[(10.0, 300.0)], true);
    assert_eq!(main(&mut scene)?, extent::S + stroke::THIN);
    drag(&mut scene, (extent::S, 300.0), &[(790.0, 300.0)], true);
    assert_eq!(main(&mut scene)?, 800.0 - extent::S);
    Ok(())
}

#[test]
fn a_hidden_side_gives_the_main_part_all_the_room() -> Result {
    let mut scene = scene(false);
    assert_eq!(main(&mut scene)?, 0.0);
    assert!(
        scene
            .find("side")
            .is_err()
    );
    Ok(())
}

#[test]
fn a_side_on_the_right_is_as_wide_as_a_pane_and_is_dragged_wider_to_the_left() -> Result {
    let part = |name: &'static str| container(text(name)).width(Fill);
    let mut scene = simulator(split(part("side"), part("main")).right());
    for (from, begins) in [
        (800.0 - extent::XL, 400.0),
        (400.0, 700.0),
    ] {
        assert_eq!(main(&mut scene)?, 0.0);
        assert_eq!(
            scene
                .find("side")?
                .bounds()
                .x,
            from
        );
        drag(&mut scene, (from, 300.0), &[(begins, 300.0)], true);
    }
    assert_eq!(
        scene
            .find("side")?
            .bounds()
            .x,
        800.0 - extent::S
    );
    Ok(())
}
