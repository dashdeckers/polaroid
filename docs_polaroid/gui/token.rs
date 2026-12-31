//! A name in a field: the pill it is shown as, the cross that takes it out, and the pick that
//! puts one where a chain starts from nothing.

use iced::keyboard::key::Named;
use iced::{Event, Point, mouse};
use polaroid_core::Pointer;
use polaroid_gui::sidebar::Message::{Search, Toggle};
use polaroid_gui::theme::tile::PAD;
use polaroid_gui::{Command, Message};
use polaroid_iced::theme::{control, spacing};
use serde_json::json;

use crate::carry::{args, carried, file};
use crate::chain::seen;
use crate::entry::tell;
use crate::iced_tests::kit::simulator;
use crate::{BAR, Result, after, opened, press};

#[test]
fn a_name_in_a_field_is_a_pill_of_the_name_and_the_cross_of_its_line_takes_it_out() -> Result {
    let mut named = file();
    named["nodes"][1]["args"]["n"] = json!({ "$value": "most" });
    let (mut editor, _) = opened(named)?;
    let most = seen(&editor, "@most")?;
    // the cross stands at the end of the line, beside the room of the scroll bar
    let card = editor.shown().cards[1].bounds;
    let cross = card.x + card.width - PAD - spacing::L - control::S / 2.0;
    press(&mut editor, &[(cross, most.1)]);
    assert_eq!(args(&editor, "few")?, json!({}));
    assert!(
        simulator(editor.view())
            .find("@most")
            .is_err()
    );
    Ok(())
}

#[test]
fn where_a_chain_starts_from_nothing_a_name_of_the_file_is_picked_for_it() -> Result {
    let mut named = file();
    named["nodes"][2]["args"]["predicates"] = json!([null]);
    let (mut editor, _) = opened(named)?;
    after(&mut editor, |simulator| {
        simulator.click("pl.…")?;
        simulator.click("@wide")?;
        Ok(())
    })?;
    assert_eq!(
        args(&editor, "kept")?["predicates"],
        json!([{ "$expr": "wide" }])
    );
    Ok(())
}

#[test]
fn a_name_where_a_chain_starts_is_built_on_as_any_start_is() -> Result {
    for named in [
        json!({ "$expr": "wide" }),
        json!({ "Literal": { "$value": "most" } }),
    ] {
        let mut file = file();
        file["nodes"][2]["args"]["predicates"] = json!([named]);
        let (editor, _) = opened(file)?;
        let kept = &editor.shown().cards[2].form;
        assert!(
            kept.chains
                .contains_key(&Pointer::from("/predicates/0"))
        );
    }
    Ok(())
}

#[test]
fn a_value_picked_where_a_chain_starts_stands_under_a_literal_as_one_let_go_there_does() -> Result {
    let mut named = file();
    named["nodes"][2]["args"]["predicates"] = json!([null]);
    let (mut editor, _) = opened(named)?;
    after(&mut editor, |simulator| {
        simulator.click("pl.…")?;
        simulator.typewrite("@most");
        simulator.tap_key(Named::Enter);
        Ok(())
    })?;
    assert_eq!(
        args(&editor, "kept")?["predicates"],
        json!([{ "Literal": { "$value": "most" } }])
    );
    Ok(())
}

#[test]
fn where_a_chain_starts_every_name_of_the_file_is_offered_but_that_of_the_entry_it_stands_in()
-> Result {
    let mut named = file();
    named["expressions"]["empty"] = json!(null);
    let (mut editor, _) = opened(named)?;
    editor.update(Message::Command(Command::Names));
    tell(&mut editor, Toggle("empty".into()));
    for (typed, picked) in [
        ("@empty", json!(null)),
        ("@wide", json!({ "$expr": "wide" })),
    ] {
        after(&mut editor, |simulator| {
            simulator.click("pl.…")?;
            simulator.typewrite(typed);
            simulator.tap_key(Named::Enter);
            Ok(())
        })?;
        assert_eq!(
            editor
                .document()
                .expressions["empty"],
            picked
        );
    }
    Ok(())
}

#[test]
fn a_pill_let_go_on_a_number_changes_nothing_and_on_the_canvas_lays_its_chip_and_stays() -> Result {
    let (mut editor, _) = opened(file())?;
    let (wide, n) = (seen(&editor, "@wide")?, seen(&editor, "2")?);
    carried(&mut editor, wide, n)?;
    // an expression is no value, so the number takes none
    assert_eq!(args(&editor, "few")?, json!({ "n": 2 }));
    let canvas = (600.0, 420.0 + BAR);
    carried(&mut editor, wide, canvas)?;
    let kept = args(&editor, "kept")?;
    assert_eq!(kept["predicates"], json!([{ "$expr": "wide" }]));
    assert!(
        editor
            .shown()
            .chips
            .contains_key("wide")
    );
    Ok(())
}

#[test]
fn a_pill_says_what_it_names_while_the_cursor_rests_on_it_as_python_writes_it() -> Result {
    let (editor, _) = opened(file())?;
    let wide = Point::from(seen(&editor, "@wide")?);
    let mut simulator = simulator(editor.view());
    assert!(
        simulator
            .find(r#"pl.col("n")"#)
            .is_err()
    );
    simulator.point_at(wide);
    simulator.simulate([Event::Mouse(
        mouse::Event::CursorMoved { position: wide },
    )]);
    simulator.find(r#"pl.col("n")"#)?;
    Ok(())
}

#[test]
fn a_double_press_on_a_pill_lays_its_entry_open_in_the_sidebar_and_shows_the_sidebar() -> Result {
    let (mut editor, _) = opened(file())?;
    // the sidebar is hidden, and what is searched for has no word of the entry
    tell(&mut editor, Search("most".to_owned()));
    let wide = seen(&editor, "@wide")?;
    assert!(seen(&editor, "used by kept").is_err());
    press(&mut editor, &[wide, wide]);
    seen(&editor, "used by kept")?;
    Ok(())
}
