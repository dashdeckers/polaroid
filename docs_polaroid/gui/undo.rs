//! Undo and redo: a step back in the edits, and forward again.

use std::path::PathBuf;
use std::sync::Arc;

use iced::event::Status;
use iced::keyboard::key::Named;
use iced::keyboard::{self, Modifiers};
use iced::{Point, Rectangle, Size, Vector};
use polaroid_core::{Document, FrameId};
use polaroid_edit::{Around, Edit, List, Spot, apply};
use polaroid_gui::theme::tile::SIZE;
use polaroid_gui::{Canvas, Command, Editor, Key, Message, Undo, sidebar, tags};
use polaroid_iced::theme::{control, spacing};
use polaroid_work::Ask;
use polars::prelude::{col, lit};
use serde_json::{Value, json};

use crate::entry::{ARROW, line};
use crate::file::{at, titled};
use crate::form::{args, laid_open};
use crate::iced_tests::kit::{pressed, step_back};
use crate::mode::take;
use crate::open::{self, middle, windowed};
use crate::run::{file, ran};
use crate::sidebar::listed;
use crate::tags::right;
use crate::window::Window;
use crate::{
    Result,
    SOUND,
    after,
    carry,
    document,
    dragged,
    group,
    laid,
    limit,
    opened,
    press,
    rows,
    simulator,
};

const UNDO: Message = Message::Command(Command::Undo);
const REDO: Message = Message::Command(Command::Redo);

/// Returns the keys of the cards `editor` shows, in their order.
fn keys(editor: &Editor) -> Vec<Key> {
    editor
        .shown()
        .cards
        .keys()
        .copied()
        .collect()
}

/// Returns how many rows the limit of `file()` takes in `editor` now.
fn taken(editor: &Editor) -> &Value {
    &editor
        .document()
        .nodes[1]
        .args["n"]
}

/// Keeps the frame of the limit of `file()` in `editor`, or lets it go.
fn keep(
    editor: &mut Editor,
    is_kept: bool,
) -> Result {
    let frame = "few/frame"
        .to_owned()
        .try_into()?;
    editor.update(Message::Edit(Edit::Keep(frame, is_kept)));
    Ok(())
}

#[test]
fn undo_brings_back_the_file_before_the_newest_edit_and_redo_the_edit_again() -> Result {
    let (mut editor, _) = opened(file())?;
    let first: Document = (**editor.document()).clone();
    take(&mut editor, 1);
    keep(&mut editor, false)?;
    let last: Document = (**editor.document()).clone();

    editor.update(UNDO);
    assert_eq!(
        editor
            .document()
            .keep
            .len(),
        2
    );
    assert_eq!(taken(&editor), 1);
    editor.update(UNDO);
    assert_eq!(**editor.document(), first);
    // there is nothing before the file as it was opened
    editor.update(UNDO);
    assert_eq!(**editor.document(), first);

    editor.update(REDO);
    editor.update(REDO);
    editor.update(REDO);
    assert_eq!(**editor.document(), last);
    Ok(())
}

#[test]
fn a_step_back_shows_the_canvas_the_edit_was_made_on_with_what_was_selected_there() -> Result {
    let mut window = windowed("undo-canvas", group::file(json!({})))?;
    // the middle of the card at `nth` of the canvas shown
    let card = |window: &mut Window, nth: usize| {
        let bounds = window
            .editor()
            .shown()
            .cards[nth]
            .bounds;
        window
            .onto(bounds)
            .center()
    };
    let at = card(&mut window, 1);
    window.double_click(at);
    let inside = Canvas::Inside("t".into());
    assert_eq!(
        window
            .editor()
            .canvas(),
        &inside
    );
    let first = |window: &Window| window.document()["groups"]["trim"]["nodes"][1]["ui"].clone();
    let lay = first(&window);
    let at = card(&mut window, 1);
    window.move_to(at);
    window.button(true);
    window.move_to(at + Vector::new(0.0, 60.0));
    window.button(false);
    assert_ne!(first(&window), lay);
    window.command(Command::Leave);
    ctrl(&mut window, "z");
    assert_eq!(
        window
            .editor()
            .canvas(),
        &inside
    );
    assert_eq!(first(&window), lay);
    window.command(Command::Redo);
    assert_eq!(
        window
            .editor()
            .canvas(),
        &Canvas::File
    );
    assert_ne!(first(&window), lay);

    // two cards that a slip deleted are selected again, and grouped as was meant
    let [one, other] = [0, 1].map(|nth| card(&mut window, nth));
    window.click(one);
    window.hold(Modifiers::SHIFT);
    window.click(other);
    window.hold(Modifiers::default());
    let selected = window
        .editor()
        .selected()
        .clone();
    assert_eq!(selected.len(), 2);
    window.key(Named::Delete.into(), None);
    assert_eq!(keys(window.editor()).len(), 1);
    ctrl(&mut window, "z");
    assert_eq!(
        window
            .editor()
            .selected(),
        &selected
    );
    window.command(Command::Group);
    assert_eq!(keys(window.editor()).len(), 2);
    Ok(())
}

#[test]
fn a_step_back_or_forward_brings_back_the_number_of_its_file() -> Result {
    let (open, beside) = laid();
    let x = beside["x"]
        .as_f64()
        .ok_or("the tile has a place")?;
    let from = (x as f32 + 40.0, SOUND.1 + 40.0);
    let few = json!({
        "id": "few", "block": "limit", "inputs": ["sound/frame"], "args": { "n": 46 }, "ui": open,
    });
    let fields =
        json!({ "keep": ["sound/frame", "few/frame"], "nodes": [rows("sound", beside), few] });
    let (mut editor, mut worker) = ran(fields.clone())?;
    let stands = |editor: &Editor| -> Vec<_> {
        editor
            .shown()
            .cards
            .values()
            .map(|card| card.status)
            .collect()
    };
    // how the two cards stand once the frame of each was collected
    let gave = stands(&editor);

    // a tile moved is of `ui` alone: the step back has the number of the file that stands
    assert_eq!(
        dragged(&mut editor, from, (from.0 + 30.0, from.1 + 40.0)),
        []
    );
    assert_eq!(editor.update(UNDO), []);
    assert_eq!(stands(&editor), gave);

    // a value typed makes a file never seen, which takes the next number
    let asks = after(&mut editor, |simulator| {
        simulator.click("46")?;
        simulator.typewrite("1");
        Ok(())
    })?;
    assert!(matches!(asks.as_slice(), [Ask::Check { revision: 1, .. }]));
    crate::answered(&mut editor, &mut worker, asks);
    assert_ne!(stands(&editor), gave);

    // the file that ran comes back under its number; the one check held is of the file left
    let asks = editor.update(UNDO);
    assert_eq!(
        asks,
        [Ask::Check {
            revision: 0,
            document: document(fields)?,
            shown: editor
                .document()
                .nodes
                .iter()
                .map(|node| node.id.clone())
                .collect(),
        }]
    );
    assert_eq!(stands(&editor), gave);
    crate::answered(&mut editor, &mut worker, asks);
    let asks = editor.update(REDO);
    assert!(matches!(asks.as_slice(), [Ask::Check { revision: 1, .. }]));
    assert_ne!(stands(&editor), gave);
    Ok(())
}

#[test]
fn edits_that_put_at_one_place_one_after_the_other_are_one_step() -> Result {
    let (mut editor, _) = laid_open("with_row_index", json!({ "offset": 3 }))?;
    let typed = |editor: &mut Editor, held: &str, text: &str| {
        after(editor, |simulator| {
            simulator.click(held)?;
            simulator.tap_key(Named::End);
            simulator.typewrite(text);
            Ok(())
        })
    };
    typed(&mut editor, "3", "12")?;
    editor.update(UNDO);
    assert_eq!(args(&editor)["offset"], 3);
    editor.update(REDO);
    assert_eq!(args(&editor)["offset"], 312);

    // an edit elsewhere between them parts the steps
    let frame = FrameId::new("sound".into(), "frame");
    editor.update(Message::Edit(Edit::Keep(frame.clone(), true)));
    typed(&mut editor, "312", "4")?;
    assert_eq!(args(&editor)["offset"], 3124);
    editor.update(UNDO);
    assert_eq!(args(&editor)["offset"], 312);
    assert_eq!(
        editor
            .document()
            .keep,
        [frame]
    );
    Ok(())
}

/// Presses the key of `letter` in `window` with Ctrl held.
fn ctrl(
    window: &mut Window,
    letter: &str,
) {
    window.hold(Modifiers::COMMAND);
    window.key(keyboard::Key::Character(letter.into()), None);
    window.hold(Modifiers::default());
}

#[test]
fn a_press_or_a_key_after_which_something_else_is_typed_ends_the_step_though_the_next_edit_puts_at_its_place()
-> Result {
    let (mut open, _) = laid();
    open["h"] = json!(460);
    let args = json!({ "offset": 3 });
    let node = json!({ "id": "open", "block": "with_row_index", "args": args, "ui": open });
    for is_pressed in [false, true] {
        let mut window = windowed("undo-typed", json!({ "nodes": [node] }))?;
        let offset = |window: &Window| window.document()["nodes"][0]["args"]["offset"].clone();
        let field = middle(&mut window, "3", true)?;
        window.click(field);
        ctrl(&mut window, "a");
        window.typewrite("12");
        assert_eq!(offset(&window), 12);
        match is_pressed {
            true => window.click(field),
            false => ctrl(&mut window, "a"),
        }
        window.typewrite("24");
        assert_ne!(offset(&window), 12);
        ctrl(&mut window, "z");
        assert_eq!(offset(&window), 12);
        ctrl(&mut window, "z");
        assert_eq!(offset(&window), 3);
    }
    Ok(())
}

#[test]
fn what_the_hand_does_on_the_canvas_is_a_step_of_its_own() -> Result {
    let lies = |x: i64, y: i64| json!({ "x": x, "y": y });
    let mut window = windowed(
        "undo-hand",
        json!({ "nodes": [
            rows("a", lies(0, 0)),
            rows("b", lies(0, 200)),
            limit("few", json!("a/frame"), lies(300, 0)),
        ] }),
    )?;
    let few = |window: &Window| window.document()["nodes"][2].clone();
    let at = |window: &mut Window, x, y| {
        let spot = Rectangle::new(Point::new(x, y), Size::ZERO);
        window
            .onto(spot)
            .position()
    };
    let output = at(&mut window, SIZE.width, 200.0 + SIZE.height / 2.0);
    let input = at(&mut window, 300.0, SIZE.height / 2.0);
    window.move_to(output);
    window.button(true);
    window.move_to(input);
    window.button(false);
    assert_eq!(few(&window)["inputs"], json!(["b/frame"]));
    open::right(&mut window, input);
    assert_eq!(few(&window)["inputs"], Value::Null);
    ctrl(&mut window, "z");
    assert_eq!(few(&window)["inputs"], json!(["b/frame"]));

    // a command is a step of its own too: the card is stopped, and goes on
    let plate = at(&mut window, 300.0 + SIZE.width / 2.0, SIZE.height / 2.0);
    window.click(plate);
    window.typewrite("s");
    assert_eq!(few(&window)["ui"]["stopped"], true);
    window.typewrite("s");
    assert_eq!(few(&window)["ui"]["stopped"], Value::Null);
    ctrl(&mut window, "z");
    assert_eq!(few(&window)["ui"]["stopped"], true);
    Ok(())
}

#[test]
fn undo_and_redo_are_the_editors_while_a_field_has_the_focus_and_the_field_shows_the_file_again()
-> Result {
    let (mut editor, _) = laid_open("with_row_index", json!({ "offset": 3 }))?;
    after(&mut editor, |simulator| {
        simulator.click("3")?;
        simulator.typewrite("1");
        // the field takes no step back of its own, so the key is left for the command
        assert_eq!(simulator.simulate([step_back()]), [Status::Ignored]);
        Ok(())
    })?;
    assert_eq!(args(&editor)["offset"], 3);
    simulator(editor.view()).find("3")?;
    editor.update(REDO);
    assert_ne!(args(&editor)["offset"], 3);
    Ok(())
}

#[test]
fn a_name_that_is_typed_and_not_entered_is_let_go_alone() -> Result {
    let mut fields = carry::file();
    fields["nodes"][2]["args"]["predicates"] = json!([col("n").gt(lit(3))]);
    let mut window = windowed("undo-name", fields)?;
    let entry = middle(&mut window, "wide", false)?;
    window.double_click(entry);
    let card = middle(&mut window, "sound", false)?;
    let lies = |window: &Window| window.document()["nodes"][0]["ui"].clone();
    let lay = lies(&window);
    window.move_to(card);
    window.button(true);
    window.move_to(card + Vector::new(0.0, 60.0));
    window.button(false);
    let moved = lies(&window);
    assert_ne!(moved, lay);

    let name = middle(&mut window, "wide", true)?;
    window.click(name);
    window.key(Named::End.into(), None);
    window.typewrite("xx");
    middle(&mut window, "widexx", true)?;
    ctrl(&mut window, "z");
    assert_eq!(lies(&window), moved);
    middle(&mut window, "wide", true)?;
    ctrl(&mut window, "z");
    assert_eq!(lies(&window), lay);

    // the letters of a pick are no edit either
    let digit = middle(&mut window, "3", true)?;
    window.click(digit);
    window.typewrite("1");
    let typed = window.document();
    let plus = middle(&mut window, "+", true)?;
    window.click(plus);
    window.typewrite("ali");
    middle(&mut window, "ali", true)?;
    ctrl(&mut window, "z");
    assert_eq!(window.document(), typed);
    assert!(middle(&mut window, "ali", true).is_err());
    Ok(())
}

#[test]
fn a_field_that_writes_nothing_to_the_file_keeps_its_own_steps_back() -> Result {
    let (mut editor, _) = laid_open("with_row_index", json!({ "offset": 3 }))?;
    editor.update(Message::Command(Command::Names));
    after(&mut editor, |simulator| {
        simulator.click("search")?;
        simulator.typewrite("ab");
        // the search takes the key for itself, so no command is told of it
        assert_eq!(simulator.simulate([step_back()]), [Status::Captured]);
        Ok(())
    })?;
    Ok(())
}

#[test]
fn what_was_selected_in_a_field_of_a_card_is_let_go_when_undo_takes_its_text_back() -> Result {
    for (at, held, typed, next) in [
        ("offset", json!(3), json!(314), json!(35)),
        ("name", json!("row"), json!("row14"), json!("row5")),
    ] {
        let open = |arg: &Value| laid_open("with_row_index", json!({ at: arg }));
        let ((mut undone, _), (written, _)) = (open(&held)?, open(&typed)?);
        let mut window = simulator(undone.view());
        window.click(
            held.as_str()
                .unwrap_or("3"),
        )?;
        window.typewrite("14");
        window.simulate([pressed(
            Named::Home,
            Modifiers::SHIFT,
        )]);
        window
            .drain()
            .for_each(drop);
        let mut window = window
            .rebuild(written.view())
            .rebuild(undone.view());
        window.typewrite("5");
        let told: Vec<Message> = window
            .into_messages()
            .collect();
        for message in told {
            undone.update(message);
        }
        assert_eq!(args(&undone)[at], next);
    }
    Ok(())
}

#[test]
fn the_search_and_the_field_of_a_new_tag_forget_their_steps_when_they_are_emptied() -> Result {
    let picking = || -> Result<Editor> {
        let mut editor = listed()?;
        let at = line(&editor, "most")?;
        right(&mut editor, (150.0, at))?;
        Ok(editor)
    };
    let search = |query: &str| Message::Sidebar(sidebar::Message::Search(query.to_owned()));
    let typed = Message::Tags(tags::Message::Typed("hot".to_owned()));
    let entered = Message::Tags(tags::Message::Entered);
    let searches = [
        listed()?,
        listed()?,
        listed()?,
    ];
    let pickers = [
        picking()?,
        picking()?,
        picking()?,
    ];
    for (field, mut editors, typed, emptied) in [
        ("search", searches, search("hot"), search("")),
        ("new tag", pickers, typed, entered),
    ] {
        let [before, full, empty] = &mut editors;
        full.update(typed.clone());
        empty.update(typed);
        empty.update(emptied);
        let mut window = simulator(before.view());
        window.click(field)?;
        window.typewrite("hot");
        window
            .drain()
            .for_each(drop);
        let mut window = window
            .rebuild(full.view())
            .rebuild(empty.view());
        window.click(field)?;
        window.simulate([step_back()]);
        window.find(field)?;
    }
    Ok(())
}

#[test]
fn an_edit_after_an_undo_forgets_what_was_undone() -> Result {
    let (mut editor, _) = opened(file())?;
    take(&mut editor, 1);
    editor.update(UNDO);
    keep(&mut editor, false)?;
    editor.update(REDO);
    assert_eq!(taken(&editor), 2);
    assert_eq!(
        editor
            .document()
            .keep
            .len(),
        1
    );
    Ok(())
}

#[test]
fn an_edit_that_leaves_the_file_as_it_is_written_is_none() -> Result {
    let (mut editor, mut worker) = laid_open("with_row_index", json!({ "offset": 3 }))?;
    // an edit, taken back: there is a step forward
    let asks = after(&mut editor, |simulator| {
        simulator.click("3")?;
        simulator.typewrite("1");
        Ok(())
    })?;
    crate::answered(&mut editor, &mut worker, asks);
    let asks = editor.update(UNDO);
    crate::answered(&mut editor, &mut worker, asks);
    let stood = Arc::clone(editor.document());
    // an edit that is refused, and the foot says why
    let spot = Spot {
        list: List::File,
        at: 1,
    };
    let twice = Edit::RenameNode(spot, "sound".into());
    let why = apply(&stood, &Around::default(), &twice)
        .err()
        .ok_or("a second node of an id is refused")?;
    assert_eq!(editor.update(Message::Edit(twice)), []);

    // Delete at the end of a text tells the text that stands there
    let asks = after(&mut editor, |simulator| {
        simulator.click("3")?;
        simulator.tap_key(Named::End);
        simulator.tap_key(Named::Delete);
        Ok(())
    })?;
    assert_eq!(asks, []);
    // the file is the very one that stood, which the star of the title goes by
    assert!(Arc::ptr_eq(&stood, editor.document()));
    simulator(editor.view()).find(why.as_str())?;
    editor.update(REDO);
    assert_ne!(args(&editor)["offset"], 3);
    Ok(())
}

#[test]
fn undoing_back_to_what_was_saved_makes_the_file_saved_again() -> Result {
    let (mut editor, path) = at("undone")?;
    take(&mut editor, 1);
    assert_eq!(editor.title(), titled(&path, "*")?);
    editor.update(UNDO);
    assert_eq!(editor.title(), titled(&path, "")?);
    editor.update(REDO);
    assert_eq!(editor.title(), titled(&path, "*")?);
    Ok(())
}

#[test]
fn new_reset_and_load_are_steps_too_and_undo_opens_the_file_before_again() -> Result {
    let open = |file: Option<&PathBuf>| Ask::Open {
        file: file.cloned(),
        allow: Vec::new(),
    };
    let (_, other) = at("undone-other")?;
    for message in [
        Message::Command(Command::New),
        Message::Command(Command::Reset),
        Message::Loaded(Some(other.clone())),
    ] {
        let (mut editor, path) = at("undone-open")?;
        let to = match message {
            Message::Command(Command::New) => None,
            Message::Command(_) => Some(&path),
            _ => Some(&other),
        };
        let title = to.map_or(Ok("untitled*".to_owned()), |to| titled(to, ""))?;
        take(&mut editor, 1);
        editor.update(message);
        assert_eq!(editor.title(), title);
        let next = editor
            .document()
            .clone();

        let asks = editor.update(UNDO);
        assert_eq!(asks[0], open(Some(&path)));
        assert!(matches!(asks[1..], [Ask::Check { revision: 1, .. }]));
        assert_eq!(editor.title(), titled(&path, "*")?);
        assert_eq!(taken(&editor), 1);
        assert_eq!(
            editor
                .update(UNDO)
                .len(),
            1
        );
        assert_eq!(editor.title(), titled(&path, "")?);

        editor.update(REDO);
        let asks = editor.update(REDO);
        assert_eq!(asks[0], open(to));
        assert!(matches!(asks[1..], [Ask::Check { revision: 2, .. }]));
        assert_eq!(editor.title(), title);
        assert_eq!(editor.document(), &next);
    }

    // a plugin that was unloaded since stays unloaded
    let (editor, path) = at("undone-plugin")?;
    let document = Arc::clone(editor.document());
    let (mut editor, _) = Editor::open(document, Some(path.clone()), vec!["utils".to_owned()]);
    editor.update(Message::Command(Command::New));
    editor.update(Message::Trusted("utils".to_owned(), false, Ok(())));
    assert_eq!(editor.update(UNDO)[0], open(Some(&path)));
    Ok(())
}

#[test]
fn undo_and_redo_lie_in_the_bar_and_are_pale_while_there_is_no_step_for_them() -> Result {
    let mut window = windowed("undo-bar", carry::file())?;
    let takes = |window: &Window| {
        [Command::Undo, Command::Redo].map(|command| {
            window
                .editor()
                .takes(command)
        })
    };
    let new = window
        .look()
        .into_iter()
        .find(|seen| seen.text == "New")
        .ok_or("the bar has New")?
        .bounds;
    let forward = Point::new(new.x - 2.0 * spacing::XS - control::S / 2.0, new.center_y());
    let back = forward - Vector::new(control::S + spacing::XXS, 0.0);
    let first = window.document();
    assert_eq!(takes(&window), [false, false]);

    let field = middle(&mut window, "2", true)?;
    window.click(field);
    window.typewrite("1");
    let typed = window.document();
    assert_eq!(takes(&window), [true, false]);
    window.click(back);
    assert_eq!(window.document(), first);
    assert_eq!(takes(&window), [false, true]);
    window.click(forward);
    assert_eq!(window.document(), typed);
    window.click(back);

    // a name that is typed counts for the key, though there is no step
    let entry = middle(&mut window, "wide", false)?;
    window.double_click(entry);
    let name = middle(&mut window, "wide", true)?;
    let lies = window.document();
    let write = |window: &mut Window| {
        window.click(name);
        window.key(Named::End.into(), None);
        window.typewrite("xx");
        middle(window, "widexx", true)
    };
    write(&mut window)?;
    assert_eq!(takes(&window), [true, true]);
    ctrl(&mut window, "z");
    middle(&mut window, "wide", true)?;
    assert_eq!(takes(&window), [false, true]);

    // the press of the button leaves the field, and an edit is taken back with the name
    let card = middle(&mut window, "sound", false)?;
    window.move_to(card);
    window.button(true);
    window.move_to(card + Vector::new(0.0, 60.0));
    window.button(false);
    assert_ne!(window.document(), lies);
    write(&mut window)?;
    window.click(back);
    middle(&mut window, "wide", true)?;
    assert_eq!(window.document(), lies);
    Ok(())
}

#[test]
fn a_look_is_no_step_and_a_step_leaves_every_card_and_entry_lying_as_it_does() -> Result {
    let mut window = windowed("undo-look", carry::file())?;
    let taken = |window: &Window| window.document()["nodes"][1]["args"]["n"].clone();
    let is_open = |window: &Window| window.document()["nodes"][0]["ui"]["open"] == true;
    let entries = |window: &Window| window.document()["ui"]["open"].clone();
    let first = taken(&window);
    let field = middle(&mut window, "2", true)?;
    window.click(field);
    window.typewrite("1");
    let typed = taken(&window);
    assert_ne!(typed, first);
    ctrl(&mut window, "z");
    assert_eq!(taken(&window), first);
    // where nothing lies otherwise it is the very file that was saved
    assert!(
        !window
            .editor()
            .title()
            .contains('*')
    );
    let card = middle(&mut window, "sound", false)?;
    window.double_click(card);
    let entry = middle(&mut window, "wide", false)?;
    window.double_click(entry);
    assert!(is_open(&window));
    assert_eq!(entries(&window), json!({ "wide": true }));
    for (command, stands) in [
        (Command::Redo, &typed),
        (Command::Undo, &first),
    ] {
        window.command(command);
        assert_eq!(&taken(&window), stands);
        assert!(is_open(&window));
        assert_eq!(entries(&window), json!({ "wide": true }));
    }

    // a name that only one of the files has lies as that file says
    let (mut editor, _) = opened(carry::file())?;
    editor.update(Message::Command(Command::Names));
    let name = Edit::RenameName("wide".into(), "broad".into());
    editor.update(Message::Edit(name));
    let broad = line(&editor, "broad")?;
    press(&mut editor, &[(ARROW, broad)]);
    assert_eq!(editor.document().ui["open"], json!({ "broad": true }));
    editor.update(UNDO);
    let ui = &editor.document().ui["open"];
    assert_eq!(ui["wide"], Value::Null);
    assert_eq!(ui["broad"], Value::Null);

    // a look fits no colours of tags, so it is no step where a file gives a tag none
    let mut file = carry::file();
    file["ui"]["tags"] = json!({ "wide": ["hot"] });
    let (mut editor, _) = opened(file)?;
    editor.update(Message::Command(Command::Names));
    let name = Edit::RenameName("wide".into(), "broad".into());
    editor.update(Message::Edit(name));
    assert_ne!(editor.document().ui["colors"], Value::Null);
    editor.update(UNDO);
    let wide = line(&editor, "wide")?;
    press(&mut editor, &[(ARROW, wide)]);
    assert_eq!(editor.document().ui["open"], json!({ "wide": true }));
    assert_eq!(editor.document().ui["colors"], Value::Null);
    assert!(editor.takes(Command::Redo));
    Ok(())
}

#[test]
fn a_node_that_undo_brings_back_is_the_card_it_was() -> Result {
    let (mut editor, _) = opened(file())?;
    let before = keys(&editor);
    editor.update(Message::Edit(Edit::Remove(List::File, vec![0])));
    assert_eq!(keys(&editor), before[1..]);
    editor.update(UNDO);
    assert_eq!(keys(&editor), before);

    // a node added anew is another card, though the one before it is back
    let again = json!({ "id": "again", "block": "limit" });
    let added = Edit::Add(List::File, vec![serde_json::from_value(again)?]);
    editor.update(Message::Edit(added));
    assert!(!before.contains(&keys(&editor)[2]));
    Ok(())
}

#[test]
fn the_newest_two_hundred_steps_are_kept() -> Result {
    let (mut editor, _) = opened(file())?;
    for step in 0..=Undo::MOST {
        keep(&mut editor, step % 2 == 1)?;
    }
    for _ in 0..=Undo::MOST {
        editor.update(UNDO);
    }
    // the first of the edits is the one that is not taken back
    assert_eq!(Undo::MOST, 200);
    assert_eq!(
        editor
            .document()
            .keep
            .len(),
        1
    );
    Ok(())
}
