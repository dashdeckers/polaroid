//! The chain of an expression: its lines, a call put on, replaced and taken out, its arguments.

use iced::keyboard::key::Named;
use iced::{Point, Rectangle};
use iced_test::selector::Candidate;
use polaroid_builtins::Methods;
use polaroid_edit::{Edit, List, Onto};
use polaroid_gui::card::Message as OnCard;
use polaroid_gui::carry::Message::Over;
use polaroid_gui::sidebar::Message::Toggle;
use polaroid_gui::{Chain, Editor, Form, Message};
use polaroid_iced::theme::{control, light, spacing};
use polars::prelude::{
    DataType,
    DataTypeExpr,
    EWMOptions,
    Expr,
    Field,
    NULL,
    RankOptions,
    RoundMode,
    TimeUnit,
    coalesce,
    col,
    lit,
};
use serde_json::{Value, json};

use crate::carry::{carried, file, lifted};
use crate::chip::middle;
use crate::entry::tell;
use crate::form::{CROSS, args};
use crate::iced_tests::kit::{moved, shot, simulator};
use crate::sidebar::named;
use crate::{Result, after, document, drag, laid, opened, press, rows};

/// Returns `expr` as a file writes it.
fn written(expr: Expr) -> Result<Value> {
    Ok(serde_json::to_value(expr)?)
}

/// Returns an editor on a file that names `expr` as `big`, its entry of the sidebar laid open.
fn chained(expr: Expr) -> Result<Editor> {
    let mut named = named();
    named["expressions"] = json!({ "big": written(expr)? });
    let (mut editor, _) = Editor::open(document(named)?, None, Vec::new());
    tell(&mut editor, Toggle("big".into()));
    Ok(editor)
}

/// Returns an editor on the expression of most tests: the column `n` where it is over three.
pub(crate) fn over() -> Result<Editor> {
    chained(col("n").gt(lit(3)))
}

/// Returns what each line of the chain of `form` at `at` is, as Python writes it.
fn lines(
    form: &Form,
    at: &str,
) -> Vec<String> {
    form.chains[&at.into()]
        .lines
        .iter()
        .map(|line| line.text.clone())
        .collect()
}

/// Returns the last line of the expression `big` of `editor`: the whole of it, as Python writes it.
fn big(editor: &Editor) -> Result<String> {
    let lines = lines(
        &editor
            .shown()
            .expressions["big"],
        "",
    );
    Ok(lines
        .last()
        .ok_or("the chain has a line")?
        .clone())
}

/// Returns the middle of what `editor` shows as `text`.
pub(crate) fn seen(
    editor: &Editor,
    text: &str,
) -> Result<(f32, f32)> {
    let seen = simulator(editor.view())
        .find(text)?
        .bounds()
        .center();
    Ok((seen.x, seen.y))
}

/// Returns where what `editor` shows as `text` lies.
fn found(
    editor: &Editor,
    text: &str,
) -> Result<Rectangle> {
    let found = simulator(editor.view())
        .find(text)?
        .bounds();
    Ok(found)
}

/// Presses the sign of the call whose line `editor` shows to end in a bracket after `last`.
pub(crate) fn turned(
    editor: &mut Editor,
    last: &str,
) -> Result {
    let last = found(editor, last)?;
    press(editor, &[(last.x + last.width + 27.0, last.center_y())]);
    Ok(())
}

/// Presses the cross after the pill that `editor` shows as `name`.
pub(crate) fn cleared(
    editor: &mut Editor,
    name: &str,
) -> Result {
    let name = found(editor, name)?;
    let sign = name.x + name.width + spacing::S + spacing::XS + control::S;
    let cross = sign + spacing::XXS + control::S / 2.0;
    press(editor, &[(cross, name.center_y())]);
    Ok(())
}

/// Types 256 in the pick that `editor` shows where an expression is taken, and takes it.
pub(crate) fn numbered(editor: &mut Editor) -> Result {
    after(editor, |simulator| {
        simulator.click("pl.…")?;
        simulator.typewrite("256");
        simulator.tap_key(Named::Enter);
        Ok(())
    })?;
    Ok(())
}

/// Returns the expression `big` of `editor`, as its file has it.
fn held(editor: &Editor) -> &Value {
    &editor
        .shown()
        .expressions["big"]
        .args
}

#[test]
fn an_expression_is_a_line_for_each_call_from_what_it_starts_from_to_its_last() -> Result {
    let editor = chained(
        col("n")
            .gt(lit(3))
            .alias("big"),
    )?;
    let big = &editor
        .shown()
        .expressions["big"];
    let read = [
        r#"pl.col("n")"#,
        r#"pl.col("n").gt(3)"#,
        r#"pl.col("n").gt(3).alias("big")"#,
    ];
    assert_eq!(lines(big, ""), read);
    shot(&mut simulator(editor.view()), &light(), "gui-chain")?;
    Ok(())
}

#[test]
fn the_calls_of_a_chain_stand_in_the_column_of_what_it_starts_from() -> Result {
    let mut editor = chained(
        col("n")
            .abs()
            .gt(lit(3)),
    )?;
    turned(&mut editor, "3")?;
    let start = found(&editor, "pl.col")?.x;
    let (abs, gt) = (found(&editor, "abs")?.x, found(&editor, "gt")?.x);
    assert_eq!(abs, gt);
    // the dot before a method is all that parts it from the start
    assert!(abs - start < spacing::M);
    assert!(found(&editor, "other=")?.x >= start + spacing::M);
    Ok(())
}

#[test]
fn every_line_of_a_chain_is_as_tall_as_the_next() -> Result {
    let mut editor = chained(
        col("n")
            .abs()
            .gt(lit(3))
            .alias("big"),
    )?;
    turned(&mut editor, "3")?;
    let mut lines = Vec::new();
    for shown in [
        "pl.col", "abs", "gt", "other=", "alias",
    ] {
        lines.push(seen(&editor, shown)?.1);
    }
    // the bracket that closes `gt` is a line of its own, between `other=` and `alias`
    let apart: Vec<_> = lines
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).round())
        .collect();
    let line = control::S;
    assert_eq!(apart, [line, line, line, 2.0 * line]);
    Ok(())
}

/// Returns an editor on a filter laid open, which keeps the rows where `predicate` holds.
fn filtered(predicate: Expr) -> Result<Editor> {
    let (open, beside) = laid();
    let over = json!({ "id": "over", "block": "filter", "inputs": ["sound/frame"], "ui": open });
    let mut fields = json!({ "nodes": [rows("sound", beside), over] });
    fields["nodes"][1]["args"] = json!({ "predicates": [written(predicate)?] });
    Ok(opened(fields)?.0)
}

#[test]
fn a_field_of_a_card_that_takes_an_expression_shows_its_chain() -> Result {
    let editor = filtered(col("n").gt(lit(1)))?;
    let over = &editor.shown().cards[1].form;
    assert_eq!(
        lines(over, "/predicates/0"),
        [
            r#"pl.col("n")"#,
            r#"pl.col("n").gt(1)"#
        ]
    );
    shot(&mut simulator(editor.view()), &light(), "gui-chain-card")?;
    Ok(())
}

#[test]
fn an_item_of_a_list_has_no_number_and_is_lifted_by_the_grip_before_it() -> Result {
    let mut editor = filtered(col("n").gt(lit(1)))?;
    assert!(seen(&editor, "0").is_err());
    let (first, line) = seen(&editor, "pl.col")?;
    // let go on the canvas, it lies there as a chip, which the list names from then on
    carried(&mut editor, (first - 40.0, line), (600.0, 500.0))?;
    let predicates = &editor
        .document()
        .nodes[1]
        .args["predicates"];
    assert_eq!(predicates, &json!([{ "$expr": "expression" }]));
    Ok(())
}

#[test]
fn where_nothing_stands_a_chain_is_one_line_that_is_no_call() -> Result {
    let empty = document(json!({ "nodes": [] }))?;
    let [line] = &Chain::new(&empty, &Methods::default(), &Value::Null, true).lines[..] else {
        panic!("nothing is one line");
    };
    assert_eq!((line.text.as_str(), &line.call), ("_", &None));
    Ok(())
}

#[test]
fn a_literal_typed_where_a_chain_starts_is_put_as_python_writes_it() -> Result {
    let starts = [
        (
            "1.5",
            "pl.lit(1.5)",
            json!({ "Literal": { "Dyn": { "Float": 1.5 } } }),
        ),
        (
            r#""fan""#,
            r#"pl.lit("fan")"#,
            json!({ "Literal": { "Scalar": { "String": "fan" } } }),
        ),
        // and a call typed whole
        (r#"pl.col("a")"#, r#"pl.col("a")"#, json!({ "Column": "a" })),
    ];
    for (typed, offered, start) in starts {
        let mut named = named();
        named["expressions"] = json!({ "big": null });
        let (mut editor, _) = Editor::open(document(named)?, None, Vec::new());
        tell(&mut editor, Toggle("big".into()));
        after(&mut editor, |simulator| {
            simulator.click("pl.…")?;
            simulator.typewrite(typed);
            simulator.find(offered)?;
            simulator.tap_key(Named::Enter);
            Ok(())
        })?;
        assert_eq!(
            editor
                .document()
                .expressions["big"],
            start
        );
    }
    Ok(())
}

#[test]
fn a_call_is_on_one_line_while_each_argument_it_shows_is_drawn_there() -> Result {
    let (empty, methods) = (document(json!({ "nodes": [] }))?, Methods::default());
    let plain = Chain::new(&empty, &methods, &written(col("n").gt(lit(3)))?, true);
    let nested = Chain::new(
        &empty,
        &methods,
        &written(col("n").gt(col("m").sum()))?,
        true,
    );
    let is_plain = |chain: &Chain| {
        chain
            .lines
            .iter()
            .filter_map(|line| line.call.as_ref())
            .map(|call| call.is_plain())
            .collect::<Vec<_>>()
    };
    assert_eq!(is_plain(&plain), [true, true]);
    assert_eq!(is_plain(&nested), [true, false]);
    Ok(())
}

/// Says whether a quote stands right before the field of `editor` that holds `typed`.
fn quoted(
    editor: &Editor,
    typed: &str,
) -> Result<bool> {
    let field = found(editor, typed)?;
    let before = |candidate: Candidate<'_>| match candidate {
        Candidate::Text {
            content: "\"",
            bounds,
            ..
        } => {
            let ends = Point::new(bounds.x + bounds.width + 1.0, bounds.center_y());
            ((ends.x - field.x).abs() <= 2.0 && field.contains(ends)).then_some(bounds)
        }
        _ => None,
    };
    Ok(simulator(editor.view())
        .find(before)
        .is_ok())
}

#[test]
fn a_literal_that_is_a_text_stands_in_quotes_which_are_no_part_of_its_field() -> Result {
    let mut editor = chained(col("n").eq(lit("ab")))?;
    assert!(quoted(&editor, "ab")?);
    // what is typed stands in them while it reads as a text, and a number has none
    after(&mut editor, |simulator| {
        simulator.click("ab")?;
        simulator.typewrite("c");
        Ok(())
    })?;
    let line = big(&editor)?;
    let typed = line
        .strip_prefix(r#"pl.col("n").eq(""#)
        .and_then(|rest| rest.strip_suffix(r#"")"#))
        .ok_or("the literal is a text")?;
    assert_eq!(typed.len(), 3);
    assert!(quoted(&editor, typed)?);
    assert!(!quoted(&over()?, "3")?);
    // a text that would read as a number is typed in quotes of its own
    let editor = chained(col("n").eq(lit("3")))?;
    assert!(!quoted(&editor, r#""3""#)?);
    Ok(())
}

#[test]
fn a_value_under_a_literal_is_the_pill_of_its_name() -> Result {
    let mut named = named();
    named["expressions"]["big"] = written(col("n").gt(lit(3)))?;
    named["expressions"]["big"]["BinaryExpr"]["right"] = json!({ "Literal": { "$value": "most" } });
    let (mut editor, _) = Editor::open(document(named)?, None, Vec::new());
    tell(&mut editor, Toggle("big".into()));
    assert_eq!(big(&editor)?, r#"pl.col("n").gt(@most)"#);
    assert!(!quoted(&editor, "@most")?);
    // it lifts the name: let go on the canvas it is the chip of the value, and no entry is made
    let pill = seen(&editor, "@most")?;
    carried(&mut editor, pill, (700.0, 400.0))?;
    let document = editor.document();
    assert!(document.ui["chips"]["most"].is_object());
    assert_eq!(
        document
            .values
            .len(),
        2
    );
    assert_eq!(
        document
            .expressions
            .len(),
        4
    );
    Ok(())
}

#[test]
fn what_is_typed_into_a_literal_is_put_as_the_literal_it_reads_as() -> Result {
    let mut editor = over()?;
    after(&mut editor, |simulator| {
        simulator.click("3")?;
        simulator.typewrite("1");
        Ok(())
    })?;
    let typed = big(&editor)?;
    assert!(
        [
            r#"pl.col("n").gt(13)"#,
            r#"pl.col("n").gt(31)"#
        ]
        .contains(&typed.as_str())
    );
    Ok(())
}

#[test]
fn a_literal_of_nothing_reads_none_until_it_is_typed() -> Result {
    let mut editor = chained(col("n").eq(lit(NULL)))?;
    after(&mut editor, |simulator| {
        simulator.click("None")?;
        simulator.typewrite("5");
        Ok(())
    })?;
    assert_eq!(big(&editor)?, r#"pl.col("n").eq(5)"#);
    Ok(())
}

#[test]
fn the_pick_of_a_call_puts_another_method_in_its_place_on_what_it_was_called_on() -> Result {
    let mut editor = over()?;
    after(&mut editor, |simulator| {
        simulator.click("gt")?;
        simulator.typewrite("add");
        simulator.tap_key(Named::Enter);
        Ok(())
    })?;
    // the new call keeps the argument that both take
    assert_eq!(big(&editor)?, r#"pl.col("n").add(3)"#);
    Ok(())
}

#[test]
fn a_flag_of_a_call_is_the_word_true_or_false_and_a_press_turns_it() -> Result {
    let mut editor = chained(col("n").arg_sort(false, false))?;
    after(&mut editor, |simulator| {
        simulator.click("False")?;
        Ok(())
    })?;
    assert_eq!(big(&editor)?, r#"pl.col("n").arg_sort(True, …)"#);
    seen(&editor, "True")?;
    Ok(())
}

#[test]
fn a_number_of_a_call_is_typed_in_a_field_as_wide_as_what_it_holds() -> Result {
    let mut editor = chained(col("n").round(2, RoundMode::HalfToEven))?;
    // the name of the column is one letter in a field of code too
    assert_eq!(found(&editor, "2")?.width, found(&editor, "n")?.width);
    after(&mut editor, |simulator| {
        simulator.click("2")?;
        simulator.typewrite("1");
        Ok(())
    })?;
    let typed = big(&editor)?;
    assert!(
        [
            r#"pl.col("n").round(12, …)"#,
            r#"pl.col("n").round(21, …)"#
        ]
        .contains(&typed.as_str())
    );
    Ok(())
}

#[test]
fn a_choice_of_a_call_is_a_pick_as_wide_as_what_it_holds_and_puts_what_is_picked() -> Result {
    let mut editor = chained(col("n").round(2, RoundMode::HalfToEven))?;
    turned(&mut editor, "…")?;
    // what is held has twice the letters of the name before it, in the same font
    assert!(found(&editor, "HalfToEven")?.width < 3.0 * found(&editor, "mode=")?.width);
    after(&mut editor, |simulator| {
        simulator.click("HalfToEven")?;
        simulator.click("HalfAwayFromZero")?;
        Ok(())
    })?;
    assert_eq!(
        held(&editor)["Function"]["function"]["Round"],
        json!({ "decimals": 2, "mode": "HalfAwayFromZero" })
    );
    Ok(())
}

#[test]
fn on_its_line_a_call_names_each_option_that_is_not_at_its_default() -> Result {
    let mut editor = chained(col("n").round(2, RoundMode::HalfAwayFromZero))?;
    // the sidebar has no room for the line, and the sign folds the call onto it all the same
    turned(&mut editor, "round")?;
    let (call, name) = (found(&editor, "round")?, found(&editor, "mode=")?);
    assert!(call.center_y() == name.center_y() && seen(&editor, "…").is_err());
    after(&mut editor, |simulator| {
        simulator.click("HalfAwayFromZero")?;
        simulator.click("HalfToEven")?;
        Ok(())
    })?;
    // at its default it is one of those the three dots leave out
    assert!(seen(&editor, "mode=").is_err());
    seen(&editor, "…")?;
    Ok(())
}

#[test]
fn a_call_of_no_inputs_shows_its_first_option_without_a_name_wherever_its_line_draws_it() -> Result
{
    // whether the line shows the option, and then whether under its name
    let first = |expr| -> Result<Option<bool>> {
        let editor = chained(expr)?;
        let big = &editor
            .shown()
            .expressions["big"];
        let last = big.chains[&"".into()]
            .lines
            .last()
            .and_then(|line| line.call.as_ref())
            .ok_or("the last line is a call")?;
        Ok(last.args[0].on_line)
    };
    let cast = |dtype: DataType| first(col("n").cast(dtype));
    let list = DataType::List(Box::new(DataType::Int64));
    assert_eq!(cast(DataType::Int64)?, Some(false));
    assert_eq!(cast(list)?, Some(false));
    let fields = vec![Field::new(
        "a".into(),
        DataType::Int64,
    )];
    assert_eq!(cast(DataType::Struct(fields))?, Some(true));
    // a list without its name is its bare items, which Python refuses here
    let renamed = col("n")
        .struct_()
        .rename_fields(["a"]);
    assert_eq!(first(renamed)?, Some(true));
    Ok(())
}

#[test]
fn what_may_be_left_out_reads_none_until_it_is_typed_and_its_cross_puts_nothing_back() -> Result {
    let mut editor = chained(col("n").rank(RankOptions::default(), Some(7)))?;
    // the sidebar has no room for the line, so the call starts laid out
    let seed = |editor: &Editor| held(editor)["Function"]["function"]["Rank"]["seed"].clone();
    assert!(seen(&editor, "None").is_err());
    // the cross stands after the field
    let held = simulator(editor.view())
        .find("7")?
        .bounds();
    press(
        &mut editor,
        &[(held.x + held.width + 10.0, held.center_y())],
    );
    assert_eq!(seed(&editor), Value::Null);
    after(&mut editor, |simulator| {
        simulator.click("None")?;
        simulator.typewrite("4");
        Ok(())
    })?;
    assert_eq!(seed(&editor), json!(4));
    Ok(())
}

#[test]
fn what_is_typed_where_nothing_stood_keeps_the_focus_when_its_grip_comes() -> Result {
    let emptied = || -> Result<Editor> {
        let mut editor = chained(col("n").rank(RankOptions::default(), Some(7)))?;
        // the cross stands after the field
        let held = found(&editor, "7")?;
        press(
            &mut editor,
            &[(held.x + held.width + 10.0, held.center_y())],
        );
        Ok(editor)
    };
    let (before, mut editor) = (emptied()?, emptied()?);
    let mut window = simulator(before.view());
    window.click("None")?;
    window.typewrite("4");
    for message in window.drain() {
        editor.update(message);
    }
    let mut window = window.rebuild(editor.view());
    window.typewrite("5");
    let told: Vec<Message> = window
        .into_messages()
        .collect();
    for message in told {
        editor.update(message);
    }
    assert_eq!(
        held(&editor)["Function"]["function"]["Rank"]["seed"],
        json!(45)
    );
    Ok(())
}

#[test]
fn a_pill_where_an_expression_is_taken_has_a_cross_after_it_and_something_else_is_typed_in_its_place()
-> Result {
    let mut over = written(col("n").gt(lit(3)))?;
    over["BinaryExpr"]["right"] = json!({ "Literal": { "$value": "most" } });
    let mut named = named();
    named["expressions"] = json!({ "big": over });
    let (mut editor, _) = Editor::open(document(named)?, None, Vec::new());
    tell(&mut editor, Toggle("big".into()));
    turned(&mut editor, "@most")?;
    cleared(&mut editor, "@most")?;
    assert_eq!(held(&editor)["BinaryExpr"]["right"], Value::Null);
    numbered(&mut editor)?;
    assert_eq!(
        held(&editor)["BinaryExpr"]["right"],
        json!({ "Literal": { "Dyn": { "Int": 256 } } })
    );
    Ok(())
}

#[test]
fn on_the_line_of_its_call_a_list_is_its_items_with_a_comma_between_them() -> Result {
    let mut editor = chained(col("n").sort_by([col("a"), col("b")], Default::default()))?;
    // the sidebar has no room for the line, and the sign folds the call onto it all the same
    turned(&mut editor, "sort_by")?;
    assert!(seen(&editor, "by=").is_err());
    let (call, first, comma) = (
        found(&editor, "sort_by")?,
        found(&editor, "a")?,
        found(&editor, ",")?,
    );
    assert!(call.center_y() == first.center_y() && first.x < comma.x);
    after(&mut editor, |simulator| {
        simulator.click("a")?;
        simulator.typewrite("c");
        Ok(())
    })?;
    let typed = &held(&editor)["SortBy"]["by"][0]["Column"];
    assert!(typed == "ac" || typed == "ca");
    Ok(())
}

#[test]
fn an_item_of_a_list_is_let_go_on_the_grip_of_another_as_on_the_item() -> Result {
    let mut editor = chained(col("n").cut(vec![1.0, 2.5], None::<Vec<&str>>, false, false))?;
    // the sidebar has no room for the line, so the call starts laid out
    let grip = |text: &str| {
        let item = found(&editor, text)?;
        Ok::<_, Box<dyn std::error::Error>>((item.x - 6.0, item.center_y()))
    };
    let (first, last) = (grip("1.0")?, grip("2.5")?);
    carried(&mut editor, last, first)?;
    assert_eq!(
        held(&editor)["Function"]["function"]["Cut"]["breaks"],
        json!([2.5, 1.0])
    );

    // so it is in a list of a card
    let (one, other) = (written(col("one"))?, written(col("other"))?);
    let mut editor = filtered(col("one"))?;
    let both = editor.shown().cards[1].put("/args/predicates", Some(json!([one, other])));
    editor.update(Message::Edit(both));
    let grip = seen(&editor, "pl.col")?.0 - 40.0;
    let (first, last) = (seen(&editor, "one")?.1, seen(&editor, "other")?.1);
    carried(&mut editor, (grip, last), (grip, first))?;
    let predicates = &editor
        .document()
        .nodes[1]
        .args["predicates"];
    assert_eq!(predicates, &json!([other, one]));
    Ok(())
}

#[test]
fn a_place_is_one_slot_whether_what_it_holds_is_alone_or_laid_out() -> Result {
    let on_kept = |held: Value| {
        let mut fields = file();
        fields["nodes"][2]["args"]["predicates"] = json!([held]);
        fields["ui"]["chips"] = json!({ "wide": { "x": 240, "y": 380 } });
        Ok::<_, Box<dyn std::error::Error>>(opened(fields)?.0)
    };
    // nothing stands there yet, and one move over the picks is heard by one slot
    let mut editor = on_kept(Value::Null)?;
    let (chip, picks) = (middle(&editor, "wide"), seen(&editor, "pl.…")?);
    lifted(&mut editor, chip, picks)?;
    let mut simulator = simulator(editor.view());
    moved(&mut simulator, picks);
    let over: Vec<_> = simulator
        .into_messages()
        .filter_map(|message| match message {
            Message::Card(_, OnCard::Carry(Over(Onto::Slot(slot)))) => Some(slot.place.at),
            _ => None,
        })
        .collect();
    assert_eq!(over, ["/args/predicates/0".into()]);

    // on the second line of an argument laid out, a name takes the place of that argument
    let held = written(col("n").gt(col("m").abs()))?;
    let mut editor = on_kept(held.clone())?;
    let (chip, abs) = (middle(&editor, "wide"), seen(&editor, "abs")?);
    carried(&mut editor, chip, abs)?;
    let mut call = held.clone();
    call["BinaryExpr"]["right"] = json!({ "$expr": "wide" });
    assert_eq!(
        editor
            .document()
            .nodes[2]
            .args["predicates"],
        json!([call])
    );
    // what was typed there is a chip of its own beside the card
    let typed = &editor
        .document()
        .expressions["expression"];
    assert_eq!(typed, &held["BinaryExpr"]["right"]);
    Ok(())
}

#[test]
fn a_list_laid_out_is_an_item_to_a_line_between_its_grip_and_its_cross_over_a_plus_that_adds_one()
-> Result {
    let mut editor = chained(col("n").cut(vec![1.0, 2.5], None::<Vec<&str>>, false, false))?;
    // the sidebar has no room for the line, so the call starts laid out
    let breaks = |editor: &Editor| held(editor)["Function"]["function"]["Cut"]["breaks"].clone();
    let (first, last) = (found(&editor, "1.0")?, found(&editor, "2.5")?);
    assert!(first.x == last.x && first.y < last.y);
    // the plus stands a line under the last item, where the grips are
    let line = last.y - first.y;
    press(&mut editor, &[(first.x - 6.0, last.center_y() + line)]);
    assert_eq!(breaks(&editor), json!([1.0, 2.5, 0.0]));
    // the cross of an item stands after it
    for _ in 0..3 {
        press(
            &mut editor,
            &[(first.x + first.width + 14.0, first.center_y())],
        );
    }
    assert_eq!(breaks(&editor), json!([]));
    // an empty list is its brackets about its plus, on the line of its name
    let (name, open, close) = (
        found(&editor, "breaks=")?,
        found(&editor, "[")?,
        found(&editor, "]")?,
    );
    assert!(name.center_y() == open.center_y() && open.center_y() == close.center_y());
    press(
        &mut editor,
        &[((open.x + close.x + close.width) / 2.0, open.center_y())],
    );
    assert_eq!(breaks(&editor), json!([0.0]));
    Ok(())
}

#[test]
fn what_a_call_laid_out_holds_is_lifted_by_its_grip_which_stands_close_before_it_and_not_by_its_name()
-> Result {
    let mut editor = over()?;
    turned(&mut editor, "3")?;
    let (name, value) = (found(&editor, "other=")?, found(&editor, "3")?);
    // a space after the name stands the grip, and half a space after that what it lifts
    let between = spacing::XS + control::GRIP.width + spacing::XXS;
    assert_eq!((value.x - name.x - name.width).round(), between);
    let before = held(&editor).clone();
    let (at, band) = (name.center(), (name.x - 40.0, name.center_y()));
    carried(&mut editor, (at.x, at.y), band)?;
    assert_eq!(held(&editor), &before);
    // what holds nothing is not lifted, and stands a space after its name
    let editor = chained(col("n").cut(vec![1.0, 2.5], None::<Vec<&str>>, false, false))?;
    // the sidebar has no room for the line, so the call starts laid out
    let (name, value) = (found(&editor, "labels=")?, found(&editor, "None")?);
    assert_eq!((value.x - name.x - name.width).round(), spacing::XS);
    Ok(())
}

#[test]
fn a_pill_has_no_grip_and_a_chain_that_is_laid_out_has_its_grip_before_its_first_line() -> Result {
    let mut named = named();
    named["expressions"]["big"] = written(col("n").gt(lit(3)))?;
    named["expressions"]["big"]["BinaryExpr"]["right"] = json!({ "$expr": "wide" });
    let (mut editor, _) = Editor::open(document(named)?, None, Vec::new());
    tell(&mut editor, Toggle("big".into()));
    turned(&mut editor, "@wide")?;
    let (name, pill) = (found(&editor, "other=")?, found(&editor, "@wide")?);
    // the pill stands nearer to the name than a grip between them would leave it
    assert!(pill.x - name.x - name.width < spacing::XS + control::GRIP.width + spacing::XXS);
    // a chain of two lines is laid out under its name, and is lifted from before its first
    let mut editor = chained(col("n").gt(col("m").abs()))?;
    let (name, first) = (found(&editor, "other=")?, found(&editor, "m")?);
    assert!(name.y < first.y);
    let before = held(&editor).clone();
    let (grip, band) = (first.x - 73.5, (name.x - 40.0, name.center_y()));
    carried(&mut editor, (grip, first.center_y()), band)?;
    assert_ne!(held(&editor), &before);
    Ok(())
}

#[test]
fn a_part_of_an_expression_let_go_on_itself_goes_back() -> Result {
    let mut editor = over()?;
    turned(&mut editor, "3")?;
    let before = held(&editor).clone();
    // from its grip onto what the grip lifts, which the band lies around
    let (three, line) = seen(&editor, "3")?;
    carried(&mut editor, (three - 16.0, line), (three, line))?;
    assert_eq!(held(&editor), &before);
    // a chain that is laid out goes back from any of its lines
    let mut editor = chained(col("n").gt(col("m").abs()))?;
    let before = held(&editor).clone();
    let (first, abs) = (found(&editor, "m")?, seen(&editor, "abs")?);
    carried(&mut editor, (first.x - 73.5, first.center_y()), abs)?;
    assert_eq!(held(&editor), &before);
    Ok(())
}

#[test]
fn an_item_that_is_no_single_value_has_no_grip_and_stands_in_its_brackets() -> Result {
    let fields = vec![Field::new(
        "a".into(),
        DataType::Int64,
    )];
    let editor = chained(col("n").cast(DataType::Struct(fields)))?;
    // the sidebar has no room for the line, so the call starts laid out
    let (list, name) = (found(&editor, "[")?, found(&editor, "name=")?);
    // the bracket of the item has a line of its own, between that of its list and its fields
    let own = |candidate: Candidate<'_>| match candidate {
        Candidate::Text {
            content: "(",
            bounds,
            ..
        } => (list.y < bounds.y && bounds.y < name.y && bounds.x < name.x).then_some(bounds),
        _ => None,
    };
    simulator(editor.view()).find(own)?;
    Ok(())
}

#[test]
fn an_object_is_its_fields_after_their_names_one_step_in_under_its_own() -> Result {
    let mut editor = chained(col("n").ewm_mean(EWMOptions::default()))?;
    // the sidebar has no room for the line, so the call starts laid out
    let (name, field) = (found(&editor, "options=")?, found(&editor, "alpha=")?);
    assert!(name.x < field.x && name.y < field.y);
    after(&mut editor, |simulator| {
        simulator.click("1")?;
        simulator.typewrite("2");
        Ok(())
    })?;
    let typed = &held(&editor)["Function"]["function"]["EwmMean"]["options"]["min_periods"];
    assert!(typed == 12 || typed == 21);
    Ok(())
}

#[test]
fn what_holds_nothing_and_is_no_single_value_reads_none_before_a_plus_that_starts_it() -> Result {
    let methods = Methods::default();
    let over = methods
        .find("", "over", true)
        .ok_or("Polars has the method")?;
    let called = polaroid_chain::called(&written(col("n"))?, &"".into(), over);
    let mut editor = chained(serde_json::from_value(called)?)?;
    turned(&mut editor, "…")?;
    let (name, none) = (found(&editor, "order_by=")?, found(&editor, "None")?);
    assert_eq!(name.center_y(), none.center_y());
    press(
        &mut editor,
        &[(none.x + none.width + 14.0, none.center_y())],
    );
    let started = &held(&editor)["Over"]["order_by"];
    assert!(started[0].is_null() && started[1]["descending"] == false);
    // what is started has its parts one step in under its name
    let part = found(&editor, "descending=")?;
    assert!(name.x < part.x && name.y < part.y);
    Ok(())
}

#[test]
fn a_variant_is_the_pick_of_its_tag_before_what_it_holds_in_brackets() -> Result {
    let methods = Methods::default();
    let rolling = methods
        .find("", "rolling_quantile", true)
        .ok_or("Polars has the method")?;
    let called = polaroid_chain::called(&written(col("n"))?, &"".into(), rolling);
    let mut editor = chained(serde_json::from_value(called)?)?;
    let (name, tag, field) = (
        found(&editor, "fn_params=")?,
        found(&editor, "Quantile")?,
        found(&editor, "prob=")?,
    );
    assert!(name.center_y() == tag.center_y() && name.x < field.x && name.y < field.y);
    after(&mut editor, |simulator| {
        simulator.click("Quantile")?;
        simulator.click("Skew")?;
        Ok(())
    })?;
    let params = &held(&editor)["Function"]["function"]["RollingExpr"]["options"]["fn_params"];
    assert_eq!(params, &json!({ "Skew": { "bias": false } }));
    seen(&editor, "bias=")?;
    Ok(())
}

#[test]
fn a_data_type_that_is_named_outright_reads_pl_and_its_name() -> Result {
    let mut editor = chained(col("n").cast(DataType::Int64))?;
    let dtype = |editor: &Editor| held(editor)["Cast"]["dtype"].clone();
    turned(&mut editor, "cast")?;
    let (call, pl, name) = (
        found(&editor, "cast")?,
        found(&editor, "pl")?,
        found(&editor, "Int64")?,
    );
    assert!(call.center_y() == name.center_y() && pl.x < name.x);
    after(&mut editor, |simulator| {
        simulator.click("Int64")?;
        simulator.typewrite("float64");
        simulator.click("Float64")?;
        Ok(())
    })?;
    assert_eq!(dtype(&editor), json!({ "Literal": "Float64" }));
    // the pick that reads `pl` offers the other ways to give a data type
    after(&mut editor, |simulator| {
        simulator.click("pl")?;
        simulator.click("OfExpr")?;
        Ok(())
    })?;
    assert_eq!(dtype(&editor), json!({ "OfExpr": null }));
    Ok(())
}

#[test]
fn what_a_variant_holds_opens_on_the_line_of_its_tag_and_closes_under_its_parts() -> Result {
    let fields = vec![Field::new(
        "a".into(),
        DataType::Int64,
    )];
    let editor = chained(col("n").cast(DataType::Struct(fields)))?;
    // the sidebar has no room for the line, so the call starts laid out
    let (tag, open, name, close) = (
        found(&editor, "Struct")?,
        found(&editor, "[")?,
        found(&editor, "name=")?,
        found(&editor, "])")?,
    );
    assert_eq!(tag.center_y(), open.center_y());
    assert!(open.y < name.y && name.y < close.y);
    Ok(())
}

#[test]
fn an_object_of_the_one_field_inner_reads_as_what_that_field_holds() -> Result {
    let naive = DataType::Datetime(TimeUnit::Milliseconds, None);
    let mut editor = chained(col("n").cast(naive))?;
    let zone = |editor: &Editor| held(editor)["Cast"]["dtype"]["Literal"]["Datetime"][1].clone();
    // a time zone that holds nothing is started by its plus, as what Polars wraps one in
    let none = found(&editor, "None")?;
    press(
        &mut editor,
        &[(none.x + none.width + 10.0, none.center_y())],
    );
    assert_eq!(zone(&editor), json!({ "inner": "" }));
    // it reads as a text in quotes on a line of its own, with no name before it
    assert!(found(&editor, "inner=").is_err());
    let unit = found(&editor, "Milliseconds")?;
    let opens = |candidate: Candidate<'_>| match candidate {
        Candidate::Text {
            content: "\"",
            bounds,
            ..
        } => (bounds.y > unit.y).then_some(bounds),
        _ => None,
    };
    let quote = simulator(editor.view()).find(opens)?;
    after(&mut editor, |simulator| {
        drag(
            simulator,
            (quote.x + quote.width + 4.0, quote.center_y()),
            &[],
            true,
        );
        simulator.typewrite("UTC");
        Ok(())
    })?;
    assert_eq!(zone(&editor), json!({ "inner": "UTC" }));
    Ok(())
}

#[test]
fn a_list_that_a_variant_holds_takes_an_item_by_its_plus_also_where_it_holds_nothing() -> Result {
    let mut editor = chained(col("n").cast(DataType::Struct(Vec::new())))?;
    // the sidebar has no room for the line, so the call starts laid out
    let (open, close) = (found(&editor, "[")?, found(&editor, "])")?);
    press(
        &mut editor,
        &[((open.x + open.width + close.x) / 2.0, open.center_y())],
    );
    let dtype = &held(&editor)["Cast"]["dtype"]["Literal"]["Struct"];
    assert_eq!(
        dtype
            .as_array()
            .map(Vec::len),
        Some(1),
        "{dtype}"
    );
    seen(&editor, "name=")?;
    Ok(())
}

#[test]
fn the_cross_of_a_line_takes_its_call_out_and_leaves_what_it_was_called_on() -> Result {
    let mut editor = over()?;
    let (literal, line) = seen(&editor, "3")?;
    // the cross stands after its line and the sign of its call
    press(&mut editor, &[(literal + 56.0, line)]);
    assert_eq!(big(&editor)?, r#"pl.col("n")"#);
    Ok(())
}

#[test]
fn an_expression_of_one_line_has_the_one_cross_of_its_place() -> Result {
    let mut editor = filtered(col("n"))?;
    let before = editor
        .document()
        .clone();
    let (end, line) = seen(&editor, ")")?;
    // where the line of a longer chain has a cross of its own
    press(&mut editor, &[(end + 43.0, line)]);
    assert_eq!(editor.document(), &before);
    press(&mut editor, &[(CROSS, line)]);
    assert_eq!(args(&editor)["predicates"], json!([]));
    Ok(())
}

#[test]
fn the_sign_after_a_call_lays_its_arguments_out_under_their_names_and_folds_them_onto_its_line()
-> Result {
    let mut editor = over()?;
    assert!(seen(&editor, "other=").is_err());
    let (_, line) = seen(&editor, "3")?;
    turned(&mut editor, "3")?;
    let (_, name) = seen(&editor, "other=")?;
    let (_, literal) = seen(&editor, "3")?;
    assert!(name == literal && name > line);
    shot(&mut simulator(editor.view()), &light(), "gui-chain-laid")?;
    // laid out, the sign stands after the bracket that opens the arguments
    turned(&mut editor, "gt")?;
    assert!(seen(&editor, "other=").is_err());
    Ok(())
}

#[test]
fn a_press_on_the_three_dots_of_a_folded_call_lays_it_out_as_its_sign_does() -> Result {
    let mut editor = chained(col("n").arg_sort(false, false))?;
    assert!(seen(&editor, "nulls_last=").is_err());
    after(&mut editor, |simulator| {
        simulator.click("…")?;
        Ok(())
    })?;
    seen(&editor, "nulls_last=")?;
    Ok(())
}

#[test]
fn a_call_whose_line_is_wider_than_its_room_starts_laid_out_until_a_person_folds_it() -> Result {
    // a comparison has room on a line of the sidebar, and a cast has not
    seen(&over()?, "3")?;
    assert!(seen(&over()?, "other=").is_err());
    let mut editor = chained(col("n").cast(DataType::Int64))?;
    seen(&editor, "dtype=")?;
    turned(&mut editor, "cast")?;
    assert!(seen(&editor, "dtype=").is_err());
    seen(&editor, "Int64")?;
    Ok(())
}

#[test]
fn a_call_is_on_its_line_while_its_values_are_cut_lightly_and_else_laid_out() -> Result {
    // a card has the room of 33 letters of a text on the line of `eq`
    for (letters, is_laid) in [
        (33, false),
        (40, false),
        (50, true),
    ] {
        let text = "a".repeat(letters);
        let editor = filtered(col("n").eq(lit(text.as_str())))?;
        seen(&editor, &text)?;
        assert_eq!(
            seen(&editor, "other=").is_ok(),
            is_laid,
            "of {letters} letters"
        );
    }
    Ok(())
}

#[test]
fn a_long_value_of_a_folded_call_gives_way_so_that_the_signs_of_its_line_stay_in_reach() -> Result {
    let name = "a".repeat(60);
    let mut editor = chained(col("n").alias(&name))?;
    turned(&mut editor, "alias")?;
    let value = found(&editor, &name)?;
    assert_eq!(value.center_y(), found(&editor, "alias")?.center_y());
    // the sign after the bracket lays the call out again
    turned(&mut editor, &name)?;
    seen(&editor, "name=")?;
    // a long value beside a short one leaves the bracket and the signs in the sidebar as well
    let mut editor = chained(
        col("n")
            .str()
            .replace(lit(name.as_str()), lit("new"), false),
    )?;
    turned(&mut editor, "str.replace")?;
    assert_eq!(
        found(&editor, &name)?.center_y(),
        found(&editor, "new")?.center_y()
    );
    // what stands for the options it leaves out is followed by the bracket and the sign
    turned(&mut editor, "…")?;
    seen(&editor, "pattern=")?;
    Ok(())
}

#[test]
fn a_call_that_is_changed_where_it_is_laid_out_stays_laid_out() -> Result {
    let mut name = "a".repeat(24);
    let mut editor = chained(col("n").alias(&name))?;
    seen(&editor, "name=")?;
    // its line comes to have the room, a letter less at a time
    while name.len() > 1 {
        after(&mut editor, |simulator| {
            simulator.click(name.as_str())?;
            simulator.tap_key(Named::Backspace);
            Ok(())
        })?;
        name.pop();
    }
    assert_eq!(big(&editor)?, r#"pl.col("n").alias("a")"#);
    seen(&editor, "name=")?;
    Ok(())
}

#[test]
fn what_is_typed_into_a_call_its_room_laid_out_keeps_the_focus_when_that_chooses_it() -> Result {
    let name = "a".repeat(24);
    let (before, mut editor) = (
        chained(col("n").alias(&name))?,
        chained(col("n").alias(&name))?,
    );
    let mut window = simulator(before.view());
    window.click(name.as_str())?;
    window.typewrite("b");
    let told: Vec<Message> = window
        .drain()
        .collect();
    for message in told {
        editor.update(message);
    }
    // the first letter chose the call laid out, and the next is typed into the same field
    let mut window = window.rebuild(editor.view());
    window.typewrite("c");
    let told: Vec<Message> = window
        .into_messages()
        .collect();
    for message in told {
        editor.update(message);
    }
    assert!(big(&editor)?.contains("bc"));
    Ok(())
}

#[test]
fn a_call_alone_on_the_line_of_an_argument_has_the_sign_and_is_laid_out_as_the_chain_it_is()
-> Result {
    let mut editor = chained(col("n").gt(col("m")))?;
    turned(&mut editor, "m")?;
    let (other, inner) = (found(&editor, "other=")?, found(&editor, "m")?);
    assert_eq!(other.center_y(), inner.center_y());
    turned(&mut editor, "m")?;
    let (other, inner) = (found(&editor, "other=")?, found(&editor, "m")?);
    assert!(other.x < inner.x && other.y < inner.y);
    // the arguments of the call are a choice of their own
    assert!(seen(&editor, "name=").is_err());
    // the sign after the name folds the chain onto the line of its argument, and the next lays it out
    let after_name = other.x + other.width + spacing::XS + control::S / 2.0;
    press(&mut editor, &[(after_name, other.center_y())]);
    let (other, inner) = (found(&editor, "other=")?, found(&editor, "m")?);
    assert_eq!(other.center_y(), inner.center_y());
    turned(&mut editor, "m")?;
    // its chain takes a call there, by the plus on the line under it
    let inner = found(&editor, "m")?;
    typed(
        &mut editor,
        (inner.x - 51.0, inner.center_y() + 24.0),
        "str.base64_en",
    )?;
    assert_eq!(
        big(&editor)?,
        r#"pl.col("n").gt(pl.col("m").str.base64_encode())"#
    );

    // an item of a list has no name, so the sign that folds its chain stands right of its lines
    let mut editor = filtered(coalesce(&[col("a")]))?;
    turned(&mut editor, "a")?;
    seen(&editor, "exprs=")?;
    // how far the bracket that closes the list lies under the item
    let under =
        |editor: &Editor| -> Result<f32> { Ok(seen(editor, "]")?.1 - seen(editor, "a")?.1) };
    let folded = under(&editor)?;
    turned(&mut editor, "a")?;
    assert!(under(&editor)? > folded);
    shot(&mut simulator(editor.view()), &light(), "gui-chain-item")?;
    // it stands after the sign of the call
    let item = found(&editor, "a")?;
    press(
        &mut editor,
        &[(item.x + item.width + 53.0, item.center_y())],
    );
    assert_eq!(under(&editor)?, folded);
    Ok(())
}

#[test]
fn a_call_alone_in_an_argument_is_laid_out_where_its_line_has_no_room() -> Result {
    // whether what the argument holds stands on the line of its name
    let is_beside = |editor: &Editor, held: &str| -> Result<bool> {
        let (name, held) = (found(editor, "other=")?, found(editor, held)?);
        Ok(name.center_y() == held.center_y())
    };
    let mut editor = filtered(col("n").gt(col("m")))?;
    turned(&mut editor, "m")?;
    assert!(is_beside(&editor, "m")?);
    let long = "a".repeat(40);
    let mut editor = filtered(col("n").gt(col(&long)))?;
    assert!(!is_beside(&editor, &long)?);
    // a person folds it by the sign after its name all the same, and then its value gives way
    let name = found(&editor, "other=")?;
    let sign = name.x + name.width + spacing::XS + control::S / 2.0;
    press(&mut editor, &[(sign, name.center_y())]);
    assert!(is_beside(&editor, &long)?);
    Ok(())
}

#[test]
fn a_name_alone_in_an_argument_has_the_sign_as_well_and_takes_a_call_once_it_is_laid_out() -> Result
{
    let mut named = named();
    named["expressions"]["big"] = written(col("n").gt(lit(3)))?;
    named["expressions"]["big"]["BinaryExpr"]["right"] = json!({ "$expr": "wide" });
    let (mut editor, _) = Editor::open(document(named)?, None, Vec::new());
    tell(&mut editor, Toggle("big".into()));
    turned(&mut editor, "@wide")?;
    // the sign stands after the pill, and under the pill once it is laid out stands the plus
    let lies = found(&editor, "other=")?.center_y();
    let pill = found(&editor, "@wide")?;
    let sign = pill.x + pill.width + spacing::S + spacing::XS + control::S / 2.0;
    press(&mut editor, &[(sign, pill.center_y())]);
    let pill = found(&editor, "@wide")?;
    assert!(pill.center_y() > lies);
    let plus = (pill.x + spacing::XS, pill.center_y() + control::S);
    typed(&mut editor, plus, "abs")?;
    assert_eq!(big(&editor)?, r#"pl.col("n").gt(@wide.abs())"#);
    Ok(())
}

#[test]
fn a_call_alone_in_a_variant_has_its_sign_on_the_line_of_the_variant() -> Result {
    let dtype = DataTypeExpr::OfExpr(Box::new(col("m")));
    let mut editor = filtered(col("n").strict_cast(dtype))?;
    turned(&mut editor, "…")?;
    let (tag, inner) = (found(&editor, "OfExpr")?, found(&editor, "m")?);
    assert_eq!(tag.center_y(), inner.center_y());
    // the bracket of the variant stands between that of the call and the sign
    let bracket = found(&editor, "(")?.width;
    let sign = inner.x + inner.width + bracket + 27.0;
    press(&mut editor, &[(sign, inner.center_y())]);
    let (tag, inner) = (found(&editor, "OfExpr")?, found(&editor, "m")?);
    assert!(tag.y < inner.y);
    turned(&mut editor, "OfExpr")?;
    let (tag, inner) = (found(&editor, "OfExpr")?, found(&editor, "m")?);
    assert_eq!(tag.center_y(), inner.center_y());
    Ok(())
}

/// Presses the pick of a method at `at`, types `typed` in it, and takes the first it offers.
fn typed(
    editor: &mut Editor,
    at: (f32, f32),
    typed: &str,
) -> Result {
    after(editor, |simulator| {
        drag(simulator, at, &[], true);
        simulator.typewrite(typed);
        simulator.tap_key(Named::Enter);
        Ok(())
    })?;
    Ok(())
}

/// Returns where the plus under the chain of `big` is pressed.
fn plus(editor: &Editor) -> Result<(f32, f32)> {
    // the plus stands under the `gt` of its chain, over what says who uses the entry
    let ((gt, _), (_, used)) = (seen(editor, "gt")?, seen(editor, "used by nothing")?);
    Ok((gt - 4.0, used - 22.0))
}

/// Types `str.base64_en` in the plus under the chain of `big`, and takes the method it leaves.
fn encoded(editor: &mut Editor) -> Result {
    let plus = plus(editor)?;
    typed(editor, plus, "str.base64_en")
}

#[test]
fn the_plus_under_a_chain_is_typed_in_to_narrow_the_methods_it_offers_and_calls_the_one_picked()
-> Result {
    let mut editor = over()?;
    let plus = plus(&editor)?;
    after(&mut editor, |simulator| {
        drag(simulator, plus, &[], true);
        // a method is offered by its full name, and all are until one is typed
        simulator.find("alias")?;
        simulator.typewrite("len str");
        simulator.find("str.len_chars")?;
        assert!(
            simulator
                .find("alias")
                .is_err()
        );
        Ok(())
    })?;
    encoded(&mut editor)?;
    assert_eq!(big(&editor)?, r#"pl.col("n").gt(3).str.base64_encode()"#);
    seen(&editor, "str.base64_encode")?;
    // an operator is taken for its method
    let mut editor = over()?;
    typed(&mut editor, plus, ">")?;
    assert!(big(&editor)?.starts_with(r#"pl.col("n").gt(3).gt("#));
    // and a call for what Python writes
    let mut editor = over()?;
    typed(&mut editor, plus, "round(2)")?;
    assert_eq!(big(&editor)?, r#"pl.col("n").gt(3).round(2, …)"#);
    Ok(())
}

#[test]
fn the_plus_at_the_end_of_a_line_puts_a_call_between_it_and_the_next() -> Result {
    let mut editor = chained(
        col("n")
            .gt(lit(3))
            .alias("big"),
    )?;
    let line = found(&editor, "gt")?;
    let on_line = |candidate: Candidate<'_>| match candidate {
        Candidate::TextInput { state, bounds, .. } if state.text() == "+" => {
            (bounds.center_y() == line.center_y()).then_some(bounds)
        }
        _ => None,
    };
    let plus = simulator(editor.view())
        .find(on_line)?
        .center();
    typed(&mut editor, (plus.x, plus.y), "not_")?;
    assert_eq!(big(&editor)?, r#"pl.col("n").gt(3).not_().alias("big")"#);
    Ok(())
}

#[test]
fn a_call_that_is_laid_out_stays_so_while_calls_come_and_go_around_it() -> Result {
    let mut editor = chained(
        col("n")
            .abs()
            .gt(lit(3)),
    )?;
    turned(&mut editor, "3")?;
    encoded(&mut editor)?;
    seen(&editor, "other=")?;
    // the cross of the call before it
    let (abs, line) = seen(&editor, "abs")?;
    press(&mut editor, &[(abs + 43.0, line)]);
    assert_eq!(big(&editor)?, r#"pl.col("n").gt(3).str.base64_encode()"#);
    seen(&editor, "other=")?;
    Ok(())
}

#[test]
fn a_call_in_an_argument_stays_laid_out_while_the_chain_around_it_grows() -> Result {
    let inner = col("m").alias("x");
    let mut editor = chained(col("n").gt(inner))?;
    turned(&mut editor, "x")?;
    seen(&editor, "name=")?;
    encoded(&mut editor)?;
    assert_eq!(
        big(&editor)?,
        r#"pl.col("n").gt(pl.col("m").alias("x")).str.base64_encode()"#
    );
    seen(&editor, "name=")?;
    Ok(())
}

#[test]
fn what_is_chosen_of_a_call_is_its_cards_whichever_nodes_come_and_go_before_it() -> Result {
    let mut editor = filtered(col("n").gt(lit(1)))?;
    turned(&mut editor, "1")?;
    seen(&editor, "other=")?;
    editor.update(Message::Edit(Edit::Remove(List::File, vec![0])));
    seen(&editor, "other=")?;
    Ok(())
}
