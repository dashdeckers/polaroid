//! The gallery of a plot: the figure of the row shown, asked of the runner one at a time.

use std::time::Duration;

use iced::{Color, Theme};
use polaroid_gui::card::gallery::Message::{Play, Row, Save};
use polaroid_gui::theme::tile::PAD;
use polaroid_gui::{Command, Deed, Editor, Gallery, Key, Message, Mode, PACE, Picture, card};
use polaroid_iced::View;
use polaroid_iced::theme::{DARK, LIGHT, dark, light};
use polaroid_work::{Ask, Worker};
use serde_json::{Value, json};

use crate::card::control;
use crate::iced_tests::kit::{drag, is_alike, shot, simulator};
use crate::mode::{says, then};
use crate::{Result, SOUND, after, answered, at_sound, document, press, questions};

/// Returns a file of two rows of lists and a kept plot of each, laid open; the second row
/// cannot be drawn, as its `y` is shorter than its `x`.
fn file() -> Value {
    let table = json!([
        { "x": [0.0, 1.0, 2.0], "y": [1.0, 3.0, 2.0] },
        { "x": [0.0, 1.0, 2.0], "y": [1.0] },
    ]);
    let args = json!({
        "figures": "row",
        "layers": [{ "mark": "line", "x": { "Column": "x" }, "y": { "Column": "y" } }],
        "width": 300, "height": 200, "format": "png",
    });
    let ui = at_sound(json!({ "open": true, "w": 520, "h": 520 }));
    json!({
        "nodes": [
            { "id": "rows", "block": "table", "inputs": [], "args": { "rows": table },
              "ui": { "x": 700, "y": 20 } },
            { "id": "plot", "block": "plot", "inputs": ["rows/frame"], "args": args, "ui": ui },
        ],
        "keep": ["plot/frame"],
    })
}

/// Returns the editor of the file `fields` before a Run, and the worker that knows `plot`.
fn told(fields: Value) -> Result<(Editor, Worker)> {
    let (mut editor, deeds) = Editor::open(document(fields)?, None, Vec::new());
    editor.update(Message::View(View::default()));
    editor.update(Message::Command(Command::Names));
    let blocks = [
        polaroid_builtins::blocks(),
        polaroid_plot::blocks(),
    ]
    .concat();
    let mut worker = Worker::new(blocks, Err("no user".to_owned()));
    answered(&mut editor, &mut worker, questions(deeds));
    Ok((editor, worker))
}

/// Returns what `told` does of `file()`.
pub(crate) fn checked() -> Result<(Editor, Worker)> {
    told(file())
}

/// Returns the editor of the file `fields` after a Run, and the worker that knows `plot`.
fn ran(fields: Value) -> Result<(Editor, Worker)> {
    let (mut editor, mut worker) = told(fields)?;
    let asks = questions(editor.update(Message::Command(Command::Run)));
    answered(&mut editor, &mut worker, asks);
    Ok((editor, worker))
}

/// Returns what `ran` does of `file()`.
pub(crate) fn run() -> Result<(Editor, Worker)> {
    ran(file())
}

/// Returns a file of two kept plots laid open: `one` of a single row, and `many`, the last, of 20.
fn pair() -> Value {
    let mut fields = file();
    let row = json!({ "x": [0.0, 1.0, 2.0], "y": [1.0, 3.0, 2.0] });
    fields["nodes"][0]["args"]["rows"] = json!(vec![row; 20]);
    let mut many = fields["nodes"][1].take();
    many["id"] = json!("many");
    let mut one = many.clone();
    (one["id"], one["inputs"], one["ui"]["x"]) = (json!("one"), json!(["first/frame"]), json!(700));
    let first = json!({ "id": "first", "block": "limit", "inputs": ["rows/frame"],
                        "args": { "n": 1 }, "ui": { "x": 700, "y": 600 } });
    fields["nodes"] = json!([
        fields["nodes"][0],
        first,
        one,
        many
    ]);
    fields["keep"] = json!(["one/frame", "many/frame"]);
    fields
}

/// Returns the key of the card of the plot of `editor`.
fn plot(editor: &Editor) -> Result<Key> {
    let keys = &editor.shown().cards;
    Ok(*keys
        .keys()
        .last()
        .ok_or("the file has cards")?)
}

/// Tells `editor` that `message` happened on the gallery of its plot: returns what it asks.
pub(crate) fn tell(
    editor: &mut Editor,
    message: card::gallery::Message,
) -> Result<Vec<Ask>> {
    let on = card::Message::Gallery(message);
    Ok(questions(editor.update(Message::Card(plot(editor)?, on))))
}

/// Returns the figure that Save on the gallery of `editor` has written, and its name, if any.
fn figure(editor: &mut Editor) -> Result<Option<(String, Vec<u8>)>> {
    let save = card::Message::Gallery(Save);
    let deeds = editor.update(Message::Card(plot(editor)?, save));
    Ok(deeds
        .into_iter()
        .find_map(|deed| match deed {
            Deed::Write(name, bytes) => Some((name, bytes)),
            _ => None,
        }))
}

/// Returns the gallery of the plot of `editor`.
pub(crate) fn gallery(editor: &Editor) -> Result<&Gallery> {
    let gallery = editor
        .shown()
        .cards
        .values()
        .find_map(|card| {
            card.gallery
                .as_ref()
        });
    Ok(gallery.ok_or("the plot has no gallery")?)
}

#[test]
fn a_plot_is_collected_without_its_pictures_and_its_gallery_shows_the_figure_of_the_first_row()
-> Result {
    let (mut editor, mut worker) = checked()?;
    assert!(
        gallery(&editor)?
            .rows
            .is_err()
    );
    let asks = questions(editor.update(Message::Command(Command::Run)));
    let without: Vec<_> = asks
        .iter()
        .filter_map(|ask| match ask {
            Ask::Collect { frames, .. } => Some(frames),
            _ => None,
        })
        .flatten()
        .map(|want| {
            (
                want.frame
                    .to_string(),
                want.without.clone(),
            )
        })
        .collect();
    assert_eq!(
        without,
        [("plot/frame".to_owned(), vec!["plot".to_owned()])]
    );
    answered(&mut editor, &mut worker, asks);
    let shown = gallery(&editor)?;
    assert_eq!((&shown.rows, shown.row, shown.is_old), (&Ok(2), 0, false));
    // drawn for the room its card has, not as large as its args say
    assert!(matches!(shown.picture, Some(Ok(Picture::Pixels(_, tall))) if tall == 285.0 / 496.0));
    Ok(())
}

#[test]
fn a_gallery_without_a_figure_says_why() -> Result {
    let run = "No figure yet: a Run gives the rows it is drawn of.";
    let mut fields = file();
    fields["keep"] = json!([]);
    let (mut editor, mut worker) = ran(fields)?;
    assert!(says(
        &editor,
        "No figure yet: this plot is not kept. The small table beside its name keeps it."
    ));
    let asks = press(&mut editor, &[control(SOUND, 0)]);
    answered(&mut editor, &mut worker, asks);
    assert!(says(&editor, run));
    // the plot is left out by the stop of the node it reads
    let rows = editor.shown().cards[0].clone();
    let left_out = "No figure: a Run leaves this plot out, as `rows` is stopped.";
    for (is_stopped, why) in [(true, left_out), (false, run)] {
        let asks = questions(editor.update(Message::Edit(rows.set("/ui/stopped", is_stopped))));
        answered(&mut editor, &mut worker, asks);
        assert!(says(&editor, why), "{why}");
    }
    let layer = Some(json!({ "Column": "z" }));
    let missing = editor.shown().cards[&plot(&editor)?].put("/args/layers/0/y", layer);
    for message in [
        Message::Edit(missing),
        Message::Command(Command::Run),
    ] {
        let asks = questions(editor.update(message));
        answered(&mut editor, &mut worker, asks);
    }
    assert!(says(
        &editor,
        "No figure: its rows could not be made, and the card says why above."
    ));
    let mut fields = file();
    let none = json!({ "id": "none", "block": "limit", "inputs": ["rows/frame"],
                       "args": { "n": 0 }, "ui": { "x": 700, "y": 600 } });
    let mut plot = fields["nodes"][1].take();
    plot["inputs"] = json!(["none/frame"]);
    fields["nodes"] = json!([fields["nodes"][0], none, plot]);
    let (editor, _) = ran(fields)?;
    assert!(says(
        &editor,
        "No rows reach this plot: there is nothing to draw."
    ));
    // the figure of the first row is asked and did not come
    let (mut editor, mut worker) = checked()?;
    let mut asks = questions(editor.update(Message::Command(Command::Run)));
    editor.update(Message::Told(Ok(worker.answer(asks.remove(0)))));
    assert!(says(&editor, "The figure is being drawn."));
    Ok(())
}

#[test]
fn a_gallery_without_a_figure_is_one_line_and_the_form_has_its_room() -> Result {
    let (editor, _) = checked()?;
    let mut window = simulator(editor.view());
    let said = window
        .find("No figure yet: a Run gives the rows it is drawn of.")?
        .bounds();
    // nothing lies between it and the lower edge of what the card holds
    assert!(said.y + said.height > SOUND.1 + 520.0 - PAD - 1.0);
    // no line of a form of three lines shows these
    for line in ["layers", "mark"] {
        assert!(
            window
                .find(line)?
                .visible_bounds()
                .is_some(),
            "{line}"
        );
    }
    let (ran, _) = run()?;
    let layers = simulator(ran.view()).find("layers")?;
    assert!(
        layers
            .visible_bounds()
            .is_none()
    );
    Ok(())
}

#[test]
fn the_slider_of_a_gallery_shows_another_row_and_one_that_cannot_be_drawn_says_why() -> Result {
    let (mut editor, mut worker) = run()?;
    after(&mut editor, |window| {
        shot(window, &light(), "gui-gallery")?;
        window.find("1 of 2")?;
        Ok(())
    })?;
    let asks = tell(&mut editor, Row(1))?;
    let asked = Ask::Picture {
        frame: gallery(&editor)?
            .frame
            .clone(),
        column: "plot".to_owned(),
        row: 1,
        view: None,
        size: Some([496, 285]),
    };
    assert_eq!(asks, [asked]);
    // until it comes the row has no picture, and it is asked for once
    assert_eq!(gallery(&editor)?.picture, None);
    assert_eq!(editor.update(Message::Command(Command::Help)), []);
    answered(&mut editor, &mut worker, asks);
    let why = match &gallery(&editor)?.picture {
        Some(Err(why)) => why,
        other => return Err(format!("the row was drawn: {other:?}").into()),
    };
    assert!(why.contains("lists of other lengths"), "{why}");
    // the first row is held still, so going back to it asks nothing
    assert_eq!(tell(&mut editor, Row(0))?, []);
    assert!(matches!(gallery(&editor)?.picture, Some(Ok(_))));
    Ok(())
}

#[test]
fn a_gallery_asks_for_one_figure_at_a_time_and_passes_over_the_rows_between() -> Result {
    let (mut editor, mut worker) = ran(pair())?;
    // the slider ends 8 points before the words, and is about 140 wide
    let asks = after(&mut editor, |window| {
        let says = window
            .find("1 of 20")?
            .bounds();
        let at = |back: f32| (says.x - back, says.center_y());
        drag(window, at(110.0), &[at(80.0), at(50.0), at(20.0)], true);
        Ok(())
    })?;
    let row = editor.shown().cards[&plot(&editor)?]
        .gallery
        .as_ref()
        .map(|gallery| gallery.row);
    // the first row the handle came to is on its way, and those after it are not asked
    assert!(
        matches!(asks.as_slice(), [Ask::Picture { row: first, .. }] if Some(*first) < row),
        "{asks:?}"
    );
    let next = then(&mut editor, &mut worker, asks);
    assert!(
        matches!(next.as_slice(), [Ask::Picture { row: last, .. }] if Some(*last) == row),
        "{next:?}"
    );
    assert_eq!(then(&mut editor, &mut worker, next), []);
    Ok(())
}

#[test]
fn the_window_holds_the_newest_sixteen_figures_of_each_plot() -> Result {
    let (mut editor, mut worker) = ran(pair())?;
    let one = gallery(&editor)?
        .picture
        .clone();
    assert!(matches!(one, Some(Ok(_))));
    tell(&mut editor, Play(true))?;
    for row in 1..20 {
        let (frame, shown) = editor
            .steps()
            .ok_or("the figure shown came")?;
        let asks = questions(editor.update(Message::Stepped(frame, shown)));
        assert!(
            matches!(asks.as_slice(), [Ask::Picture { row: asked, .. }] if *asked == row),
            "{asks:?}"
        );
        // no figure of the other plot is asked anew
        assert_eq!(then(&mut editor, &mut worker, asks), []);
    }
    assert_eq!(gallery(&editor)?.picture, one);
    // of its own the newest are held, and the first is not
    assert_eq!(tell(&mut editor, Row(4))?, []);
    assert!(matches!(
        tell(&mut editor, Row(0))?.as_slice(),
        [Ask::Picture { row: 0, .. }]
    ));
    Ok(())
}

#[test]
fn the_newest_figure_held_stands_in_the_place_of_one_that_is_on_its_way() -> Result {
    let (mut editor, mut worker) = run()?;
    // whether a line of the form under those a figure leaves in sight is in sight
    let is_seen = |editor: &Editor| -> Result<bool> {
        let layers = simulator(editor.view()).find("layers")?;
        Ok(layers
            .visible_bounds()
            .is_some())
    };
    assert!(!is_seen(&editor)?);
    let asks = tell(&mut editor, Row(1))?;
    assert!(gallery(&editor)?.is_faded && !says(&editor, "The figure is being drawn."));
    assert!(!is_seen(&editor)?);
    // nor does what cannot be drawn give its place away
    answered(&mut editor, &mut worker, asks);
    assert!(!is_seen(&editor)?);
    Ok(())
}

#[test]
fn a_press_on_a_gallery_is_its_own_so_its_slider_is_dragged_and_its_card_is_not() -> Result {
    let (mut editor, _) = run()?;
    let lies = editor
        .document()
        .nodes[1]
        .ui
        .clone();
    // beside what says the row nothing takes a press, and on its other side is the slider
    let asks = after(&mut editor, |window| {
        let says = window
            .find("1 of 2")?
            .bounds();
        let beside = (says.x + says.width + 30.0, says.center_y());
        drag(window, beside, &[(beside.0 + 90.0, beside.1 + 40.0)], true);
        drag(window, (says.x - 30.0, beside.1), &[], true);
        Ok(())
    })?;
    assert_eq!(
        editor
            .document()
            .nodes[1]
            .ui,
        lies
    );
    assert!(
        matches!(asks.as_slice(), [Ask::Picture { row: 1, .. }]),
        "{asks:?}"
    );
    Ok(())
}

#[test]
fn a_figure_of_an_older_file_is_shown_faded_until_the_next_run_draws_it_anew() -> Result {
    let (mut editor, mut worker) = run()?;
    let card = editor
        .shown()
        .cards
        .values()
        .last()
        .ok_or("the file has cards")?;
    let asks = questions(editor.update(Message::Edit(card.put("/args/width", Some(json!(400))))));
    answered(&mut editor, &mut worker, asks);
    let old = gallery(&editor)?.clone();
    assert!(old.is_faded);
    let asks = questions(editor.update(Message::Command(Command::Run)));
    answered(&mut editor, &mut worker, asks);
    let shown = gallery(&editor)?;
    assert!(!shown.is_old);
    assert!(
        shown
            .picture
            .is_some()
            && shown.picture != old.picture
    );
    Ok(())
}

#[test]
fn in_live_the_figure_held_is_not_faded_while_the_next_is_on_its_way() -> Result {
    let (mut editor, mut worker) = run()?;
    let asks = questions(editor.update(Message::Mode(Mode::Live)));
    answered(&mut editor, &mut worker, asks);
    let card = editor
        .shown()
        .cards
        .values()
        .last()
        .ok_or("the file has cards")?;
    let asks = questions(editor.update(Message::Edit(card.put("/args/width", Some(json!(400))))));
    let old = gallery(&editor)?.clone();
    assert!(
        old.is_old
            && !old.is_faded
            && old
                .picture
                .is_some()
    );
    // and it is the next once that came, with nothing shown in its place in between
    answered(&mut editor, &mut worker, asks);
    let shown = gallery(&editor)?;
    assert!(
        shown
            .picture
            .is_some()
            && shown.picture != old.picture
    );
    assert!(!shown.is_old);
    Ok(())
}

#[test]
fn in_live_the_figure_below_a_stop_is_faded_once_it_is_old() -> Result {
    for is_stopped in [false, true] {
        let (mut editor, mut worker) = run()?;
        let asks = questions(editor.update(Message::Mode(Mode::Live)));
        answered(&mut editor, &mut worker, asks);
        let stop = editor.shown().cards[0].set("/ui/stopped", is_stopped);
        let asks = questions(editor.update(Message::Edit(stop)));
        answered(&mut editor, &mut worker, asks);
        // a stop alone makes nothing old
        assert!(!gallery(&editor)?.is_faded);
        let card = &editor.shown().cards[&plot(&editor)?];
        editor.update(Message::Edit(card.put("/args/width", Some(json!(400)))));
        let old = gallery(&editor)?;
        assert!(old.is_old);
        assert_eq!(old.is_faded, is_stopped);
    }
    Ok(())
}

#[test]
fn a_figure_is_drawn_for_the_room_its_card_has_and_anew_once_the_card_is_resized() -> Result {
    let (mut editor, mut worker) = run()?;
    let card = editor
        .shown()
        .cards
        .values()
        .last()
        .ok_or("the file has cards")?;
    // the card is 100 wider, and so is the figure asked for: nothing is collected for it
    let asks = questions(editor.update(Message::Edit(card.put("/ui/w", Some(json!(620))))));
    let wider = Some([596, 285]);
    assert!(
        matches!(asks.as_slice(), [.., Ask::Picture { size, .. }] if *size == wider),
        "{asks:?}"
    );
    assert!(
        !asks
            .iter()
            .any(|ask| matches!(ask, Ask::Collect { .. }))
    );
    answered(&mut editor, &mut worker, asks);
    let shown = gallery(&editor)?;
    assert!(matches!(shown.picture, Some(Ok(Picture::Pixels(_, tall))) if tall == 285.0 / 596.0));
    Ok(())
}

#[test]
fn beside_live_stands_how_many_reruns_a_second_it_manages_from_a_change_to_its_last_picture()
-> Result {
    let (mut editor, mut worker) = run()?;
    let at = |editor: &mut Editor, millis| editor.clocked(Duration::from_millis(millis));
    let asks = questions(editor.update(Message::Mode(Mode::Live)));
    answered(&mut editor, &mut worker, asks);
    at(&mut editor, 0);
    assert_eq!(editor.rate(), None);
    let card = editor
        .shown()
        .cards
        .values()
        .last()
        .ok_or("the file has cards")?;
    let check = questions(editor.update(Message::Edit(card.put("/args/width", Some(json!(400))))));
    at(&mut editor, 1000);
    let collect = then(&mut editor, &mut worker, check);
    at(&mut editor, 1010);
    // the collect came, and the rerun is not over while a picture of it is on its way
    let rest = then(&mut editor, &mut worker, collect);
    at(&mut editor, 1030);
    assert!(matches!(rest.as_slice(), [.., Ask::Picture { .. }]));
    assert_eq!(editor.rate(), None);
    answered(&mut editor, &mut worker, rest);
    at(&mut editor, 1100);
    assert!(says(&editor, "10/s"));
    after(&mut editor, |window| {
        shot(window, &light(), "gui-rate")?;
        Ok(())
    })?;
    // the rate is the mean of the newest reruns, and stands while nothing reruns
    let card = editor
        .shown()
        .cards
        .values()
        .last()
        .ok_or("the file has cards")?;
    let asks = questions(editor.update(Message::Edit(card.put("/args/width", Some(json!(300))))));
    at(&mut editor, 5000);
    answered(&mut editor, &mut worker, asks);
    at(&mut editor, 5300);
    assert!(says(&editor, "5/s"));
    at(&mut editor, 9000);
    assert!(says(&editor, "5/s"));
    // no other mode reruns by itself, so none has a rate
    editor.update(Message::Mode(Mode::Manual));
    assert!(
        editor
            .rate()
            .is_none()
            && !says(&editor, "5/s")
    );
    Ok(())
}

#[test]
fn a_gallery_that_plays_steps_once_the_figure_shown_came_and_from_the_last_row_to_the_first()
-> Result {
    let (mut editor, mut worker) = run()?;
    assert_eq!(editor.steps(), None);
    tell(&mut editor, Play(true))?;
    let frame = gallery(&editor)?
        .frame
        .clone();
    assert!(gallery(&editor)?.is_playing && PACE.as_millis() > 0);
    assert_eq!(editor.steps(), Some((frame.clone(), 0)));
    // a step that is told of another row than the one shown is of an older wait
    editor.update(Message::Stepped(frame.clone(), 1));
    assert_eq!(gallery(&editor)?.row, 0);
    let asks = questions(editor.update(Message::Stepped(frame.clone(), 0)));
    assert_eq!((gallery(&editor)?.row, editor.steps()), (1, None));
    answered(&mut editor, &mut worker, asks);
    assert_eq!(editor.steps(), Some((frame.clone(), 1)));
    editor.update(Message::Stepped(frame.clone(), 1));
    assert_eq!(gallery(&editor)?.row, 0);
    tell(&mut editor, Play(false))?;
    assert_eq!(editor.steps(), None);
    Ok(())
}

#[test]
fn the_figure_shown_is_saved_as_the_bytes_that_came_under_the_id_and_the_row_of_its_node() -> Result
{
    let (mut editor, mut worker) = run()?;
    let (name, bytes) = figure(&mut editor)?.ok_or("the gallery shows a figure")?;
    assert_eq!(name, "plot-1.png");
    assert!(bytes.starts_with(b"\x89PNG"));
    // a row that cannot be drawn has no figure to save
    let asks = tell(&mut editor, Row(1))?;
    answered(&mut editor, &mut worker, asks);
    assert_eq!(figure(&mut editor)?, None);
    Ok(())
}

#[test]
fn a_figure_is_paper_and_in_the_dark_scheme_it_has_a_thin_outline() -> Result {
    let (mut editor, _) = run()?;
    // the left edge of the figure, at a third of its height from its foot
    let left = SOUND.0 + PAD;
    let up = SOUND.1 + 520.0 - PAD - card::gallery::UNDER - 95.0;
    let is_lined = |editor: &Editor, theme: &Theme, line: Color, name: &str| -> Result<bool> {
        let shot = shot(&mut simulator(editor.view()), theme, name)?;
        Ok([0.0, 1.0, 2.0]
            .iter()
            .any(|x| is_alike(shot.at(left + x, up), line)))
    };
    assert!(!is_lined(
        &editor,
        &light(),
        LIGHT.outline,
        "gui-figure-light"
    )?);
    let saved = figure(&mut editor)?;
    assert_eq!(editor.update(Message::Command(Command::Scheme)), []);
    assert!(is_lined(&editor, &dark(), DARK.outline, "gui-figure-dark")?);
    assert_eq!(figure(&mut editor)?, saved);
    Ok(())
}

#[test]
fn the_newest_figure_held_of_a_plot_lies_on_its_plate_also_once_the_card_is_a_tile() -> Result {
    let (mut editor, _) = run()?;
    let card = |editor: &Editor| {
        let cards = &editor.shown().cards;
        cards
            .values()
            .last()
            .cloned()
            .ok_or("the file has cards")
    };
    let open = card(&editor)?;
    assert!(open.thumb.is_some());
    editor.update(Message::Edit(open.set("/ui/open", false)));
    let tile = card(&editor)?;
    assert!(
        tile.gallery
            .is_none()
            && tile.thumb == open.thumb
    );
    after(&mut editor, |window| {
        shot(window, &light(), "gui-gallery-tile")?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn beside_run_stands_how_long_the_newest_run_of_all_took_to_its_last_picture() -> Result {
    let (mut editor, mut worker) = run()?;
    let at = |editor: &mut Editor, millis| editor.clocked(Duration::from_millis(millis));
    at(&mut editor, 0);
    assert_eq!(editor.took(), None);
    let card = editor
        .shown()
        .cards
        .values()
        .last()
        .ok_or("the file has cards")?;
    let check = questions(editor.update(Message::Edit(card.put("/args/width", Some(json!(400))))));
    answered(&mut editor, &mut worker, check);
    let collect = questions(editor.update(Message::Command(Command::Run)));
    at(&mut editor, 1000);
    // the collect came, and the Run is not over while a picture of it is on its way
    let rest = then(&mut editor, &mut worker, collect);
    at(&mut editor, 2000);
    assert_eq!(editor.took(), None);
    answered(&mut editor, &mut worker, rest);
    at(&mut editor, 2250);
    assert!(says(&editor, "1.25s"));
    // it stands in Live too, whose reruns are counted by themselves
    let asks = questions(editor.update(Message::Mode(Mode::Live)));
    answered(&mut editor, &mut worker, asks);
    at(&mut editor, 9000);
    assert!(
        says(&editor, "1.25s")
            && editor
                .rate()
                .is_none()
    );
    Ok(())
}
