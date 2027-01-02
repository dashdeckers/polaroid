//! A gallery's figure under the cursor: a wheel and a drag ask for a part of it, and the point
//! under the cursor is said.

use iced::Point;
use polaroid_gui::card::gallery::Message::{Held, Left, Moved, Whole, Zoomed};
use polaroid_gui::{Editor, Message};
use polaroid_iced::theme::light;
use polaroid_work::{Answer, Ask, Extent, Hover, Worker};

use crate::gallery::{gallery, run, tell};
use crate::iced_tests::kit::shot;
use crate::{Result, after, answered, questions};

/// The middle of the picture, which is in its plot area.
const MIDDLE: Point = Point::new(0.5, 0.5);

/// Returns the view of the only picture that `asks` ask for.
fn view(asks: &[Ask]) -> Result<Option<Extent>> {
    match asks {
        [Ask::Picture { view, .. }] => Ok(*view),
        other => Err(format!("not one picture was asked for: {other:?}").into()),
    }
}

/// Returns what `worker` says of the whole figure of the first row of the plot of `editor`.
fn hover(
    editor: &Editor,
    worker: &mut Worker,
) -> Result<Hover> {
    let ask = Ask::Picture {
        frame: gallery(editor)?
            .frame
            .clone(),
        column: "plot".to_owned(),
        row: 0,
        view: None,
        size: Some([496, 285]),
    };
    let Answer::Picture(picture) = worker.answer(ask) else {
        return Err("no picture came".into());
    };
    Ok(picture
        .hover
        .ok_or("the picture says nothing")?)
}

#[test]
fn a_wheel_over_the_figure_asks_for_less_of_it_about_the_cursor_once_the_last_picture_came()
-> Result {
    let (mut editor, mut worker) = run()?;
    let [left, top, right, bottom] = hover(&editor, &mut worker)?.areas[0];
    let on = [
        (0.5 - left) / (right - left),
        (bottom - 0.5) / (bottom - top),
    ]
    .map(f64::from);
    assert_eq!(tell(&mut editor, Moved(MIDDLE))?, []);
    let asks = tell(&mut editor, Zoomed(1.0))?;
    let Some(Extent {
        x: Some(x),
        y: Some(y),
    }) = view(&asks)?
    else {
        return Err("a wheel in the plot is along both axes".into());
    };
    for ((from, to), on) in [x, y]
        .into_iter()
        .zip(on)
    {
        assert!(
            (to - from - 0.85).abs() < 1e-9,
            "a line of the wheel leaves 0.85 of an axis"
        );
        assert!(
            (from + on * (to - from) - on).abs() < 1e-9,
            "what is under the cursor stays"
        );
    }
    // the next view waits for the picture of this one, and is asked when that came
    assert_eq!(tell(&mut editor, Zoomed(1.0))?, []);
    let mut closer = Vec::new();
    for ask in asks {
        closer.extend(questions(
            editor.update(Message::Told(Ok(worker.answer(ask)))),
        ));
    }
    let x = view(&closer)?.and_then(|view| view.x);
    assert!(x.is_some_and(|(from, to)| (to - from - 0.85 * 0.85).abs() < 1e-9));
    answered(&mut editor, &mut worker, closer);
    assert!(gallery(&editor)?.is_zoomed);
    after(&mut editor, |window| {
        window.find("Show all")?;
        Ok(())
    })?;
    let asks = tell(&mut editor, Whole)?;
    assert_eq!((view(&asks)?, gallery(&editor)?.is_zoomed), (None, false));
    Ok(())
}

#[test]
fn a_drag_moves_the_figure_with_the_cursor_along_the_axes_it_was_held_on() -> Result {
    let (mut editor, mut worker) = run()?;
    let [left, top, right, bottom] = hover(&editor, &mut worker)?.areas[0];
    tell(&mut editor, Moved(MIDDLE))?;
    tell(&mut editor, Held(true))?;
    assert!(gallery(&editor)?.is_held);
    let asks = tell(&mut editor, Moved(Point::new(0.6, 0.5)))?;
    let by = f64::from(0.1 / (right - left));
    let moved = view(&asks)?.ok_or("a drag asks for a view")?;
    assert_eq!(
        moved.y, None,
        "an axis the cursor did not move along is left whole"
    );
    assert!(
        moved
            .x
            .is_some_and(|(from, to)| (from + by).abs() < 1e-6 && (to + by - 1.0).abs() < 1e-6)
    );
    answered(&mut editor, &mut worker, asks);
    tell(&mut editor, Held(false))?;
    assert_eq!(
        tell(&mut editor, Moved(MIDDLE))?,
        [],
        "a cursor that let go moves nothing"
    );
    // under the plot the cursor is on the horizontal axis alone, and it lets go where it leaves
    let asks = tell(&mut editor, Whole)?;
    answered(&mut editor, &mut worker, asks);
    let under = Point::new(0.5, (1.0 + bottom) / 2.0);
    tell(&mut editor, Moved(under))?;
    tell(&mut editor, Held(true))?;
    let aside = Point::new(0.6, under.y - (bottom - top) / 4.0);
    let moved = view(&tell(&mut editor, Moved(aside))?)?;
    assert!(moved.is_some_and(|view| view.x.is_some() && view.y.is_none()));
    tell(&mut editor, Left)?;
    assert!(!gallery(&editor)?.is_held);
    Ok(())
}

#[test]
fn the_point_nearest_the_cursor_is_said_under_the_figure_and_none_far_from_all() -> Result {
    let (mut editor, mut worker) = run()?;
    let said = hover(&editor, &mut worker)?;
    let (x, y, words) = said
        .points
        .get(1)
        .ok_or("the line has three points")?;
    assert_eq!(words, "x: 1, y: 3");
    tell(&mut editor, Moved(Point::new(x + 0.01, y + 0.01)))?;
    let near = (Point::new(*x, *y), words.clone());
    assert_eq!(gallery(&editor)?.said, Some(near));
    after(&mut editor, |window| {
        shot(window, &light(), "gui-zoom")?;
        window.find("x: 1, y: 3")?;
        Ok(())
    })?;
    tell(&mut editor, Moved(Point::new(x + 0.1, y + 0.2)))?;
    assert_eq!(gallery(&editor)?.said, None);
    Ok(())
}

#[test]
fn a_move_over_the_figure_changes_the_point_that_is_said_and_nothing_else_is_made_anew() -> Result {
    let (mut editor, mut worker) = run()?;
    let points = hover(&editor, &mut worker)?.points;
    tell(&mut editor, Moved(MIDDLE))?;
    // what is made anew stands at another address
    let made = editor
        .shown()
        .frames
        .as_ptr();
    for (x, y, words) in points {
        assert_eq!(tell(&mut editor, Moved(Point::new(x, y)))?, []);
        let said = Some((Point::new(x, y), words));
        assert_eq!(gallery(&editor)?.said, said);
    }
    assert_eq!(
        editor
            .shown()
            .frames
            .as_ptr(),
        made
    );
    Ok(())
}
