//! A picture: of one row of a frame that has a column of them, drawn for that row alone.

use polaroid_core::FrameId;
use polaroid_trust::User;
use polaroid_work::{Answer, Ask, Picture, Want, Worker};
use serde_json::{Value, json};

use super::{Result, Scratch, answer, collected, frame};

/// The signature that a PNG starts with.
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Returns a file of two rows of lists and a plot of each; the second row cannot be drawn, as
/// its `y` is shorter than its `x`.
fn file() -> Value {
    let table = json!([
        { "x": [0.0, 1.0], "y": [1.0, 2.0] },
        { "x": [0.0, 1.0, 2.0], "y": [1.0] },
    ]);
    let args = json!({
        "figures": "row",
        "layers": [{ "mark": "line", "x": { "Column": "x" }, "y": { "Column": "y" } }],
        "width": 300, "height": 200, "format": "png",
    });
    json!({ "nodes": [
        { "id": "rows", "block": "table", "inputs": [], "args": { "rows": table } },
        { "id": "plot", "block": "plot", "inputs": ["rows/frame"], "args": args },
    ] })
}

/// Returns a worker that knows the block `plot`, after it collected the plot of `file()`
/// without its column of pictures.
fn drawing(scratch: &Scratch) -> Result<Worker> {
    let user = User::new(
        Some(
            scratch
                .path("user")
                .into(),
        ),
        None,
        None,
    )?;
    let blocks = [
        polaroid_builtins::blocks(),
        polaroid_plot::blocks(),
    ]
    .concat();
    let mut worker = Worker::new(blocks, Ok(user));
    let collected = collected(&mut worker, file(), &[], |ask| {
        if let Ask::Collect { frames, .. } = ask {
            frames.push(Want {
                frame: FrameId::new("plot".into(), "frame"),
                without: vec!["plot".to_owned()],
            });
        }
    })?;
    assert!(
        collected
            .frames
            .iter()
            .all(|head| head.is_ok())
    );
    Ok(worker)
}

/// Returns what `worker` answers when asked for the picture of `row` of `column` of the plot.
fn picture(
    worker: &mut Worker,
    column: &str,
    row: usize,
) -> Result<Picture> {
    let ask = Ask::Picture {
        frame: frame("plot/frame")?,
        column: column.to_owned(),
        row,
        view: None,
    };
    match answer(worker, ask)? {
        Answer::Picture(picture) => Ok(picture),
        other => Err(format!("no picture came: {other:?}").into()),
    }
}

#[test]
fn the_picture_of_a_row_is_drawn_for_that_row_alone_though_another_cannot_be_drawn() -> Result {
    let scratch = Scratch::new()?;
    let mut worker = drawing(&scratch)?;
    let first = picture(&mut worker, "plot", 0)?;
    assert_eq!((first.revision, first.row), (7, 0));
    assert!(
        first
            .bytes
            .is_ok_and(|bytes| bytes.starts_with(PNG))
    );
    Ok(())
}

#[test]
fn a_row_that_cannot_be_drawn_says_why_in_place_of_its_picture() -> Result {
    let scratch = Scratch::new()?;
    let mut worker = drawing(&scratch)?;
    let why = picture(&mut worker, "plot", 1)?
        .bytes
        .err()
        .ok_or("the row was drawn")?;
    assert!(
        why.contains("this has lists of other lengths than `/layers/0/x`"),
        "{why}"
    );
    let none = [
        picture(&mut worker, "plot", 2)?.bytes,
        picture(&mut worker, "x", 0)?.bytes,
    ];
    assert_eq!(none[0], Err("there is no row 2".to_owned()));
    assert!(matches!(&none[1], Err(why) if why.contains("`x` holds no pictures")));
    Ok(())
}
