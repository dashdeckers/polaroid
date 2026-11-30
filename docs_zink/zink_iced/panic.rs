//! A figure whose own code panics, through the headless harness on the
//! backend `ICED_TEST_BACKEND` names: the widget shows the panic's text in
//! the plot's place and tells the app once, the test goes on, the same
//! figure lent again is not called again, and the next figure shows as its
//! PNG does.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use iced::{Color, Size};
use zink_d3::scale;
use zink_figure::mark::line;
use zink_figure::{Figure, axis};
use zink_iced::Plot;
use zink_iced::plot::Render;
use zink_list::kurbo;
use zink_testkit::pixels;

use crate::headless::{self, Harness, Shot};
use crate::reference;

/// The figure's logical size.
const SIZE: Size = Size::new(480.0, 320.0);

/// The factor the harness and the widget draw at.
const K: f32 = 2.0;

/// What the tick format's panic says.
const SAID: &str = "tick format failed";

/// What the test app hears.
#[derive(Debug, Clone, PartialEq)]
enum Message {
    Panicked(String),
}

/// A damped wave with left and bottom axes; with `calls`, the bottom axis's
/// tick format counts its calls there and panics.
fn wave(calls: Option<Rc<Cell<usize>>>) -> Figure<'static> {
    let mut fig = Figure::new();
    let points: Vec<(f64, f64)> = (0..=400)
        .map(|i| {
            let t = f64::from(i) / 20.0;
            (t, (-t / 8.0).exp() * t.sin())
        })
        .collect();
    let (x, y) = (fig.fit(scale::linear()), fig.fit(scale::linear()));
    let bottom = match calls {
        Some(calls) => axis::bottom(x).format(move |_| {
            calls.set(calls.get() + 1);
            panic!("{SAID}")
        }),
        None => axis::bottom(x),
    };
    fig.panel(0, 0)
        .mark(line(points, x, y))
        .axis(axis::left(y))
        .axis(bottom);
    fig
}

/// The widget on a figure it borrows, rendering inline.
fn plot<'a>(fig: &'a Figure<'static>) -> Plot<'a, Message> {
    Plot::new(fig)
        .scale_factor(K)
        .render(Render::Inline)
        .on_panic(Message::Panicked)
}

/// Whether `pixel` is the white under the widget.
fn is_white(pixel: [u8; 4]) -> bool {
    pixel[..3]
        .iter()
        .all(|&c| c >= 250)
}

/// The pixels of `shot` in rows `rows` that are not white.
fn inked(
    shot: &Shot,
    rows: std::ops::Range<u32>,
) -> usize {
    rows.flat_map(|y| (0..shot.width).map(move |x| (x, y)))
        .filter(|&(x, y)| !is_white(shot.pixel(x, y)))
        .count()
}

#[test]
fn a_panicking_figure_shows_its_message_and_the_next_figure_shows_normally() {
    let calls = Rc::new(Cell::new(0));
    let failing = wave(Some(Rc::clone(&calls)));
    let fixed = wave(None);
    let Some(mut harness) = Harness::new(plot(&failing), SIZE, K) else {
        return;
    };
    let backend = harness.backend();
    let t0 = headless::epoch();
    let frame = Duration::from_millis(16);

    // The panic is caught: the app hears its text once, and the plot's place
    // shows the text at its top left in the style's black, nothing else.
    let shown = harness.frame(t0);
    assert_eq!(
        harness.messages(),
        [Message::Panicked(
            SAID.to_owned()
        )]
    );
    assert_eq!(calls.get(), 1, "the format runs until it panics");
    let text = inked(&shown, 0..shown.height / 8);
    let below = inked(&shown, shown.height / 4..shown.height);
    println!("{backend}: message {text} px, below it {below} px");
    assert!(text > 0, "{backend}: no message drawn");
    assert_eq!(below, 0, "{backend}: something of the plot drawn");

    // The same figure lent again is not called again, and still shows its
    // message.
    harness.rebuild(plot(&failing));
    let again = harness.frame(t0 + frame);
    assert!(
        harness
            .messages()
            .is_empty()
    );
    assert_eq!(calls.get(), 1, "a faulted figure is not called again");
    assert!(again.rgba == shown.rgba, "{backend}: the message moved");

    // A figure of another id shows in the same widget as its PNG does.
    harness.rebuild(plot(&fixed));
    let shot = harness.frame(t0 + frame * 2);
    assert!(
        harness
            .messages()
            .is_empty()
    );
    let size = kurbo::Size::new(f64::from(SIZE.width), f64::from(SIZE.height));
    let png = reference::png_of(&fixed, size, f64::from(K), Color::WHITE);
    let reference = pixels::Image::new(png.width, png.height, &png.rgba)
        .expect("invariant: a render holds width × height pixels");
    let diff = pixels::Diff::between(&shot.image(), &reference, 16)
        .expect("invariant: the shot has the PNG's size");
    let bound = if backend == "wgpu" { 2 } else { 1 };
    assert!(diff.max() <= bound, "{backend}: max {}/255", diff.max());
}
