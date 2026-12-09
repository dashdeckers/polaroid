//! The folds of a form: the fields that are set, the rest of an object, and a line folded away.

use polaroid_gui::{Command, Editor, Fold, Form, Message, Turn, card};
use polaroid_iced::theme::light;
use polaroid_work::Worker;
use serde_json::{Value, json};

use crate::iced_tests::kit::shot;
use crate::{Result, after, answered, at_sound, document};

/// Returns the editor of a plot of the one `layer`, laid open, once a worker checked it.
fn plot(layer: Value) -> Result<Editor> {
    let args = json!({ "figures": "row", "layers": [layer], "width": 300, "format": "png" });
    let ui = at_sound(json!({ "open": true, "w": 520, "h": 540 }));
    let table = json!([{ "x": [0.0, 1.0], "y": [1.0, 3.0] }]);
    let file = json!({ "nodes": [
        { "id": "rows", "block": "table", "inputs": [], "args": { "rows": table },
          "ui": { "x": 700, "y": 20 } },
        { "id": "plot", "block": "plot", "inputs": ["rows/frame"], "args": args, "ui": ui },
    ] });
    let (mut editor, asks) = Editor::open(document(file)?, None, Vec::new());
    editor.update(Message::Command(Command::Names));
    let blocks = [
        polaroid_builtins::blocks(),
        polaroid_plot::blocks(),
    ]
    .concat();
    let mut worker = Worker::new(blocks, Err("no user".to_owned()));
    answered(&mut editor, &mut worker, asks);
    Ok(editor)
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

/// Returns where the fields lie that the form of the plot of `editor` shows a line of.
fn lines(editor: &Editor) -> Result<Vec<String>> {
    let form = form(editor)?;
    let lines = form
        .lines
        .iter()
        .filter_map(|(row, _)| {
            form.fields
                .get(*row)
        })
        .map(|field| {
            field
                .at
                .as_str()
                .to_owned()
        });
    Ok(lines.collect())
}

/// Returns the row of the line of the field `at` of the plot of `editor`, and how it is folded.
fn fold(
    editor: &Editor,
    at: &str,
) -> Result<(usize, Fold)> {
    let form = form(editor)?;
    let line = form
        .lines
        .iter()
        .find(|(row, _)| {
            form.fields
                .get(*row)
                .is_some_and(|field| field.at.as_str() == at)
        });
    Ok(*line.ok_or("the field has a line")?)
}

/// Chooses `turn` of the line of the field `at` of the last card of `editor`, or no more.
pub(crate) fn turn(
    editor: &mut Editor,
    at: &str,
    turn: Turn,
    is_on: bool,
) -> Result {
    let cards = &editor.shown().cards;
    let key = *cards
        .keys()
        .last()
        .ok_or("the file has cards")?;
    let chosen = card::Message::Fold(at.into(), turn, is_on);
    editor.update(Message::Card(key, chosen));
    Ok(())
}

#[test]
fn an_object_of_many_fields_shows_those_that_are_set_and_the_rest_once_it_is_asked_for() -> Result {
    let mut editor = plot(line())?;
    let set = [
        "",
        "/figures",
        "/layers",
        "/layers/0",
        "/layers/0/mark",
        "/layers/0/x",
        "/layers/0/y",
        "/width",
        "/format",
    ];
    assert_eq!(lines(&editor)?, set);
    // the button of an object says how many of its fields are left out, and shows them
    let (_, layer) = fold(&editor, "/layers/0")?;
    let Some((left, false)) = layer.rest else {
        return Err("fields are left out of the layer".into());
    };
    after(&mut editor, |window| {
        window.click(format!("{left} more").as_str())?;
        Ok(())
    })?;
    let shown = lines(&editor)?;
    assert_eq!(shown.len(), set.len() + left);
    assert!(shown.contains(&"/layers/0/hue".to_owned()) && !shown.contains(&"/title".to_owned()));
    assert_eq!(
        fold(&editor, "/layers/0")?
            .1
            .rest,
        Some((left, true))
    );
    // an object of few fields offers no rest, and is folded while nothing is set in it
    turn(&mut editor, "/layers/0", Turn::Whole, false)?;
    turn(&mut editor, "", Turn::Whole, true)?;
    let axis = Fold {
        is_folded: Some(true),
        rest: None,
    };
    assert_eq!(fold(&editor, "/x_axis")?.1, axis);
    assert!(!lines(&editor)?.contains(&"/x_axis/label".to_owned()));
    after(&mut editor, |window| {
        shot(window, &light(), "gui-fold-whole")?;
        Ok(())
    })?;
    turn(&mut editor, "/x_axis", Turn::Folded, false)?;
    assert!(lines(&editor)?.contains(&"/x_axis/label".to_owned()));
    turn(&mut editor, "", Turn::Whole, false)?;
    assert_eq!(lines(&editor)?, set);
    Ok(())
}

#[test]
fn a_line_is_folded_with_all_under_it_says_what_is_set_there_and_starts_folded_over_nothing()
-> Result {
    let mut editor = plot(line())?;
    turn(&mut editor, "/layers/0", Turn::Folded, true)?;
    let (row, layer) = fold(&editor, "/layers/0")?;
    assert_eq!(layer.is_folded, Some(true));
    assert_eq!(form(&editor)?.says(row), "mark, x, y");
    assert!(!lines(&editor)?.contains(&"/layers/0/mark".to_owned()));
    after(&mut editor, |window| {
        window.find("mark, x, y")?;
        shot(window, &light(), "gui-fold")?;
        Ok(())
    })?;
    // a list says how many items it has, and a line that has none under it is not folded
    turn(&mut editor, "/layers", Turn::Folded, true)?;
    let (row, layers) = fold(&editor, "/layers")?;
    assert_eq!(
        (
            layers.is_folded,
            form(&editor)?
                .says(row)
                .as_str()
        ),
        (Some(true), "1")
    );
    assert_eq!(fold(&editor, "/width")?.1, Fold::default());
    assert_eq!(
        lines(&editor)?,
        [
            "", "/figures", "/layers", "/width", "/format"
        ]
    );
    Ok(())
}

#[test]
fn what_holds_the_fault_is_shown_whatever_was_folded() -> Result {
    let mut layer = line();
    layer["linewidth"] = json!("thick");
    let mut editor = plot(layer)?;
    turn(&mut editor, "/layers", Turn::Folded, true)?;
    assert_eq!(
        fold(&editor, "/layers")?
            .1
            .is_folded,
        Some(false)
    );
    assert!(lines(&editor)?.contains(&"/layers/0/linewidth".to_owned()));
    Ok(())
}
