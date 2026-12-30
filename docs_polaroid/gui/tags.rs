//! Tags: what a name or a node carries, picked at a right press, and the list of them.

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use iced::{Event, Point, Vector, mouse};
use polaroid_edit::{List, Spot};
use polaroid_gui::tags::{self, Carrier, PALETTE};
use polaroid_gui::{
    Canvas,
    Chosen,
    Command,
    Editor,
    Keys,
    Message,
    Shown,
    Told,
    clipboard,
    sidebar,
};
use polaroid_iced::theme::{extent, light, spacing};
use serde_json::{Value, json};

use crate::entry::{CROSS, line, tell};
use crate::iced_tests::kit::{drag, focused, pressed, shot, simulator};
use crate::mode::{click, says};
use crate::open::{middle, typed_in, windowed};
use crate::select::shift;
use crate::sidebar::{listed, named, search};
use crate::{Result, SOUND, after, document, press};

/// Presses the right button at `at` in the window of `editor`.
pub(crate) fn right(
    editor: &mut Editor,
    at: (f32, f32),
) -> Result {
    let position = Point::from(at);
    after(editor, |simulator| {
        simulator.point_at(position);
        simulator.simulate([
            Event::Mouse(mouse::Event::CursorMoved { position }),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
        ]);
        Ok(())
    })?;
    Ok(())
}

/// Types `tag` into the picker that is open in `editor` and presses Enter there.
pub(crate) fn enter(
    editor: &mut Editor,
    tag: &str,
) {
    editor.update(Message::Tags(tags::Message::Typed(tag.to_owned())));
    editor.update(Message::Tags(tags::Message::Entered));
}

/// Has the entry `name` of `editor` carry `tag`, through the picker of its name.
pub(crate) fn tag(
    editor: &mut Editor,
    name: &str,
    tag: &str,
) -> Result {
    let at = line(editor, name)?;
    right(editor, (150.0, at))?;
    enter(editor, tag);
    press(editor, &[(600.0, 500.0)]);
    Ok(())
}

/// Returns what the `ui` of the file of `editor` keeps at `at`.
fn kept(
    editor: &Editor,
    at: &str,
) -> Value {
    let ui = &editor.document().ui;
    ui.pointer(at)
        .cloned()
        .unwrap_or_default()
}

#[test]
fn a_right_press_on_the_name_of_an_entry_opens_the_picker_of_its_tags_and_a_press_beside_closes_it()
-> Result {
    let mut editor = listed()?;
    enter(&mut editor, "hot");
    assert_eq!(kept(&editor, "/tags"), Value::Null);
    let most = line(&editor, "most")?;
    right(&mut editor, (150.0, most))?;
    enter(&mut editor, "hot");
    assert_eq!(kept(&editor, "/tags"), json!({ "most": ["hot"] }));
    press(&mut editor, &[(600.0, 500.0)]);
    enter(&mut editor, "cold");
    assert_eq!(kept(&editor, "/tags"), json!({ "most": ["hot"] }));
    Ok(())
}

#[test]
fn a_press_anywhere_on_a_line_of_ticks_ticks_it() -> Result {
    let mut editor = listed()?;
    tag(&mut editor, "most", "hot")?;
    let least = line(&editor, "least")?;
    right(&mut editor, (150.0, least))?;
    after(&mut editor, |simulator| {
        simulator.click("hot")?;
        Ok(())
    })?;
    assert_eq!(
        kept(&editor, "/tags"),
        json!({ "most": ["hot"], "least": ["hot"] })
    );
    press(&mut editor, &[(600.0, 500.0)]);
    press(&mut editor, &[(774.0, 574.0)]);
    after(&mut editor, |simulator| {
        simulator.click("Source")?;
        Ok(())
    })?;
    let sound = &editor.shown().cards[&Keys::new(editor.document()).of(&List::File)[0]];
    assert_eq!(
        editor
            .glass()
            .rings(sound, editor.document())
            .len(),
        1
    );
    Ok(())
}

#[test]
fn the_picker_of_tags_opens_with_the_caret_in_its_field_and_keeps_it_there_when_a_tag_is_entered()
-> Result {
    let mut window = windowed("picker", named())?;
    let most = middle(&mut window, "most", false)?;
    crate::open::right(&mut window, most);
    assert_eq!(typed_in(&mut window), ["new tag"]);
    window.typewrite("slow");
    window.key(Key::Named(Named::Enter), None);
    assert_eq!(window.document()["ui"]["tags"], json!({ "most": ["slow"] }));
    assert_eq!(typed_in(&mut window), ["new tag"]);
    window.told();
    window.typewrite("er");
    let typed = Message::Tags(tags::Message::Typed("er".to_owned()));
    assert!(
        window
            .told()
            .contains(&format!("{typed:?}"))
    );
    Ok(())
}

#[test]
fn the_field_for_a_new_tag_keeps_its_place_and_the_caret_when_a_tag_is_added() -> Result {
    let picking = || -> Result<Editor> {
        let mut editor = listed()?;
        let most = line(&editor, "most")?;
        right(&mut editor, (150.0, most))?;
        Ok(editor)
    };
    let typed = |text: &str| Message::Tags(tags::Message::Typed(text.to_owned()));
    // a field is found by what is typed in it
    let (mut before, mut editor) = (picking()?, picking()?);
    before.update(typed("warm"));
    let mut window = simulator(before.view());
    let field = window
        .click("warm")?
        .bounds();
    enter(&mut editor, "warm");
    editor.update(typed("cool"));
    let mut window = window.rebuild(editor.view());
    assert_eq!(focused(&mut window), 1);
    assert_eq!(
        window
            .find("cool")?
            .bounds(),
        field
    );
    Ok(())
}

#[test]
fn a_tag_new_to_the_file_takes_the_hue_the_fewest_tags_have() -> Result {
    let mut editor = listed()?;
    tag(&mut editor, "most", "hot")?;
    tag(&mut editor, "least", "cold")?;
    tag(&mut editor, "wide", "hot")?;
    let hues =
        json!({ "hot": format!("#{:06x}", PALETTE[0]), "cold": format!("#{:06x}", PALETTE[1]) });
    assert_eq!(kept(&editor, "/colors/tags"), hues);
    assert_eq!(kept(&editor, "/tags/wide"), json!(["hot"]));
    Ok(())
}

#[test]
fn a_tag_that_nothing_carries_any_more_leaves_the_file_with_its_colour() -> Result {
    let mut editor = listed()?;
    tag(&mut editor, "most", "hot")?;
    tag(&mut editor, "least", "hot")?;
    let most = Carrier::Name("most".into());
    let least = Carrier::Name("least".into());
    let off = tags::ticked(editor.document(), &most, "hot", false);
    editor.update(Message::Tags(tags::Message::Edit(off)));
    assert_eq!(kept(&editor, "/tags"), json!({ "least": ["hot"] }));
    assert_ne!(kept(&editor, "/colors/tags/hot"), Value::Null);
    let off = tags::ticked(editor.document(), &least, "hot", false);
    editor.update(Message::Tags(tags::Message::Edit(off)));
    assert_eq!(kept(&editor, "/tags"), json!({}));
    assert_eq!(kept(&editor, "/colors/tags"), json!({}));
    tag(&mut editor, "least", "hot")?;
    let hue = kept(&editor, "/colors/tags/hot");
    assert_ne!(hue, Value::Null);
    let at = line(&editor, "least")?;
    press(&mut editor, &[(CROSS, at)]);
    assert_eq!(kept(&editor, "/tags"), json!({}));
    assert_eq!(kept(&editor, "/colors/tags"), json!({}));
    // one step back brings the entry and the colour of its tag
    editor.update(Message::Command(Command::Undo));
    assert_eq!(kept(&editor, "/tags"), json!({ "least": ["hot"] }));
    assert_eq!(kept(&editor, "/colors/tags/hot"), hue);
    Ok(())
}

#[test]
fn a_tag_that_comes_with_a_pasted_card_takes_a_hue_as_a_new_one_does() -> Result {
    let (mut editor, _) = crate::opened(named())?;
    let plate = (SOUND.0 + 40.0, SOUND.1 + 40.0);
    right(&mut editor, plate)?;
    enter(&mut editor, "hot");
    press(&mut editor, &[(300.0, 500.0)]);
    after(&mut editor, |window| {
        window.simulate(shift());
        drag(window, plate, &[], true);
        Ok(())
    })?;
    // the program reads the clock for a copy, so the copy is told and not pressed
    let copy = clipboard::Message::Copy("10:00".to_owned(), false);
    editor.update(Message::Clipboard(copy));
    click(&mut editor, "New")?;
    assert_eq!(kept(&editor, "/colors"), Value::Null);
    editor.update(Message::Command(Command::Paste));
    let pasted = &editor
        .document()
        .nodes[0];
    assert_eq!(pasted.ui["tags"], json!(["hot"]));
    assert_eq!(
        kept(&editor, "/colors/tags"),
        json!({ "hot": format!("#{:06x}", PALETTE[0]) })
    );
    Ok(())
}

#[test]
fn a_file_whose_colours_are_no_object_is_edited_all_the_same() -> Result {
    for colours in [
        json!("blue"),
        json!({ "tags": [] }),
    ] {
        let mut named = named();
        named["ui"] = json!({ "colors": colours });
        let (mut editor, _) = Editor::open(document(named)?, None, Vec::new());
        tag(&mut editor, "most", "hot")?;
        assert_eq!(kept(&editor, "/tags/most"), json!(["hot"]));
        assert_eq!(kept(&editor, "/colors"), colours);
    }
    Ok(())
}

#[test]
fn a_change_of_tags_asks_no_check_and_leaves_the_file_unsaved_and_is_undone() -> Result {
    let (mut editor, _) = crate::opened(named())?;
    editor.update(Message::Command(Command::Names));
    let most = line(&editor, "most")?;
    right(&mut editor, (150.0, most))?;
    editor.update(Message::Tags(tags::Message::Typed("hot".to_owned())));
    assert_eq!(editor.update(Message::Tags(tags::Message::Entered)), []);
    assert!(editor.takes(Command::Save));
    editor.update(Message::Command(Command::Undo));
    assert_eq!(kept(&editor, "/tags/most"), Value::Null);
    Ok(())
}

#[test]
fn a_card_is_tagged_at_a_right_press_on_its_plate_and_keeps_its_tags_in_its_own_ui() -> Result {
    let (mut editor, _) = crate::opened(named())?;
    right(&mut editor, (SOUND.0 + 40.0, SOUND.1 + 40.0))?;
    enter(&mut editor, "hot");
    let sound = &editor
        .document()
        .nodes[0];
    assert_eq!(sound.ui["tags"], json!(["hot"]));
    assert_eq!(kept(&editor, "/tags"), Value::Null);
    Ok(())
}

#[test]
fn the_picker_opens_at_the_press_and_at_its_full_size_whatever_the_zoom() -> Result {
    let (mut editor, _) = crate::opened(named())?;
    let position = Point::new(SOUND.0 + 40.0, SOUND.1 + 40.0);
    // the plate stays under the cursor while the wheel makes it small
    after(&mut editor, |simulator| {
        simulator.point_at(position);
        let delta = mouse::ScrollDelta::Lines { x: 0.0, y: -5.0 };
        simulator.simulate([
            Event::Mouse(mouse::Event::CursorMoved { position }),
            Event::Mouse(mouse::Event::WheelScrolled { delta }),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
        ]);
        Ok(())
    })?;
    editor.update(Message::Tags(tags::Message::Typed("hot".to_owned())));
    let field = simulator(editor.view())
        .find("hot")?
        .bounds();
    assert_eq!(
        field.position(),
        position + Vector::new(spacing::S, spacing::S)
    );
    assert_eq!(field.width, extent::S);
    Ok(())
}

#[test]
fn a_card_has_the_tags_of_the_names_its_node_uses() -> Result {
    let mut named = named();
    named["nodes"][1]["args"]["n"] = json!({ "$value": "most" });
    let (mut editor, _) = Editor::open(document(named)?, None, Vec::new());
    tag(&mut editor, "most", "hot")?;
    tag(&mut editor, "least", "cold")?;
    let keys = Keys::new(editor.document());
    let through = |at: usize| {
        editor.shown().cards[&keys.of(&List::File)[at]]
            .through
            .clone()
    };
    assert_eq!(through(0), Vec::<String>::new());
    assert_eq!(through(1), ["hot"]);
    Ok(())
}

#[test]
fn the_card_of_a_group_has_the_tags_of_the_nodes_in_it_and_of_the_names_they_use() -> Result {
    let limit = json!({ "id": "first", "block": "limit", "args": { "n": { "$value": "most" } } });
    let mut file = named();
    file["nodes"][0] = json!({ "id": "out", "block": "outer" });
    file["groups"] = json!({
        "outer": { "nodes": [{ "id": "in", "block": "inner", "ui": { "tags": ["mid"] } }] },
        "inner": { "nodes": [limit, { "id": "n", "block": "note", "ui": { "tags": ["deep"] } }] },
    });
    file["ui"] = json!({ "tags": { "most": ["hot"] } });
    let through = |shows: Canvas| {
        let document = document(file.clone())?;
        let chosen = Chosen {
            canvas: shows,
            ..Chosen::default()
        };
        let keys = Keys::new(&document);
        let shown = Shown::new(&document, &chosen, &keys, &Told::default(), 0);
        let through: Vec<Vec<String>> = shown
            .cards
            .into_values()
            .map(|card| card.through)
            .collect();
        Ok::<_, Box<dyn std::error::Error>>(through)
    };
    assert_eq!(through(Canvas::File)?[0], ["hot", "mid", "deep"]);
    // a card has its own tags beside those, and a node of a group no tag of its neighbour
    assert_eq!(through(Canvas::Inside("out".into()))?, [["hot", "deep"]]);
    let inner = through(Canvas::Inside("out/in".into()))?;
    assert_eq!(
        inner,
        [
            vec!["hot".to_owned()],
            Vec::new()
        ]
    );
    Ok(())
}

#[test]
fn an_entry_that_is_renamed_keeps_its_tags() -> Result {
    let mut editor = listed()?;
    tag(&mut editor, "most", "hot")?;
    tell(
        &mut editor,
        sidebar::Message::Typed("most".into(), "peak".to_owned()),
    );
    tell(&mut editor, sidebar::Message::Entered("most".into()));
    assert_eq!(kept(&editor, "/tags"), json!({ "peak": ["hot"] }));
    Ok(())
}

#[test]
fn the_search_finds_an_entry_by_a_tag_it_carries() -> Result {
    let mut editor = listed()?;
    tag(&mut editor, "most", "hot")?;
    search(&mut editor, "ho");
    assert!(says(&editor, "most") && !says(&editor, "least"));
    Ok(())
}

/// Returns an editor whose value and whose first node carry `hot`, with the tags listed.
fn tagged() -> Result<Editor> {
    let mut editor = listed()?;
    tag(&mut editor, "most", "hot")?;
    let sound = Carrier::Node(Spot {
        list: List::File,
        at: 0,
    });
    let on = tags::ticked(editor.document(), &sound, "hot", true);
    editor.update(Message::Tags(tags::Message::Edit(on)));
    tell(&mut editor, sidebar::Message::Listing);
    Ok(editor)
}

#[test]
fn the_tags_of_the_file_are_listed_and_one_named_anew_is_called_so_everywhere() -> Result {
    let mut editor = tagged()?;
    assert!(says(&editor, "hot") && says(&editor, "2"));
    let named = |new: &str| tags::Message::Named("hot".to_owned(), new.to_owned());
    editor.update(Message::Tags(named("warm")));
    assert_eq!(kept(&editor, "/tags/most"), json!(["hot"]));
    editor.update(Message::Tags(tags::Message::Renamed));
    assert_eq!(kept(&editor, "/tags/most"), json!(["warm"]));
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .ui["tags"],
        json!(["warm"])
    );
    assert_eq!(
        kept(&editor, "/colors/tags"),
        json!({ "warm": format!("#{:06x}", PALETTE[0]) })
    );
    Ok(())
}

/// Types `new` over the name of the tag `old` in the list of tags of `editor`, and presses Enter.
pub(crate) fn rename(
    editor: &mut Editor,
    old: &str,
    new: &str,
) -> Result {
    after(editor, |window| {
        window.click(old)?;
        window.simulate([pressed(
            Key::Character("a".into()),
            Modifiers::COMMAND,
        )]);
        window.typewrite(new);
        window.tap_key(Named::Enter);
        Ok(())
    })?;
    Ok(())
}

#[test]
fn two_tags_given_one_name_are_one() -> Result {
    let mut editor = tagged()?;
    tag(&mut editor, "most", "cold")?;
    tag(&mut editor, "least", "cold")?;
    rename(&mut editor, "hot", "cold")?;
    assert_eq!(
        kept(&editor, "/tags"),
        json!({ "most": ["cold"], "least": ["cold"] })
    );
    let sound = &editor
        .document()
        .nodes[0];
    assert_eq!(sound.ui["tags"], json!(["cold"]));
    assert_eq!(
        kept(&editor, "/colors/tags"),
        json!({ "cold": format!("#{:06x}", PALETTE[1]) })
    );
    Ok(())
}

#[test]
fn a_tag_is_not_named_as_nothing() -> Result {
    let mut editor = tagged()?;
    let before = editor
        .document()
        .clone();
    rename(&mut editor, "hot", " ")?;
    assert_eq!(editor.document(), &before);
    Ok(())
}

#[test]
fn enter_names_the_tag_and_leaves_its_field() -> Result {
    let mut file = named();
    file["ui"]["tags"] = json!({ "most": ["hot"], "least": ["cold"] });
    let mut window = windowed("renamed", file)?;
    let tags = middle(&mut window, "tags", false)?;
    window.click(tags);
    let cold = middle(&mut window, "cold", true)?;
    window.click(cold);
    window.key(Key::Named(Named::Home), None);
    window.typewrite("s");
    assert_eq!(typed_in(&mut window), ["scold"]);
    window.key(Key::Named(Named::Enter), None);
    // the tag `hot` stands in the line where the caret was
    assert_eq!(typed_in(&mut window), Vec::<String>::new());
    let renamed = json!({ "most": ["hot"], "least": ["scold"] });
    assert_eq!(window.document()["ui"]["tags"], renamed);
    window.typewrite("x");
    assert_eq!(window.document()["ui"]["tags"], renamed);
    Ok(())
}

#[test]
fn the_dot_of_a_listed_tag_gives_it_the_next_hue_and_a_tag_taken_off_is_on_nothing() -> Result {
    let mut editor = tagged()?;
    let hot = line(&editor, "hot")?;
    press(&mut editor, &[(24.0, hot)]);
    assert_eq!(
        kept(&editor, "/colors/tags/hot"),
        json!(format!("#{:06x}", PALETTE[1]))
    );
    // the list is longer than the window is high, so its cross lies left of where an entry's is
    let off = tags::retagged(editor.document(), "hot", None).ok_or("hot is carried")?;
    editor.update(Message::Tags(tags::Message::Edit(off)));
    assert_eq!(kept(&editor, "/tags"), json!({}));
    assert_eq!(kept(&editor, "/colors/tags"), json!({}));
    assert_eq!(
        editor
            .document()
            .nodes[0]
            .ui["tags"],
        Value::Null
    );
    Ok(())
}

#[test]
fn the_picker_of_a_card_and_the_list_of_tags_are_pictured() -> Result {
    let mut editor = tagged()?;
    tag(&mut editor, "least", "cold")?;
    tag(&mut editor, "wide", "cold")?;
    let plate = simulator(editor.view())
        .find("sound")?
        .bounds();
    right(&mut editor, (plate.x - 60.0, plate.y + 20.0))?;
    shot(&mut simulator(editor.view()), &light(), "gui-tags")?;
    Ok(())
}
