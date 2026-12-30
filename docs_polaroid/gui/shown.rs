//! What a file shows: its cards, their ports and wires, and how each node stands.

use iced::{Point, Rectangle, Size};
use polaroid_core::{FrameId, NodeId};
use polaroid_edit::List;
use polaroid_gui::card::room;
use polaroid_gui::theme::card::{FIGURE, LEAST, OPEN};
use polaroid_gui::theme::tile;
use polaroid_gui::{Card, Chosen, Command, Editor, Keys, Message, Shown, Status, Told};
use polaroid_iced::Wire;
use serde_json::{Value, json};

use crate::iced_tests::kit::drag;
use crate::select::shift;
use crate::{BAR, Result, after, document, limit, opened, press, rows, shown, told};

/// Returns the card of the node `id` in `shown`.
fn card<'a>(
    shown: &'a Shown,
    id: &str,
) -> Result<&'a Card> {
    let id = NodeId::from(id);
    Ok(shown
        .cards
        .values()
        .find(|card| card.id == id)
        .ok_or("the node has a card")?)
}

/// Returns the names of the inputs of `card`.
fn inputs(card: &Card) -> Vec<&str> {
    card.inputs
        .iter()
        .map(|input| input.name.as_str())
        .collect()
}

/// Returns the names of the outputs of `card`.
fn outputs(card: &Card) -> Vec<&str> {
    card.outputs
        .iter()
        .map(|output| {
            output
                .frame
                .output
                .as_str()
        })
        .collect()
}

/// Returns where the card of the node `id` lies in `shown`.
fn place(
    shown: &Shown,
    id: &str,
) -> Result<(f32, f32)> {
    let Rectangle { x, y, .. } = card(shown, id)?.bounds;
    Ok((x, y))
}

/// Returns the wires of `shown` as the ids of the nodes and the ports they join.
fn wires(shown: &Shown) -> Vec<(String, usize, String, usize)> {
    let id = |key| {
        shown
            .cards
            .get(key)
            .map(|card| card.id.to_string())
            .unwrap_or_default()
    };
    shown
        .wires
        .iter()
        .map(|Wire { from, to }| (id(&from.0), from.1, id(&to.0), to.1))
        .collect()
}

#[test]
fn a_card_is_a_tile_where_its_node_says_and_stands_where_its_node_stands() -> Result {
    let shown = shown(json!({ "nodes": [
        rows("a", json!({ "x": 300, "y": -40.5 })),
        limit("b", json!("a/frame"), json!({ "x": 0, "y": 0, "open": true })),
    ] }))?;
    let a = card(&shown, "a")?;
    assert_eq!(
        a.bounds,
        Rectangle::new(Point::new(300.0, -40.5), tile::SIZE)
    );
    assert_eq!(
        (a.block.as_str(), a.spot.at, &a.spot.list),
        ("table", 0, &List::File)
    );
    assert_eq!(
        card(&shown, "b")?
            .spot
            .at,
        1
    );
    Ok(())
}

#[test]
fn a_node_with_no_place_lies_a_column_right_of_what_it_reads_under_the_last_there() -> Result {
    let none = || json!({});
    let shown = shown(json!({ "nodes": [
        limit("last", json!("first/frame"), none()),
        limit("first", json!("a/frame"), none()),
        rows("a", none()),
        rows("b", json!({ "x": 7 })),
        limit("other", json!("a/frame"), json!(null)),
    ] }))?;
    let (step, below) = (
        tile::SIZE.width + tile::BESIDE,
        tile::SIZE.height + tile::BELOW,
    );
    let edge = tile::EDGE;
    // a source in the first column, under the source before it, whatever the order in the file
    assert_eq!(place(&shown, "a")?, (edge, edge));
    assert_eq!(place(&shown, "b")?, (edge, edge + below));
    assert_eq!(place(&shown, "first")?, (edge + step, edge));
    assert_eq!(place(&shown, "other")?, (edge + step, edge + below));
    assert_eq!(place(&shown, "last")?, (edge + 2.0 * step, edge));
    Ok(())
}

#[test]
fn beside_cards_that_have_a_place_it_lies_clear_of_them() -> Result {
    let lies = |nth: i64| json!({ "x": 300 + 220 * nth, "y": 100 });
    let shown = shown(json!({ "nodes": [
        rows("a", lies(0)),
        limit("b", json!("a/frame"), lies(1)),
        limit("added", json!("a/frame"), json!({})),
        limit("last", json!("b/frame"), json!({})),
        rows("source", json!({})),
        limit("open", json!("source/frame"), json!({ "x": 20, "y": 600, "open": true })),
        limit("under", json!("source/frame"), json!({})),
    ] }))?;
    let step = tile::SIZE.width + tile::BESIDE;
    // right of `a` lies `b`, so what reads `a` too lies under that
    let under = 100.0 + tile::SIZE.height + tile::BELOW;
    assert_eq!(place(&shown, "added")?, (300.0 + step, under));
    assert_eq!(place(&shown, "last")?, (520.0 + step, 100.0));
    // a source lies left of the card that reads it
    assert_eq!(place(&shown, "source")?, (20.0 - step, 100.0));
    // an open card is in the way as large as it is
    let under = 600.0 + OPEN.height + tile::BELOW;
    assert_eq!(place(&shown, "under")?, (20.0, under));
    Ok(())
}

#[test]
fn an_edit_moves_no_card_it_does_not_name() -> Result {
    let (mut editor, _) = opened(json!({ "nodes": [
        rows("a", json!({})),
        limit("b", json!("a/frame"), json!({})),
        limit("c", json!("b/frame"), json!({})),
    ] }))?;
    let places = |editor: &Editor| {
        editor
            .shown()
            .cards
            .values()
            .map(|card| {
                card.bounds
                    .position()
            })
            .collect::<Vec<_>>()
    };
    let lay = places(&editor);
    // a group of `b` alone, whose card stands where `b` stood
    let on = (60.0 + tile::SIZE.width + tile::BESIDE, 60.0 + BAR);
    after(&mut editor, |window| {
        window.simulate(shift());
        drag(window, on, &[], true);
        Ok(())
    })?;
    editor.update(Message::Command(Command::Group));
    assert_eq!(places(&editor), lay);
    // all in it is taken away, its ends too, so its card reads nothing and `c` reads nothing
    press(&mut editor, &[on, on]);
    editor.update(Message::Command(Command::SelectAll));
    editor.update(Message::Command(Command::Delete));
    editor.update(Message::Command(Command::Leave));
    assert_eq!(wires(editor.shown()), []);
    assert_eq!(places(&editor), lay);
    Ok(())
}

#[test]
fn nodes_that_read_each_other_in_a_ring_are_placed_all_the_same() -> Result {
    let shown = shown(json!({ "nodes": [
        limit("a", json!("b/frame"), json!({})),
        limit("b", json!("a/frame"), json!({})),
    ] }))?;
    assert_eq!(shown.cards.len(), 2);
    Ok(())
}

#[test]
fn a_card_has_the_ports_of_its_block_and_a_card_of_a_group_those_of_the_group() -> Result {
    let group = json!({ "nodes": [
        { "id": "left", "block": "input" },
        { "id": "right", "block": "input" },
        { "id": "both", "block": "concat", "inputs": ["left/frame", "right/frame"] },
        { "id": "all", "block": "output", "inputs": ["both/frame"] },
        { "id": "one", "block": "output", "inputs": ["left/frame"] },
    ] });
    let shown = shown(json!({
        "groups": { "pair": group },
        "nodes": [
            rows("a", json!({})),
            { "id": "joined", "block": "join", "inputs": ["a/frame"] },
            { "id": "card", "block": "pair" },
        ],
    }))?;
    let ports = |id| {
        let card = card(&shown, id)?;
        Ok::<_, Box<dyn std::error::Error>>((inputs(card), outputs(card)))
    };
    assert_eq!(ports("a")?, (vec![], vec!["frame"]));
    // a join has two inputs, though the file wires one
    assert_eq!(ports("joined")?, (vec!["left", "right"], vec!["frame"]));
    assert_eq!(ports("card")?, (vec!["left", "right"], vec!["all", "one"]));
    Ok(())
}

#[test]
fn a_card_of_what_is_not_known_has_the_inputs_wired_and_the_outputs_read_of_it() -> Result {
    let shown = shown(json!({ "nodes": [
        { "id": "odd", "block": "no_such_block", "inputs": [null, null, "odd/b"] },
        limit("x", json!("odd/b"), json!({})),
        limit("y", json!("odd/a"), json!({})),
        limit("z", json!("odd/b"), json!({})),
    ] }))?;
    let odd = card(&shown, "odd")?;
    // an input with no name is named by its number
    assert_eq!(
        (inputs(odd), outputs(odd)),
        (vec!["0", "1", "2"], vec!["b", "a"])
    );
    assert_eq!(odd.inputs[2].reads, Some(FrameId::new("odd".into(), "b")));
    Ok(())
}

#[test]
fn a_wire_runs_from_the_output_read_to_the_input_that_reads_it() -> Result {
    let shown = shown(json!({ "nodes": [
        rows("a", json!({})),
        { "id": "halves", "block": "split", "inputs": ["a/frame"] },
        { "id": "joined", "block": "join", "inputs": [null, "halves/rest"] },
        // neither a node that is not there nor an output its node has not gives a wire
        limit("lost", json!("gone/frame"), json!({})),
        limit("wrong", json!("a/other"), json!({})),
    ] }))?;
    let rest = outputs(card(&shown, "halves")?)
        .iter()
        .position(|output| *output == "rest")
        .ok_or("a split gives the rest")?;
    let wire =
        |from: &str, output, to: &str, input| (from.to_owned(), output, to.to_owned(), input);
    assert_eq!(
        wires(&shown),
        [
            wire("a", 0, "halves", 0),
            wire("halves", rest, "joined", 1)
        ]
    );
    Ok(())
}

#[test]
fn a_card_is_checked_or_faulty_as_its_node_was_found_and_one_that_waits_is_neither() -> Result {
    let shown = shown(json!({ "nodes": [
        rows("sound", json!({})),
        { "id": "bad", "block": "limit", "inputs": ["sound/frame"], "args": { "n": "many" } },
        limit("loose", json!(null), json!({})),
    ] }))?;
    let stands = |id| {
        let card = card(&shown, id)?;
        Ok::<_, Box<dyn std::error::Error>>((card.status, card.wrong.is_some()))
    };
    assert_eq!(stands("sound")?, (Status::Checked, false));
    assert_eq!(stands("bad")?, (Status::Faulty, true));
    // it says what it waits for, and that is no fault
    assert_eq!(stands("loose")?, (Status::Unknown, true));
    Ok(())
}

#[test]
fn a_node_whose_arg_has_no_value_yet_has_no_ring_and_says_which() -> Result {
    let reads = ["sound/frame"];
    let node = |id: &str, block: &str, args: Value| json!({ "id": id, "block": block, "inputs": reads, "args": args });
    let shown = shown(json!({ "nodes": [
        rows("sound", json!({})),
        node("new", "top_k", json!({})),
        node("null", "select", json!({ "exprs": [null] })),
        node("bad", "limit", json!({ "n": "many" })),
        node("one", "unpivot", json!({ "variable_name": "value" })),
    ] }))?;
    for (id, needs) in [
        ("new", "`k` needs a value"),
        ("null", "`exprs` needs a value"),
    ] {
        let card = card(&shown, id)?;
        assert_eq!(
            (
                card.status,
                card.wrong
                    .as_deref()
            ),
            (Status::Unknown, Some(needs))
        );
    }
    assert_eq!(card(&shown, "bad")?.status, Status::Faulty);
    // the arg that is left out may be, and the one that is given is wrong
    assert_eq!(card(&shown, "one")?.status, Status::Faulty);
    Ok(())
}

#[test]
fn an_empty_place_of_a_call_is_named_by_the_call_and_the_argument() -> Result {
    let clip = json!({ "Function": {
        "input": [{ "Column": "hz" }, null, { "Column": "turns" }],
        "function": { "Clip": { "has_min": true, "has_max": true } },
    } });
    let reads = ["sound/frame"];
    let node = |id: &str, expr: Value| json!({ "id": id, "block": "with_columns", "inputs": reads, "args": { "exprs": [expr] } });
    let shown = shown(json!({ "nodes": [
        rows("sound", json!({})),
        node("clip", clip),
        node("alias", json!({ "Alias": [null, "t"] })),
    ] }))?;
    for (id, needs) in [
        ("clip", "`clip` needs its `lower_bound`"),
        ("alias", "`alias` needs what it is called on"),
    ] {
        let card = card(&shown, id)?;
        assert_eq!(
            (
                card.status,
                card.wrong
                    .as_deref()
            ),
            (Status::Unknown, Some(needs))
        );
    }
    Ok(())
}

#[test]
fn a_file_refused_as_a_whole_still_shows_a_card_for_each_node_and_its_fault_at_the_foot() -> Result
{
    let twice: Value = json!({ "nodes": [rows("a", json!({})), rows("a", json!({ "x": 500 }))] });
    let shown = shown(twice)?;
    let statuses: Vec<_> = shown
        .cards
        .values()
        .map(|card| card.status)
        .collect();
    assert_eq!(
        statuses,
        [
            Status::Unknown,
            Status::Unknown
        ]
    );
    assert!(shown.foot.is_some());
    Ok(())
}

#[test]
fn before_a_worker_told_anything_the_cards_are_drawn_with_the_ports_the_file_wires() -> Result {
    let document = document(json!({ "nodes": [
        rows("a", json!({})),
        limit("b", json!("a/frame"), json!({})),
    ] }))?;
    let keys = Keys::new(&document);
    let shown = Shown::new(&document, &Chosen::default(), &keys, &Told::default(), 0);
    assert_eq!(wires(&shown), [("a".to_owned(), 0, "b".to_owned(), 0)]);
    assert_eq!(card(&shown, "b")?.status, Status::Unknown);
    assert_eq!(shown.foot, None);
    Ok(())
}

#[test]
fn what_is_shown_after_an_edit_or_an_answer_is_what_is_made_anew() -> Result {
    let file = |block: &str, args: Value| {
        document(json!({ "nodes": [
            { "id": "a", "block": block, "inputs": [], "args": args, "ui": { "open": true } },
        ] }))
    };
    let first = file("table", json!({ "rows": [{ "n": 1 }] }))?;
    let (known, check) = told(&first)?;
    let told = Told {
        known: Some(known),
        check: Some(check),
        ..Told::default()
    };
    let keys = Keys::new(&first);
    let new = |document| Shown::new(document, &Chosen::default(), &keys, &told, 0);
    let after = |shown: Shown, document| shown.after(document, &Chosen::default(), &keys, &told, 0);
    let shown = new(&first);
    assert_eq!(after(shown.clone(), &first), shown);
    // args that changed are read again, and so are the same args under another block
    let edited = file("table", json!({ "rows": [{ "n": 2 }] }))?;
    assert_eq!(after(shown, &edited), new(&edited));
    let (bare, other) = (file("table", json!({}))?, file("limit", json!({}))?);
    assert_eq!(after(new(&bare), &other), new(&other));
    Ok(())
}

#[test]
fn a_card_laid_open_is_as_large_as_its_node_says_and_no_smaller_than_the_least() -> Result {
    let shown = shown(json!({ "nodes": [
        rows("plain", json!({ "open": true })),
        rows("sized", json!({ "open": true, "w": 500, "h": 400 })),
        rows("small", json!({ "open": true, "w": 10, "h": 10 })),
        rows("closed", json!({ "w": 500, "h": 400 })),
    ] }))?;
    let size = |id| card(&shown, id).map(|card| (card.is_open, card.bounds.size()));
    assert_eq!(size("plain")?, (true, OPEN));
    assert_eq!(size("sized")?, (true, Size::new(500.0, 400.0)));
    assert_eq!(size("small")?, (true, LEAST));
    assert_eq!(size("closed")?, (false, tile::SIZE));
    Ok(())
}

#[test]
fn a_plot_laid_open_has_room_for_a_figure_that_reads() -> Result {
    let size = |ui: Value| -> Result<Size> {
        let shown = shown(json!({ "nodes": [{ "id": "plot", "block": "plot", "ui": ui }] }))?;
        Ok(card(&shown, "plot")?
            .bounds
            .size())
    };
    let open = size(json!({ "open": true }))?;
    assert_eq!((open.width, room(open).height), (OPEN.width, FIGURE.height));
    // and it is resized as any card is
    let small = size(json!({ "open": true, "h": 320 }))?;
    assert_eq!(small, Size::new(OPEN.width, 320.0));
    Ok(())
}

#[test]
fn a_card_shows_the_first_frame_its_node_gives_and_says_whether_it_is_kept_and_stopped() -> Result {
    let shown = shown(json!({
        "nodes": [
            rows("kept", json!({})),
            rows("stopped", json!({ "stopped": true })),
            { "id": "odd", "block": "no_such_block" },
        ],
        "keep": ["kept/frame"],
    }))?;
    let says = |id| {
        card(&shown, id).map(|card| {
            let shown = card.shown();
            let shows = shown.map(|output| {
                output
                    .frame
                    .to_string()
            });
            (
                shows,
                shown.is_some_and(|output| output.is_kept),
                card.is_stopped,
            )
        })
    };
    assert_eq!(says("kept")?, (Some("kept/frame".to_owned()), true, false));
    assert_eq!(
        says("stopped")?,
        (Some("stopped/frame".to_owned()), false, true)
    );
    assert_eq!(says("odd")?, (None, false, false));
    Ok(())
}

#[test]
fn a_card_shows_the_output_its_ui_names_and_says_its_blocks_help_and_whether_it_is_on() -> Result {
    let group = json!({ "nodes": [
        { "id": "in", "block": "input" },
        { "id": "all", "block": "output", "inputs": ["in/frame"] },
        { "id": "one", "block": "output", "inputs": ["in/frame"] },
    ] });
    let document = document(json!({
        "groups": { "pair": group },
        "nodes": [
            rows("a", json!({})),
            { "id": "named", "block": "pair", "inputs": ["a/frame"], "ui": { "frame": "one" } },
            { "id": "lost", "block": "pair", "inputs": ["a/frame"], "ui": { "frame": "none" } },
            { "id": "off", "block": "limit", "inputs": ["a/frame"], "enabled": false },
        ],
    }))?;
    let shown = shown(serde_json::to_value(&*document)?)?;
    let shows = |id| {
        let frame = card(&shown, id)?
            .shown()
            .map(|output| {
                output
                    .frame
                    .to_string()
            });
        Ok::<_, Box<dyn std::error::Error>>(frame)
    };
    assert_eq!(shows("named")?, Some("named/one".to_owned()));
    // an output that its node has not is not shown: the first is
    assert_eq!(shows("lost")?, Some("lost/all".to_owned()));

    let off = card(&shown, "off")?;
    assert!(card(&shown, "a")?.is_enabled && !off.is_enabled);
    // what the doc comment of the block says
    assert_eq!(off.help.as_deref(), Some("Keeps the first `n` rows."));
    Ok(())
}
