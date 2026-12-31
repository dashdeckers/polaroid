//! The folds of a form: the fields that are set, the rest of an object, and a line folded away.

use polaroid_gui::{Command, Editor, Fold, Form, Listed, Message, Of, Turn, card};
use polaroid_iced::theme::light;
use polaroid_work::Worker;
use serde_json::{Value, json};

use crate::iced_tests::kit::shot;
use crate::{Result, after, answered, at_sound, document, questions};

/// Returns the editor of a table and the node `block` with `args` that reads `inputs`, laid
/// open, once a worker checked it.
pub(crate) fn open(
    block: &str,
    inputs: Value,
    args: Value,
) -> Result<Editor> {
    let ui = at_sound(json!({ "open": true, "w": 520, "h": 540 }));
    let table = json!([{ "x": [0.0, 1.0], "y": [1.0, 3.0] }]);
    let file = json!({ "nodes": [
        { "id": "rows", "block": "table", "inputs": [], "args": { "rows": table },
          "ui": { "x": 700, "y": 20 } },
        { "id": "open", "block": block, "inputs": inputs, "args": args, "ui": ui },
    ] });
    let (mut editor, deeds) = Editor::open(document(file)?, None, Vec::new());
    editor.update(Message::Command(Command::Names));
    let blocks = [
        polaroid_builtins::blocks(),
        polaroid_plot::blocks(),
    ]
    .concat();
    let mut worker = Worker::new(blocks, Err("no user".to_owned()));
    answered(&mut editor, &mut worker, questions(deeds));
    Ok(editor)
}

/// Returns the editor of a plot of the one `layer`.
fn plot(layer: Value) -> Result<Editor> {
    let args = json!({ "figures": "row", "layers": [layer], "width": 300, "format": "png" });
    open("plot", json!(["rows/frame"]), args)
}

/// Returns a layer that draws a line of `y` over `x`.
fn line() -> Value {
    json!({ "mark": "line", "x": { "Column": "x" }, "y": { "Column": "y" } })
}

/// Returns the form of the plot of `editor`.
fn form(editor: &Editor) -> Result<&Form> {
    let cards = &editor.shown().cards;
    let plot = cards
        .values()
        .last()
        .ok_or("the file has cards")?;
    Ok(&plot.form)
}

/// Returns what the form of the plot of `editor` lists: where the field of each line lies,
/// and the word of its group in place of that for the head of one.
fn lines(editor: &Editor) -> Result<Vec<String>> {
    let form = form(editor)?;
    let lines = form
        .lines
        .iter()
        .filter_map(|listed| {
            let field = form
                .fields
                .get(listed.row)?;
            match listed.is_head {
                true => field
                    .look
                    .group
                    .clone(),
                false => Some(
                    field
                        .at
                        .as_str()
                        .to_owned(),
                ),
            }
        });
    Ok(lines.collect())
}

/// Returns the line of the plot of `editor` that is `of` a field or a group.
fn listed<'a>(
    editor: &'a Editor,
    of: &Of,
) -> Result<&'a Listed> {
    let form = form(editor)?;
    let (Of::Field(at) | Of::Group(at)) = of;
    let is_head = matches!(of, Of::Group(_));
    let line = form
        .lines
        .iter()
        .find(|listed| {
            let field = form
                .fields
                .get(listed.row);
            listed.is_head == is_head && field.is_some_and(|field| &field.at == at)
        });
    Ok(line.ok_or("the form lists the line")?)
}

/// Chooses `turn` of the line of the last card of `editor` that is `of` this, or no more.
pub(crate) fn turn(
    editor: &mut Editor,
    of: Of,
    turn: Turn,
    is_on: bool,
) -> Result {
    let cards = &editor.shown().cards;
    let key = *cards
        .keys()
        .last()
        .ok_or("the file has cards")?;
    let chosen = card::Message::Fold(of, turn, is_on);
    editor.update(Message::Card(key, chosen));
    Ok(())
}

/// Returns the line of the field at this pointer.
fn field(at: &str) -> Of {
    Of::Field(at.into())
}

/// Returns the head of the group whose first field is at this pointer.
fn group(at: &str) -> Of {
    Of::Group(at.into())
}

/// Returns whether the form of the plot of `editor` lists the field at this pointer.
fn lists(
    editor: &Editor,
    at: &str,
) -> Result<bool> {
    Ok(lines(editor)?
        .iter()
        .any(|line| line == at))
}

#[test]
fn an_object_of_many_fields_shows_those_that_are_set_and_the_rest_once_it_is_asked_for() -> Result {
    let mut editor = open("scan_csv", json!([]), json!({ "path": "rows.csv" }))?;
    assert_eq!(lines(&editor)?, ["", "/path"]);
    let whole = |is_whole| Fold {
        is_folded: None,
        rest: Some((9, is_whole)),
    };
    assert_eq!(listed(&editor, &field(""))?.fold, whole(false));
    after(&mut editor, |window| {
        window.click("9 more")?;
        Ok(())
    })?;
    assert_eq!(lines(&editor)?.len(), 11);
    assert_eq!(listed(&editor, &field(""))?.fold, whole(true));
    // an object in which nothing is set offers its fields and has nothing to fold
    let options = Fold {
        is_folded: None,
        rest: Some((9, false)),
    };
    assert_eq!(listed(&editor, &field("/options"))?.fold, options);
    after(&mut editor, |window| {
        window.click("less")?;
        Ok(())
    })?;
    assert_eq!(lines(&editor)?, ["", "/path"]);
    Ok(())
}

#[test]
fn the_fields_of_a_group_stand_under_its_word_which_shows_those_set_and_offers_the_rest() -> Result
{
    let mut editor = plot(line())?;
    let listed_first = [
        "",
        "/figures",
        "/layers",
        "/layers/0",
        "/layers/0/mark",
        "/layers/0/tip",
        "Position",
        "/layers/0/x",
        "/layers/0/y",
        "Split",
        "Look",
        "/title",
        "Panels",
        "Axes",
        "Colours",
        "Picture",
        "/width",
        "/format",
    ];
    assert_eq!(lines(&editor)?, listed_first);
    let position = Fold {
        is_folded: Some(false),
        rest: Some((2, false)),
    };
    assert_eq!(listed(&editor, &group("/layers/0/x"))?.fold, position);
    after(&mut editor, |window| {
        window.click("2 more")?;
        Ok(())
    })?;
    let shown = lines(&editor)?;
    let under = [
        "/layers/0/x",
        "/layers/0/x2",
        "/layers/0/y",
        "/layers/0/y2",
    ];
    assert_eq!(shown[7..11], under);
    // the fields of a group stand together, also where the schema has others between them
    turn(&mut editor, group("/layers/0/hue"), Turn::Whole, true)?;
    let shown = lines(&editor)?;
    let split = [
        "Split",
        "/layers/0/hue",
        "/layers/0/series",
        "/layers/0/shape",
    ];
    assert_eq!(shown[11..15], split);
    assert_eq!(
        shown[15..18],
        [
            "/layers/0/dodge",
            "/layers/0/x_group",
            "Look"
        ]
    );
    // a field that its schema has beside the one before it stands on that one's line
    turn(&mut editor, field("/layers"), Turn::Folded, true)?;
    turn(&mut editor, group("/theme"), Turn::Whole, true)?;
    after(&mut editor, |window| {
        let width = window
            .find("width")?
            .bounds();
        let height = window
            .find("height")?
            .bounds();
        assert!(height.y == width.y && height.x > width.x);
        shot(window, &light(), "gui-fold")?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn an_object_that_stands_by_its_default_offers_its_fields_by_the_button_however_few_they_are()
-> Result {
    let mut editor = open(
        "write_csv",
        json!(["rows/frame"]),
        json!({ "path": "rows.csv" }),
    )?;
    let options = |rest| Fold {
        is_folded: None,
        rest: Some(rest),
    };
    assert_eq!(
        listed(&editor, &field("/options"))?.fold,
        options((6, false))
    );
    after(&mut editor, |window| {
        window.click("6 more")?;
        Ok(())
    })?;
    let shown = listed(&editor, &field("/options"))?.fold;
    assert_eq!(
        (shown.is_folded, shown.rest),
        (Some(false), Some((6, true)))
    );
    assert_eq!(lines(&editor)?.len(), 9);
    // one that the file holds shows its few fields, also where it holds none of them
    let args = json!({ "path": "rows.csv", "options": {} });
    let held = open("write_csv", json!(["rows/frame"]), args)?;
    assert_eq!(
        listed(&held, &field("/options"))?
            .fold
            .rest,
        None
    );
    Ok(())
}

#[test]
fn a_line_is_folded_with_all_under_it_and_says_what_is_set_there() -> Result {
    let mut editor = plot(line())?;
    turn(&mut editor, field("/layers/0"), Turn::Folded, true)?;
    let layer = listed(&editor, &field("/layers/0"))?;
    assert_eq!(
        (layer.fold.is_folded, layer.says.as_str()),
        (Some(true), "mark, x, y")
    );
    assert!(!lists(&editor, "/layers/0/mark")?);
    after(&mut editor, |window| {
        window.find("mark, x, y")?;
        Ok(())
    })?;
    // a list says its count, a group what is set in it; a line with nothing under it is not folded
    turn(&mut editor, field("/layers"), Turn::Folded, true)?;
    turn(&mut editor, group("/theme"), Turn::Folded, true)?;
    let layers = listed(&editor, &field("/layers"))?;
    assert_eq!(
        (
            layers
                .fold
                .is_folded,
            layers.says.as_str()
        ),
        (Some(true), "1")
    );
    assert_eq!(listed(&editor, &group("/theme"))?.says, "width, format");
    assert_eq!(listed(&editor, &field("/figures"))?.fold, Fold::default());
    assert!(!lists(&editor, "/width")?);
    Ok(())
}

#[test]
fn a_list_of_more_than_twelve_items_starts_folded_and_says_how_many_it_has() -> Result {
    let (long, short) = (Vec::from_iter(0..13), Vec::from_iter(0..12));
    let rows = json!({ "rows": [{ "long": long, "short": short }] });
    let mut editor = open("table", json!([]), rows)?;
    let long = listed(&editor, &field("/rows/0/long"))?;
    assert_eq!(
        (long.fold.is_folded, long.says.as_str()),
        (Some(true), "13")
    );
    assert!(!lists(&editor, "/rows/0/long/0")?);
    assert!(lists(&editor, "/rows/0/short/11")?);
    // it is opened as any line is
    turn(&mut editor, field("/rows/0/long"), Turn::Folded, false)?;
    assert!(lists(&editor, "/rows/0/long/12")?);
    Ok(())
}

#[test]
fn what_holds_the_fault_is_shown_whatever_was_folded() -> Result {
    let mut layer = line();
    layer["linewidth"] = json!("thick");
    let mut editor = plot(layer)?;
    turn(&mut editor, field("/layers"), Turn::Folded, true)?;
    turn(&mut editor, group("/layers/0/colour"), Turn::Folded, true)?;
    for of in [
        field("/layers"),
        group("/layers/0/colour"),
    ] {
        assert_eq!(
            listed(&editor, &of)?
                .fold
                .is_folded,
            Some(false)
        );
    }
    assert!(lists(&editor, "/layers/0/linewidth")?);
    Ok(())
}
