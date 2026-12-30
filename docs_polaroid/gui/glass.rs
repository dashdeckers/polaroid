//! The glass: the marks it lists, and the cards it rings by those that are ticked.

use iced::Color;
use polaroid_edit::List;
use polaroid_gui::glass::{self, Mark, Role};
use polaroid_gui::tags::PALETTE;
use polaroid_gui::{Command, Editor, Keys, Message};
use polaroid_iced::theme::{Scheme, control, light, spacing};
use serde_json::{Value, json};

use crate::iced_tests::kit::{WINDOW, drag, is_alike, shot, simulator};
use crate::mode::{click, says};
use crate::select::shift;
use crate::sidebar::named;
use crate::tags::rename;
use crate::{Result, SOUND, after, document, opened, press};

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
fn the_glass_lists_the_tags_of_the_file_and_after_a_line_what_a_node_is_to_a_run() -> Result {
    let listed = glass::listed(&*document(marked())?);
    let roles = [
        Role::Source,
        Role::Sink,
        Role::Kept,
        Role::Stopped,
    ];
    let marks = ["cold", "hot"]
        .map(|tag| Mark::Tag(tag.to_owned()))
        .into_iter()
        .chain(roles.map(Mark::Role));
    assert_eq!(listed, Vec::from_iter(marks));
    // the roles read as the controls of a card do, and no category of blocks is listed
    let (mut editor, _) = opened(marked())?;
    press(&mut editor, &[(774.0, 574.0)]);
    let reads = |text| says(&editor, text);
    assert!(
        [
            "Source", "Sink", "Keep", "Stop"
        ]
        .map(reads)
            == [true; 4]
    );
    assert!(!reads("Filter") && !reads("Other"));
    Ok(())
}

#[test]
fn a_ticked_tag_rings_the_card_that_carries_it_and_the_one_that_uses_a_name_that_does() -> Result {
    let (mut editor, _) = opened(marked())?;
    let hot = ringed(&mut editor, [Mark::Tag("hot".to_owned())]);
    assert_eq!(hot, [vec![hue(0)], vec![]]);
    let both = ringed(&mut editor, [Mark::Tag("cold".to_owned())]);
    assert_eq!(both, [vec![hue(0)], vec![hue(1)]]);

    // the card of a group bears what a node in it does
    let mut grouped = marked();
    let limit = grouped["nodes"][1].take();
    grouped["nodes"][1] = json!({ "id": "group", "block": "trim" });
    grouped["groups"] = json!({ "trim": { "nodes": [limit] } });
    let (mut editor, _) = opened(grouped)?;
    let cold = ringed(&mut editor, [Mark::Tag("cold".to_owned())]);
    assert_eq!(cold, [vec![], vec![hue(1)]]);
    Ok(())
}

/// Returns what the four roles, all ticked, ring of a table, a stopped limit and a sink.
fn roles() -> Result<Vec<Vec<Color>>> {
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
    Ok(ringed(&mut editor, roles.map(Mark::Role)))
}

#[test]
fn a_ticked_role_rings_what_is_kept_or_stopped_or_reads_no_frame_or_writes() -> Result {
    let [kept, stopped, source, sink] = [
        0xD000F0, 0x66789C, 0x6366F1, 0xA87900,
    ]
    .map(Color::from_packed_rgb8);
    assert_eq!(
        roles()?,
        [
            vec![kept, source],
            vec![kept, stopped],
            vec![sink]
        ]
    );
    Ok(())
}

#[test]
fn no_role_has_the_hue_of_a_tag() -> Result {
    let tags = PALETTE.map(Color::from_packed_rgb8);
    assert!(
        roles()?
            .iter()
            .flatten()
            .all(|ring| !tags.contains(ring))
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
fn a_tag_named_anew_keeps_its_tick() -> Result {
    let (mut editor, _) = opened(marked())?;
    ringed(&mut editor, [Mark::Tag("hot".to_owned())]);
    editor.update(Message::Command(Command::Names));
    click(&mut editor, "tags")?;
    rename(&mut editor, "hot", "warm")?;
    assert_eq!(ringed(&mut editor, []), [vec![hue(0)], vec![]]);
    // the limit has `cold` of the value it uses
    rename(&mut editor, "warm", "cold")?;
    assert_eq!(ringed(&mut editor, []), [vec![hue(1)], vec![hue(1)]]);
    Ok(())
}

#[test]
fn a_tag_that_is_gone_and_comes_again_is_not_ticked() -> Result {
    let (mut editor, _) = opened(marked())?;
    let hot = ringed(&mut editor, [Mark::Tag("hot".to_owned())]);
    assert_eq!(hot, [vec![hue(0)], vec![]]);
    after(&mut editor, |window| {
        window.simulate(shift());
        drag(window, (SOUND.0 + 40.0, SOUND.1 + 40.0), &[], true);
        Ok(())
    })?;
    editor.update(Message::Command(Command::Delete));
    assert_eq!(
        editor
            .document()
            .nodes
            .len(),
        1
    );
    editor.update(Message::Command(Command::Undo));
    assert_eq!(ringed(&mut editor, []), [vec![], vec![]]);
    Ok(())
}

#[test]
fn the_glass_is_lit_while_a_mark_is_ticked_and_its_menu_opens_at_a_press_and_closes_beside()
-> Result {
    let (mut editor, _) = opened(marked())?;
    let scheme = Scheme::of(&light());
    // the glass is in the lower right corner of the window, and its first line 150 over it
    let (glass, first) = ((774.0, 574.0), (723.0, 424.0));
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
fn the_menu_of_the_glass_lies_over_its_button_and_as_far_from_the_edge_of_the_window() -> Result {
    let (mut editor, _) = opened(marked())?;
    press(&mut editor, &[(774.0, 574.0)]);
    let last = simulator(editor.view())
        .find("Stop")?
        .bounds();
    // the sheet has a border of room of its own around its lines
    let right = last.x + last.width + spacing::S;
    assert_eq!(right, WINDOW.width - spacing::S);
    // the button is under the end of the sheet: a press there opens the menu again
    let half = control::M / 2.0;
    let button = (right - half, last.y + last.height + spacing::S + half);
    press(&mut editor, &[(300.0, 500.0)]);
    assert!(!says(&editor, "Sink"));
    press(&mut editor, &[button]);
    assert!(says(&editor, "Sink"));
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
