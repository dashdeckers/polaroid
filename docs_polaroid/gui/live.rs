//! What a rerun in Live costs the window, measured by hand.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use iced::mouse::Cursor;
use iced::{Renderer, Size};
use iced_test::core::renderer::{Headless, Settings, Style};
use iced_test::futures::futures::executor::block_on;
use iced_test::runtime::UserInterface;
use iced_test::runtime::user_interface::Cache;
use polaroid_gui::{Editor, Message, Mode, Of, Turn, card};
use polaroid_iced::theme::{light, settings};
use polaroid_work::Worker;
use serde_json::{Value, json};

use crate::iced_tests::kit::simulator;
use crate::{Result, document};

/// The size of the window measured: larger than a test's, as a person's is.
const WINDOW: Size = Size::new(1600.0, 1000.0);

/// Returns a table of six rows, each two lists of 63 numbers, and a kept plot of each row,
/// the table laid open when `is_open`.
fn waves(is_open: bool) -> Value {
    let x: Vec<f64> = (0..63)
        .map(|n| f64::from(n) / 10.0)
        .collect();
    let rows: Vec<Value> = (1..=6)
        .map(|wave| {
            let y: Vec<f64> = x
                .iter()
                .map(|x| (x * f64::from(wave)).sin())
                .collect();
            json!({ "wave": wave, "x": x, "y": y })
        })
        .collect();
    let args = json!({
        "figures": "row",
        "layers": [{ "mark": "line", "x": { "Column": "x" }, "y": { "Column": "y" } }],
        "width": 480, "height": 300, "format": "png",
    });
    json!({
        "nodes": [
            { "id": "waves", "block": "table", "inputs": [], "args": { "rows": rows },
              "ui": { "x": 20, "y": 20, "open": is_open } },
            { "id": "plot", "block": "plot", "inputs": ["waves/frame"], "args": args,
              "ui": { "x": 420, "y": 20, "open": true, "w": 560, "h": 620 } },
        ],
        "keep": ["plot/frame"],
    })
}

/// Returns the renderer a window draws with, the faces of polaroid loaded.
fn renderer() -> Result<Renderer> {
    // a simulator loads the faces, which every renderer after it sets text in
    drop(simulator::<Message>(iced::widget::space()));
    let set = settings();
    let settings = Settings {
        font: set.font,
        text_size: set.text_size,
        line_height: set.line_height,
        metrics_hinting: set.metrics_hinting,
    };
    let backend = std::env::var("ICED_TEST_BACKEND").ok();
    block_on(Renderer::new(settings, backend.as_deref())).ok_or_else(|| "no renderer".into())
}

/// Returns the middle of `times`.
fn middle(
    times: &[[Duration; 5]],
    which: usize,
) -> Duration {
    let mut times: Vec<Duration> = times
        .iter()
        .map(|times| times[which])
        .collect();
    times.sort();
    times[times.len() / 2]
}

#[test]
#[ignore = "a measurement, run by hand: it prints what a rerun in Live costs the window"]
#[expect(clippy::disallowed_methods, reason = "a measurement reads the clock")]
fn a_rerun_in_live_is_measured() -> Result {
    let (theme, style) = (light(), Style::default());
    // the table closed, laid open with its lists folded, and with the list that is edited open
    for (is_open, is_unfolded) in [
        (false, false),
        (true, false),
        (true, true),
    ] {
        let mut renderer = renderer()?;
        let (mut editor, asks) = Editor::open(document(waves(is_open))?, None, Vec::new());
        let (key, _) = editor
            .shown()
            .cards
            .first()
            .ok_or("the file has cards")?;
        let unfold = card::Message::Fold(Of::Field("/rows/0/y".into()), Turn::Folded, false);
        if is_unfolded {
            editor.update(Message::Card(*key, unfold));
        }
        let blocks = [
            polaroid_builtins::blocks(),
            polaroid_plot::blocks(),
        ]
        .concat();
        let mut worker = Worker::new(blocks, Err("no user".to_owned()));
        let mut asks = VecDeque::from(asks);
        asks.extend(editor.update(Message::Mode(Mode::Live)));
        let (mut cache, mut reruns, mut count) = (Cache::default(), Vec::new(), 0);
        for turn in 0..40 {
            let card = editor
                .shown()
                .cards
                .values()
                .next()
                .ok_or("the file has cards")?;
            let edit = Message::Edit(card.put("/args/rows/0/y/5", Some(json!(turn))));
            let mut messages = VecDeque::from([edit]);
            // what the update, the layout, the drawing, the painting and the worker took
            let mut took = [Duration::ZERO; 5];
            let mut clocked = |which: usize, began: Instant| took[which] += began.elapsed();
            count = 0;
            while !messages.is_empty() || !asks.is_empty() {
                for message in messages.drain(..) {
                    let began = Instant::now();
                    asks.extend(editor.update(message));
                    clocked(0, began);
                    let began = Instant::now();
                    let mut window =
                        UserInterface::build(editor.view(), WINDOW, cache, &mut renderer);
                    clocked(1, began);
                    let began = Instant::now();
                    window.draw(&mut renderer, &theme, &style, Cursor::Unavailable);
                    cache = window.into_cache();
                    clocked(2, began);
                    let began = Instant::now();
                    let size = Size::new(WINDOW.width as u32, WINDOW.height as u32);
                    renderer.screenshot(size, 1.0, iced::Color::WHITE);
                    clocked(3, began);
                    count += 1;
                }
                if let Some(ask) = asks.pop_front() {
                    let began = Instant::now();
                    worker.answer(ask, &mut |answer| {
                        messages.push_back(Message::Told(Ok(answer)))
                    });
                    clocked(4, began);
                }
            }
            reruns.push(took);
        }
        let [
            update,
            layout,
            draw,
            paint,
            work,
        ] = [0, 1, 2, 3, 4].map(|at| middle(&reruns, at));
        println!(
            "table open {is_open}, list open {is_unfolded}: a rerun of {count} messages: update \
             {update:?}, view and layout {layout:?}, draw {draw:?}, paint {paint:?}, worker \
             {work:?}; {} drew it",
            renderer.name()
        );
    }
    Ok(())
}
