//! What the cursor carries: a chip, a name of the sidebar and what a slot holds, and where each
//! is let go.

use iced::event::Status;
use iced::keyboard::key::Named;
use iced::keyboard::{self, Modifiers};
use iced::{Event, Point};
use polaroid_edit::Edit;
use polaroid_edit::List::File;
use polaroid_gui::carry::AWAY;
use polaroid_gui::carry::Message::Copies;
use polaroid_gui::sidebar::List;
use polaroid_gui::sidebar::Message::Toggle;
use polaroid_gui::{Canvas, Command, Editor, Lies, Message};
use polaroid_iced::theme::{extent, light};
use polaroid_work::Ask;
use serde_json::{Value, json};

use crate::chain::seen;
use crate::chip::middle;
use crate::entry::{GRIP, line};
use crate::iced_tests::kit::{drag, left, moved, shot, simulator};
use crate::mode::says;
use crate::sidebar::{listed, listed_in};
use crate::tags::right;
use crate::{BAR, Result, SOUND, after, at_sound, limit, opened, press, rows};

/// Returns a file with a limit laid open, a filter of a named expression, and a value that
/// lies on the canvas as a chip.
pub(crate) fn file() -> Value {
    let open = |x: i64, h: i64| json!({ "x": x, "y": 20, "open": true, "w": 370, "h": h });
    let kept = json!({
        "id": "kept",
        "block": "filter",
        "inputs": ["sound/frame"],
        "args": { "predicates": [{ "$expr": "wide" }] },
        "ui": open(410, 330),
    });
    let sound = rows("sound", json!({ "x": 20, "y": 340 }));
    json!({
        "nodes": [sound, limit("few", json!("sound/frame"), open(20, 290)), kept],
        "expressions": { "wide": { "Column": "n" } },
        "values": { "most": 7 },
        "ui": { "chips": { "most": { "x": 240, "y": 380 } } },
    })
}

/// Presses the button at `from` in the window of `editor` and carries what is there to `to`,
/// the button still down.
pub(crate) fn lifted(
    editor: &mut Editor,
    from: (f32, f32),
    to: (f32, f32),
) -> Result {
    after(editor, |simulator| {
        drag(simulator, from, &[], false);
        Ok(())
    })?;
    after(editor, |simulator| {
        moved(simulator, from);
        moved(simulator, to);
        Ok(())
    })?;
    Ok(())
}

/// Carries what is at `from` in the window of `editor` to `to` and lets it go there.
pub(crate) fn carried(
    editor: &mut Editor,
    from: (f32, f32),
    to: (f32, f32),
) -> Result<Vec<Ask>> {
    lifted(editor, from, to)?;
    after(editor, |simulator| {
        moved(simulator, to);
        simulator.simulate([left(false)]);
        Ok(())
    })
}

/// Returns the args of the node `id` of the file of `editor`.
pub(crate) fn args(
    editor: &Editor,
    id: &str,
) -> Result<Value> {
    let node = editor
        .document()
        .nodes
        .iter()
        .find(|node| node.id.to_string() == id);
    Ok(node
        .ok_or("the file has the node")?
        .args
        .clone())
}

/// Presses Escape in the window of `editor`.
fn escape(editor: &mut Editor) -> Result {
    after(editor, |simulator| {
        simulator.tap_key(Named::Escape);
        Ok(())
    })?;
    Ok(())
}

#[test]
fn a_chip_let_go_on_a_field_is_used_there_and_what_was_typed_lies_beside_the_card() -> Result {
    let (mut editor, _) = opened(file())?;
    let (most, n) = (middle(&editor, "most"), seen(&editor, "2")?);
    carried(&mut editor, most, n)?;
    assert_eq!(args(&editor, "few")?, json!({ "n": { "$value": "most" } }));
    let document = editor.document();
    assert_eq!(document.values["value"], json!(2));
    assert_eq!(document.ui["unnamed"], json!(["value"]));
    // the field shows the name as a pill, and what it held is a chip of its own
    let mut simulator = simulator(editor.view());
    simulator.find("@most")?;
    assert!(
        editor
            .shown()
            .chips
            .contains_key("value")
    );
    shot(&mut simulator, &light(), "gui-carry-dropped")?;
    Ok(())
}

#[test]
fn what_was_typed_goes_a_step_on_where_a_chip_lies_there_already() -> Result {
    let mut fields = file();
    // where the card `few` lays what a drop pushes out of it
    fields["values"]["least"] = json!(3);
    fields["ui"]["chips"]["least"] = json!({ "x": 406, "y": 20 });
    let (mut editor, _) = opened(fields)?;
    let (most, n) = (middle(&editor, "most"), seen(&editor, "2")?);
    carried(&mut editor, most, n)?;
    assert_eq!(
        editor.document().ui["chips"]["value"],
        json!({ "x": 446, "y": 60 })
    );
    Ok(())
}

#[test]
fn a_chip_laid_open_is_carried_by_its_head_as_a_closed_one_by_its_face() -> Result {
    let (mut editor, _) = opened(file())?;
    editor.update(Message::Sidebar(Toggle("most".into())));
    let (head, n) = (seen(&editor, "most")?, seen(&editor, "2")?);
    carried(&mut editor, head, n)?;
    assert_eq!(args(&editor, "few")?, json!({ "n": { "$value": "most" } }));
    // and a double press on its head closes it, as one on its face laid it open
    seen(&editor, "int")?;
    press(&mut editor, &[head, head]);
    assert!(seen(&editor, "int").is_err());
    Ok(())
}

#[test]
fn while_something_is_carried_it_is_pictured_and_escape_sends_it_back_unchanged() -> Result {
    let (mut editor, _) = opened(file())?;
    let (most, n) = (middle(&editor, "most"), seen(&editor, "2")?);
    lifted(&mut editor, most, n)?;
    // the cursor is on the field, which says so once it has heard of it
    after(&mut editor, |simulator| {
        moved(simulator, n);
        Ok(())
    })?;
    shot(&mut simulator(editor.view()), &light(), "gui-carry")?;
    escape(&mut editor)?;
    after(&mut editor, |simulator| {
        simulator.simulate([left(false)]);
        Ok(())
    })?;
    assert_eq!(args(&editor, "few")?, json!({ "n": 2 }));
    Ok(())
}

#[test]
fn escape_closes_what_lies_open_and_sends_back_what_is_carried_or_dragged() -> Result {
    let (mut editor, _) = opened(file())?;
    // an open menu takes every key, and tells nothing of its lines
    right(&mut editor, (300.0, 500.0))?;
    let arrow = |editor: &Editor| simulator(editor.view()).tap_key(Named::ArrowDown);
    assert_eq!(arrow(&editor), Status::Captured);
    escape(&mut editor)?;
    assert_eq!(arrow(&editor), Status::Ignored);

    // the plate of the table, and the lens in the corner of the window
    let plate = (60.0, 380.0 + BAR);
    right(&mut editor, plate)?;
    assert!(says(&editor, "new tag"));
    escape(&mut editor)?;
    assert!(!says(&editor, "new tag"));
    press(&mut editor, &[(774.0, 574.0)]);
    assert!(says(&editor, "Source"));
    escape(&mut editor)?;
    assert!(!says(&editor, "Source"));

    after(&mut editor, |simulator| {
        drag(simulator, plate, &[(plate.0 + 100.0, plate.1)], false);
        simulator.tap_key(Named::Escape);
        simulator.simulate([left(false)]);
        Ok(())
    })?;
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .ui["x"],
        json!(20)
    );

    // the grip of an entry stands at the start of its line
    let mut editor = listed()?;
    let (most, least) = (line(&editor, "most")?, line(&editor, "least")?);
    lifted(&mut editor, (24.0, most), (100.0, least))?;
    escape(&mut editor)?;
    after(&mut editor, |simulator| {
        moved(simulator, (100.0, least));
        simulator.simulate([left(false)]);
        Ok(())
    })?;
    assert_eq!(
        listed_in(editor.document(), List::Values),
        ["most", "least"]
    );
    Ok(())
}

#[test]
fn a_chip_let_go_on_the_canvas_went_as_far_as_the_cursor_the_selected_ones_with_it_and_on_the_sidebar_it_is_taken_off()
-> Result {
    let (mut editor, _) = opened(file())?;
    let most = middle(&editor, "most");
    editor.update(Message::Command(Command::SelectAll));
    let asked = carried(&mut editor, most, (most.0 + 60.0, most.1 + 70.0))?;
    assert_eq!(
        editor.document().ui["chips"]["most"],
        json!({ "x": 300, "y": 450 })
    );
    let few = &editor
        .document()
        .nodes[1]
        .ui;
    assert_eq!((&few["x"], &few["y"]), (&json!(80), &json!(90)));
    assert!(asked.is_empty());

    editor.update(Message::Command(Command::Names));
    let most = seen(&editor, "7")?;
    carried(&mut editor, most, (40.0, 400.0))?;
    assert_eq!(editor.document().ui["chips"].get("most"), None);
    assert_eq!(
        editor
            .document()
            .values["most"],
        json!(7)
    );
    Ok(())
}

#[test]
fn what_is_let_go_on_the_card_of_a_node_and_on_no_slot_of_it_goes_back() -> Result {
    let (mut editor, _) = opened(file())?;
    let before = editor
        .document()
        .clone();
    // a slip on the label of a line lets what it lifted go on its own card, a little further down
    let label = seen(&editor, "n")?;
    carried(&mut editor, label, (label.0, label.1 + 9.0))?;
    assert_eq!(editor.document(), &before);
    // and a chip carried onto the tile of a node stays where it lay
    let most = middle(&editor, "most");
    carried(&mut editor, most, (60.0, 370.0 + BAR))?;
    assert_eq!(editor.document(), &before);
    Ok(())
}

#[test]
fn a_note_is_canvas_and_a_chip_let_go_on_one_lies_there() -> Result {
    let args = json!({ "typst": "why", "width": 300 });
    let note = json!({ "id": "why", "block": "note", "args": args, "ui": at_sound(json!({})) });
    let (mut editor, _) = opened(json!({
        "nodes": [note],
        "values": { "most": 7 },
        "ui": { "chips": { "most": { "x": 500, "y": 300 } } },
    }))?;
    // it is let go 40 points into the sheet
    let most = middle(&editor, "most");
    let to = (SOUND.0 + 40.0, SOUND.1 + 40.0);
    carried(&mut editor, most, to)?;
    let lies = (500.0 + to.0 - most.0, 300.0 + to.1 - most.1);
    assert_eq!(
        editor.document().ui["chips"]["most"],
        json!({ "x": lies.0.round() as i64, "y": lies.1.round() as i64 })
    );
    Ok(())
}

#[test]
fn what_is_let_go_on_a_chip_and_on_no_slot_of_it_goes_back_unless_it_is_that_chip_or_moves_it()
-> Result {
    let mut fields = file();
    fields["ui"]["chips"]["wide"] = json!({ "x": 440, "y": 370 });
    let (mut editor, _) = opened(fields)?;
    let before = editor
        .document()
        .clone();
    let (most, wide) = (middle(&editor, "most"), middle(&editor, "wide"));
    carried(&mut editor, most, wide)?;
    assert_eq!(editor.document(), &before);
    // laid open, it has room under its lines that is no slot of it
    editor.update(Message::Sidebar(Toggle("wide".into())));
    let before = editor
        .document()
        .clone();
    carried(&mut editor, most, (700.0, 500.0 + BAR))?;
    assert_eq!(editor.document(), &before);
    // a small way leaves the chip that is carried on itself, and it is moved
    carried(&mut editor, most, (most.0 + 10.0, most.1 + 6.0))?;
    assert_eq!(
        editor.document().ui["chips"]["most"],
        json!({ "x": 250, "y": 386 })
    );
    editor.update(Message::Sidebar(Toggle("wide".into())));
    let chip = |name: &str| Lies::Chip(name.into());
    let places = |editor: &Editor| {
        ["most", "wide"].map(|name| {
            editor.shown().chips[name]
                .bounds
                .position()
        })
    };
    // both are selected, so the one it is let go on goes along
    editor.update(Message::Selected(vec![chip("most"), chip("wide")]));
    let (most, wide) = (middle(&editor, "most"), middle(&editor, "wide"));
    let from = places(&editor);
    carried(&mut editor, most, wide)?;
    let to = places(&editor);
    assert_ne!(to[0], from[0]);
    assert_eq!(to[0] - from[0], to[1] - from[1]);
    // one that is not selected moves itself alone
    editor.update(Message::Selected(vec![chip("wide")]));
    let before = editor
        .document()
        .clone();
    let (most, wide) = (middle(&editor, "most"), middle(&editor, "wide"));
    carried(&mut editor, most, wide)?;
    assert_eq!(editor.document(), &before);
    // a copy takes none of the selected along
    editor.update(Message::Selected(vec![chip("most"), chip("wide")]));
    editor.update(Message::Carry(Copies(true)));
    carried(&mut editor, most, wide)?;
    assert_eq!(editor.document(), &before);
    Ok(())
}

#[test]
fn what_is_let_go_on_the_canvas_of_a_group_goes_back() -> Result {
    let mut editor = listed()?;
    let before = editor
        .document()
        .clone();
    editor.update(Message::Show(Canvas::Group("trim".into())));
    let most = line(&editor, "most")?;
    carried(&mut editor, (24.0, most), (700.0, 500.0))?;
    assert_eq!(editor.document(), &before);
    Ok(())
}

#[test]
fn what_a_field_holds_let_go_on_the_sidebar_is_an_entry_of_the_file_that_the_field_names() -> Result
{
    let (mut editor, _) = opened(file())?;
    editor.update(Message::Command(Command::Names));
    let label = seen(&editor, "n")?;
    carried(&mut editor, label, (40.0, 400.0))?;
    assert_eq!(args(&editor, "few")?, json!({ "n": { "$value": "value" } }));
    // it is a person's own, so the sidebar lists it, and it lies nowhere on the canvas
    let document = editor.document();
    assert_eq!(document.values["value"], json!(2));
    assert_eq!(
        document
            .ui
            .get("unnamed"),
        None
    );
    simulator(editor.view()).find("value")?;
    Ok(())
}

#[test]
fn a_press_that_does_not_move_carries_nothing() -> Result {
    let (mut editor, _) = opened(file())?;
    let most = middle(&editor, "most");
    carried(&mut editor, most, (most.0 + 2.0, most.1))?;
    assert_eq!(
        editor.document().ui["chips"]["most"],
        json!({ "x": 240, "y": 380 })
    );
    Ok(())
}

#[test]
fn what_is_let_go_outside_the_window_goes_back_and_the_next_press_drops_nothing() -> Result {
    let (mut editor, _) = opened(file())?;
    let before = editor
        .document()
        .clone();
    let most = middle(&editor, "most");
    carried(&mut editor, most, (-40.0, 300.0))?;
    let bare = (700.0, 500.0);
    after(&mut editor, |simulator| {
        moved(simulator, bare);
        Ok(())
    })?;
    press(&mut editor, &[bare]);
    assert_eq!(editor.document(), &before);
    Ok(())
}

#[test]
fn what_is_carried_goes_back_when_the_file_changes_under_it() -> Result {
    let laid = json!({ "x": 20, "y": 20, "open": true, "w": 370, "h": 290 });
    let (one, few) = (
        limit("one", Value::Null, json!({ "x": 20, "y": 340 })),
        limit("few", Value::Null, laid),
    );
    let (mut editor, _) = opened(json!({ "nodes": [one, few] }))?;
    let before = editor
        .document()
        .clone();
    editor.update(Message::Edit(Edit::Remove(File, vec![0])));
    let label = seen(&editor, "n")?;
    lifted(&mut editor, label, (700.0, 500.0))?;
    // the node that comes back stands where the one stood that the 2 was lifted out of
    editor.update(Message::Command(Command::Undo));
    after(&mut editor, |simulator| {
        moved(simulator, (700.0, 500.0));
        simulator.simulate([left(false)]);
        Ok(())
    })?;
    assert_eq!(editor.document(), &before);
    Ok(())
}

#[test]
fn with_alt_held_a_drop_is_a_copy_of_what_the_name_holds() -> Result {
    let (mut editor, _) = opened(file())?;
    let (most, n) = (middle(&editor, "most"), seen(&editor, "2")?);
    after(&mut editor, |simulator| {
        let alt = keyboard::Event::ModifiersChanged(Modifiers::ALT);
        simulator.simulate([Event::Keyboard(alt)]);
        Ok(())
    })?;
    carried(&mut editor, most, n)?;
    assert_eq!(args(&editor, "few")?, json!({ "n": 7 }));
    Ok(())
}

#[test]
fn an_entry_carried_by_its_grip_onto_the_canvas_lies_there_as_a_chip() -> Result {
    let (mut editor, _) = opened(file())?;
    editor.update(Message::Command(Command::Names));
    let wide = seen(&editor, "wide")?;
    carried(&mut editor, (GRIP, wide.1), (700.0, 500.0))?;
    // where the cursor shows it, a little away from itself; the canvas begins beside the sidebar
    let lies = Point::new(700.0 - extent::XL - 1.0, 500.0 - BAR) + AWAY;
    assert_eq!(
        editor.shown().chips["wide"]
            .bounds
            .position(),
        Point::new(lies.x.round(), lies.y.round())
    );
    Ok(())
}

#[test]
fn a_name_let_go_on_what_a_chain_starts_from_takes_the_place_of_that_alone() -> Result {
    let (start, wide) = (json!({ "Column": "start" }), json!({ "$expr": "wide" }));
    let named = |from: &Value| json!({ "Alias": [from, "named"] });
    for (held, left) in [
        (named(&start), named(&wide)),
        (start, wide),
    ] {
        let mut fields = file();
        fields["nodes"][2]["args"]["predicates"] = json!([held]);
        fields["ui"]["chips"] = json!({ "wide": { "x": 240, "y": 380 } });
        let (mut editor, _) = opened(fields)?;
        let (chip, column) = (middle(&editor, "wide"), seen(&editor, "start")?);
        carried(&mut editor, chip, column)?;
        assert_eq!(args(&editor, "kept")?["predicates"], json!([left]));
    }
    Ok(())
}
