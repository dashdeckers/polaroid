//! A name in a field: the pill it is shown as, the cross that takes it out, and the pick that
//! puts one where a chain starts from nothing.

use serde_json::json;

use crate::carry::{args, carried, file};
use crate::chain::seen;
use crate::iced_tests::kit::simulator;
use crate::{BAR, Result, after, opened, press};

#[test]
fn a_name_in_a_field_is_a_pill_of_the_name_and_the_cross_of_its_line_takes_it_out() -> Result {
    let mut named = file();
    named["nodes"][1]["args"]["n"] = json!({ "$value": "most" });
    let (mut editor, _) = opened(named)?;
    let most = seen(&editor, "@most")?;
    // the cross stands at the end of the line, under that of the card
    let card = editor.shown().cards[1].bounds;
    press(&mut editor, &[(card.x + card.width - 24.0, most.1)]);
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
        simulator.click("@…")?;
        simulator.click("wide")?;
        Ok(())
    })?;
    assert_eq!(
        args(&editor, "kept")?["predicates"],
        json!([{ "$expr": "wide" }])
    );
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
