//! What is drawn anew in software: all of a text that changed, wherever it is set.

use std::iter;
use std::ops::Range;
use std::time::Duration;

use iced::advanced::graphics::{Text, damage};
use iced::{Color, Element, Event, Point, Renderer, Size, Widget, mouse, window};
use iced_test::core::renderer::{Headless, Settings, Style};
use iced_test::core::shell::{Bus, Waker};
use iced_test::futures::futures::executor::block_on;
use iced_test::runtime::user_interface::{Cache, UserInterface};
use iced_test::simulator::{click, typewrite};
use polaroid_iced::theme::field::Tone;
use polaroid_iced::theme::{light, settings};
use polaroid_iced::{Heading, pick, table, typed_pick};

use super::{Result, frame, now, simulator};

/// The window of these tests, and where the cursor is in it: over the pick at its corner, or over
/// the list under it.
const WINDOW: Size<u32> = Size::new(400, 200);
const PICK: Point = Point::new(4.0, 10.0);
const LIST: Point = Point::new(4.0, 100.0);

/// Returns how many points of the window change from one view to the other, each drawn after its
/// events, that iced leaves as they were when it draws in software.
fn stale<'a>(steps: [(Element<'a, ()>, Point, Vec<Event>); 2]) -> Result<usize> {
    // a simulator loads the fonts of the window
    let _ = simulator::<()>(iced::widget::space());
    let set = settings();
    let set = Settings {
        font: set.font,
        text_size: set.text_size,
        line_height: set.line_height,
        metrics_hinting: set.metrics_hinting,
    };
    let mut renderer = block_on(<Renderer as Headless>::new(set, Some("vello-cpu")))
        .ok_or("iced has no renderer in software")?;
    let size = Size::new(WINDOW.width as f32, WINDOW.height as f32);
    let (mut cache, mut drawn) = (Cache::default(), Vec::new());
    for (view, at, events) in steps {
        let cursor = mouse::Cursor::Available(at);
        let mut window = UserInterface::build(view, size, cache, &mut renderer);
        // a list that the events open is laid out with the frame after them, and scrolls in frames
        let rest = [1, 2].map(|later| {
            vec![frame(
                now() + Duration::from_secs(later),
            )]
        });
        for events in iter::once(events).chain(rest) {
            let (_, _) = window.update(
                &window::Headless,
                &Waker::noop(),
                &events,
                cursor,
                &mut renderer,
                &mut Bus::new(),
            );
        }
        window.draw(&mut renderer, &light(), &Style::default(), cursor);
        cache = window.into_cache();
        let picture = renderer.screenshot(WINDOW, 1.0, Color::WHITE);
        let Renderer::Secondary(software) = &mut renderer else {
            return Err("it drew with a graphics card".into());
        };
        drawn.push((
            software
                .layers()
                .to_vec(),
            picture,
        ));
    }
    let [(old, before), (new, after)] = drawn.as_slice() else {
        return Err("two views are drawn".into());
    };
    // what iced compares, as its own `Layer::damage` does
    let anew: Vec<_> = old
        .iter()
        .zip(new)
        .flat_map(|(old, new)| {
            let quads = damage::list(
                &old.quads,
                &new.quads,
                |quad| vec![quad.0.bounds],
                PartialEq::eq,
            );
            let texts = damage::list(
                &old.text,
                &new.text,
                |text| {
                    text.as_slice()
                        .iter()
                        .filter_map(Text::visible_bounds)
                        .collect()
                },
                |old, new| old.as_slice() == new.as_slice(),
            );
            [quads, texts].concat()
        })
        .collect();
    let points = before
        .chunks_exact(4)
        .zip(after.chunks_exact(4))
        .enumerate()
        .filter(|(_, (before, after))| before != after)
        .map(|(nth, _)| nth as u32)
        .map(|nth| Point::new((nth % WINDOW.width) as f32, (nth / WINDOW.width) as f32));
    // iced draws two points more on each side
    let left = points.filter(|point| {
        !anew
            .iter()
            .any(|area| {
                area.expand(2.0)
                    .contains(*point)
            })
    });
    Ok(left.count())
}

/// Returns a table of one column of numbers, which start at `first` and grow by `step`, that holds
/// the rows `held`.
fn numbers(
    first: usize,
    step: usize,
    held: Range<usize>,
) -> Element<'static, ()> {
    let column = Heading {
        name: "nth",
        kind: "u32",
        is_numeric: true,
    };
    let rows = table(vec![column]).rows(4, held, move |row, _| (first + step * row).to_string());
    rows.map(|_| ())
        .boxed()
}

/// Returns a pick that holds `held`, which stands as `tone`, and offers more than the window shows.
fn held_pick(
    held: &'static str,
    tone: Tone,
) -> Element<'static, ()> {
    let more = (0..20).map(|nth| format!("other_{nth}"));
    let offered = ["Left", "Inner"]
        .map(str::to_owned)
        .into_iter()
        .chain(more)
        .collect();
    pick("", Some(held.to_owned()), offered, tone, |_| ()).boxed()
}

#[test]
fn a_table_is_drawn_anew_as_a_whole_when_its_numbers_change() -> Result {
    let steps = [3, 700].map(|first| (numbers(first, 1, 0..4), PICK, vec![]));
    assert_eq!(stale(steps)?, 0);
    Ok(())
}

#[test]
fn a_table_is_drawn_anew_as_a_whole_when_it_holds_other_rows() -> Result {
    let steps = [0..2, 2..4].map(|held| (numbers(700, 0, held), PICK, vec![]));
    assert_eq!(stale(steps)?, 0);
    Ok(())
}

#[test]
fn a_pick_is_drawn_anew_as_a_whole_when_it_holds_another_thing() -> Result {
    let steps = ["Left", "Inner"].map(|held| (held_pick(held, Tone::Given), PICK, vec![]));
    assert_eq!(stale(steps)?, 0);
    let steps = ["Often", "Seldom"].map(|says| {
        let offered = vec!["Left".to_owned()];
        let pick = pick(says, None, offered, Tone::Given, |_| ());
        (pick.boxed(), PICK, vec![])
    });
    assert_eq!(stale(steps)?, 0);
    Ok(())
}

#[test]
fn a_pick_is_drawn_anew_as_a_whole_when_its_value_stands_otherwise() -> Result {
    let steps = [Tone::Given, Tone::Default].map(|tone| (held_pick("Left", tone), PICK, vec![]));
    assert_eq!(stale(steps)?, 0);
    Ok(())
}

#[test]
fn the_list_that_iced_opens_is_drawn_anew_as_a_whole_when_it_is_scrolled() -> Result {
    let scrolled = Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -5.0 },
    });
    // the line that is held is out of sight, as its bar would have more drawn anew
    let steps = [
        (held_pick("other_9", Tone::Given), PICK, click().collect()),
        (held_pick("other_9", Tone::Given), LIST, vec![scrolled]),
    ];
    assert_eq!(stale(steps)?, 0);
    Ok(())
}

#[test]
fn the_list_of_a_pick_is_drawn_anew_as_a_whole_when_a_letter_is_typed() -> Result {
    // more of either than show, so that the list stays as tall as it is
    let offered = ["add", "mean"].map(|name| (0..9).map(move |nth| format!("{name}_{nth}")));
    let offered: Vec<_> = offered
        .into_iter()
        .flatten()
        .collect();
    let pick = || typed_pick("+", None, offered.as_slice(), |_| ()).boxed();
    let steps = [
        (pick(), PICK, click().collect()),
        (pick(), PICK, typewrite("m").collect()),
    ];
    assert_eq!(stale(steps)?, 0);
    Ok(())
}
