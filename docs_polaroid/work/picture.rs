//! A picture: of one row of a frame that has a column of them, drawn for that row alone.

use polaroid_core::FrameId;
use polaroid_trust::User;
use polaroid_work::{Answer, Ask, Extent, Picture, Want, Worker};
use serde_json::{Value, json};

use super::{Result, Scratch, answer, collected, frame};

/// The signature that a PNG starts with.
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Returns a file of two rows of lists and a plot of each, by itself and inside a group; the
/// second row cannot be drawn, as its `y` is shorter than its `x`.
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
    let inside = json!({ "nodes": [
        { "id": "rows", "block": "input" },
        { "id": "plot", "block": "plot", "inputs": ["rows/frame"], "args": args },
        { "id": "frame", "block": "output", "inputs": ["plot/frame"] },
    ] });
    json!({ "groups": { "drawn": inside }, "nodes": [
        { "id": "rows", "block": "table", "inputs": [], "args": { "rows": table } },
        { "id": "plot", "block": "plot", "inputs": ["rows/frame"], "args": args },
        { "id": "card", "block": "drawn", "inputs": ["rows/frame"] },
    ] })
}

/// Returns a worker that knows the block `plot`, after it collected both plots of `file()`
/// without their column of pictures.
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
            frames.extend(["plot", "card/plot"].map(|node| Want {
                frame: FrameId::new(node.into(), "frame"),
                without: vec!["plot".to_owned()],
            }));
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

/// Returns what `worker` answers when asked for the whole picture of `row` of `column`.
fn picture(
    worker: &mut Worker,
    column: &str,
    row: usize,
) -> Result<Picture> {
    viewed(worker, "plot/frame", column, row, None)
}

/// Returns what `worker` answers when asked for the picture of `row` of `column` of the frame
/// `of` in `view`.
fn viewed(
    worker: &mut Worker,
    of: &str,
    column: &str,
    row: usize,
    view: Option<Extent>,
) -> Result<Picture> {
    let ask = Ask::Picture {
        frame: frame(of)?,
        column: column.to_owned(),
        row,
        view,
        size: None,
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

#[test]
fn a_picture_is_drawn_in_the_view_asked_and_says_where_its_panels_and_points_are() -> Result {
    let scratch = Scratch::new()?;
    let mut worker = drawing(&scratch)?;
    let said = |picture: &Picture| -> Vec<String> {
        picture
            .hover
            .iter()
            .flat_map(|hover| &hover.points)
            .map(|(_, _, words)| words.clone())
            .collect()
    };
    let whole = picture(&mut worker, "plot", 0)?;
    assert_eq!(said(&whole), ["x: 0, y: 1", "x: 1, y: 2"]);
    let areas = whole
        .hover
        .as_ref()
        .map(|hover| hover.areas.len());
    assert_eq!((whole.view, areas), (None, Some(1)));
    let left = Extent {
        x: Some((0.0, 0.5)),
        y: None,
    };
    let half = viewed(&mut worker, "plot/frame", "plot", 0, Some(left))?;
    assert_eq!(
        (half.view, said(&half)),
        (Some(left), vec!["x: 0, y: 1".to_owned()])
    );
    assert!(half.bytes.is_ok() && half.bytes != whole.bytes);
    // a node inside a group is asked by its path, and draws the view as any other
    let inside = viewed(&mut worker, "card/plot/frame", "plot", 0, Some(left))?;
    assert_eq!((inside.view, said(&inside)), (half.view, said(&half)));
    Ok(())
}

#[test]
fn a_picture_is_drawn_as_large_as_asked_whatever_size_its_args_say() -> Result {
    let scratch = Scratch::new()?;
    let mut worker = drawing(&scratch)?;
    let ask = Ask::Picture {
        frame: frame("plot/frame")?,
        column: "plot".to_owned(),
        row: 0,
        view: None,
        size: Some([500, 260]),
    };
    let Answer::Picture(drawn) = answer(&mut worker, ask)? else {
        return Err("no picture came".into());
    };
    assert_eq!(drawn.size, Some([500, 260]));
    // a PNG says how wide and tall it is after its first sixteen bytes: two pixels to each
    let sides = [0, 0, 3, 232, 0, 0, 2, 8];
    assert_eq!(
        drawn
            .bytes?
            .get(16..24),
        Some(&sides[..])
    );
    Ok(())
}
