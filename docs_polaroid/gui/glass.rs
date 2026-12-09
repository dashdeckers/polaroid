//! The glass: the marks it lists, and the cards it rings by those that are ticked.

use iced::Color;
use polaroid_edit::List;
use polaroid_gui::glass::{self, Mark, Role};
use polaroid_gui::tags::{self, PALETTE};
use polaroid_gui::{Command, Editor, Keys, Message, catalog, sidebar};
use polaroid_iced::theme::{Scheme, light};
use serde_json::{Value, json};

use crate::iced_tests::kit::{is_alike, shot, simulator};
use crate::mode::says;
use crate::sidebar::named;
use crate::{Result, document, opened, press};

/// Returns `named()` with a tag on its value, which its limit uses, and one on its table.
fn marked() -> Value {
    let mut marked = named();
    marked["nodes"][0]["ui"]["tags"] = json!(["hot"]);
    marked["nodes"][1]["args"]["n"] = json!({ "$value": "most" });
    marked["nodes"][1]["ui"]["stopped"] = json!(true);
    let hues =
        json!({ "hot": format!("#{:06x}", PALETTE[0]), "cold": format!("#{:06x}", PALETTE[1]) });
    marked["ui"] = json!({ "tags": { "most": ["cold"] }, "colors": { "tags": hues } });
    marked
}

/// Returns the colours that the cards of `editor` are ringed in, once each of `marks` is ticked.
fn ringed(
    editor: &mut Editor,
    marks: impl IntoIterator<Item = Mark>,
) -> Vec<Vec<Color>> {
    for mark in marks {
        editor.update(Message::Glass(glass::Message::Tick(mark)));
    }
    let keys = Keys::new(editor.document());
    keys.of(&List::File)
        .iter()
        .map(|key| {
            let card = &editor.shown().cards[key];
            editor
                .glass()
                .rings(card, editor.document())
        })
        .collect()
}

/// Returns the hue of the palette at `at`.
fn hue(at: usize) -> Color {
    Color::from_packed_rgb8(PALETTE[at])
}

#[test]
fn the_glass_lists_the_tags_of_the_file_then_the_categories_of_blocks_then_the_roles() -> Result {
    let listed = glass::listed(&*document(marked())?);
    let categories = [
        "Source / Sink",
        "Transform",
        "Filter",
        "Reshape",
        "Notes",
        "Plots",
        "Other",
    ];
    let roles = [
        Role::Kept,
        Role::Stopped,
        Role::Source,
        Role::Sink,
    ];
    let marks = ["cold", "hot"]
        .map(|tag| Mark::Tag(tag.to_owned()))
        .into_iter()
        .chain(categories.map(Mark::Category))
        .chain(roles.map(Mark::Role));
    assert_eq!(listed, Vec::from_iter(marks));
    Ok(())
}

#[test]
fn a_ticked_tag_rings_the_card_that_carries_it_and_the_one_that_uses_a_name_that_does() -> Result {
    let (mut editor, _) = opened(marked())?;
    let hot = ringed(&mut editor, [Mark::Tag("hot".to_owned())]);
    assert_eq!(hot, [vec![hue(0)], vec![]]);
    let both = ringed(&mut editor, [Mark::Tag("cold".to_owned())]);
    assert_eq!(both, [vec![hue(0)], vec![hue(1)]]);
    Ok(())
}

#[test]
fn a_ticked_category_rings_the_cards_of_its_blocks() -> Result {
    let (mut editor, _) = opened(marked())?;
    let rings = ringed(
        &mut editor,
        [
            Mark::Category("Filter"),
            Mark::Category("Other"),
        ],
    );
    assert_eq!(rings, [vec![], vec![hue(6)]]);
    Ok(())
}

#[test]
fn a_ticked_role_rings_what_is_kept_or_stopped_or_reads_no_frame_or_writes() -> Result {
    let mut marked = marked();
    let sink = json!({ "id": "out", "block": "write_csv", "inputs": ["few/frame"] });
    marked["nodes"]
        .as_array_mut()
        .ok_or("no nodes")?
        .push(sink);
    marked["nodes"][2]["args"] = json!({ "path": "few.csv" });
    let (mut editor, _) = opened(marked)?;
    let roles = [
        Role::Kept,
        Role::Stopped,
        Role::Source,
        Role::Sink,
    ];
    let rings = ringed(&mut editor, roles.map(Mark::Role));
    assert_eq!(
        rings,
        [
            vec![hue(4), hue(0)],
            vec![hue(4), hue(5)],
            vec![hue(1)]
        ]
    );
    Ok(())
}

#[test]
fn a_mark_ticked_again_rings_nothing_any_more() -> Result {
    let (mut editor, _) = opened(marked())?;
    let kept = || [Mark::Role(Role::Kept)];
    assert_ne!(ringed(&mut editor, kept()), [vec![], vec![]]);
    assert_eq!(ringed(&mut editor, kept()), [vec![], vec![]]);
    Ok(())
}

#[test]
fn the_categories_are_listed_under_the_tags_and_the_dot_of_one_gives_it_a_hue_the_file_keeps()
-> Result {
    let (mut editor, _) = opened(marked())?;
    editor.update(Message::Command(Command::Names));
    editor.update(Message::Sidebar(sidebar::Message::Listing));
    assert!(says(&editor, "Filter") && says(&editor, "Other"));
    let filter = || [Mark::Category("Filter")];
    assert_eq!(ringed(&mut editor, filter()), [vec![], vec![hue(6)]]);
    let next = tags::repainted(editor.document(), catalog::KIND, "Filter");
    editor.update(Message::Tags(tags::Message::Edit(next)));
    let kept = &editor.document().ui["colors"]["categories"]["Filter"];
    assert_eq!(*kept, json!(format!("#{:06x}", PALETTE[0])));
    ringed(&mut editor, filter());
    assert_eq!(ringed(&mut editor, filter()), [vec![], vec![hue(0)]]);
    Ok(())
}

#[test]
fn the_glass_is_lit_while_a_mark_is_ticked_and_its_menu_opens_at_a_press_and_closes_beside()
-> Result {
    let (mut editor, _) = opened(marked())?;
    let scheme = Scheme::of(&light());
    // the glass is in the lower right corner of the window, and its first tick 298 over it
    let (glass, first) = ((774.0, 574.0), (663.0, 276.0));
    let is_lit = |editor: &Editor| -> Result<bool> {
        let drawn = shot(&mut simulator(editor.view()), &light(), "gui-glass-lit")?;
        Ok(is_alike(
            drawn.at(glass.0 - 9.0, glass.1),
            scheme.primary.color,
        ))
    };
    press(&mut editor, &[first]);
    assert!(!is_lit(&editor)?);
    press(&mut editor, &[glass]);
    press(&mut editor, &[first]);
    assert!(is_lit(&editor)?);
    assert_eq!(ringed(&mut editor, []), [vec![], vec![hue(1)]]);
    press(&mut editor, &[(300.0, 500.0)]);
    press(&mut editor, &[first]);
    assert_eq!(ringed(&mut editor, []), [vec![], vec![hue(1)]]);
    Ok(())
}

#[test]
fn the_glass_and_the_rings_of_its_marks_are_pictured() -> Result {
    let (mut editor, _) = opened(marked())?;
    ringed(
        &mut editor,
        [
            Mark::Tag("hot".to_owned()),
            Mark::Role(Role::Kept),
        ],
    );
    press(&mut editor, &[(774.0, 574.0)]);
    shot(&mut simulator(editor.view()), &light(), "gui-glass")?;
    Ok(())
}
