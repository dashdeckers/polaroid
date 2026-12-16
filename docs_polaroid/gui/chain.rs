//! The chain of an expression: its lines, a call put on, replaced and taken out, its arguments.

use polaroid_builtins::Methods;
use polaroid_edit::{Edit, List};
use polaroid_gui::sidebar::Message::Toggle;
use polaroid_gui::{Chain, Editor, Form, Message};
use polaroid_iced::theme::light;
use polars::prelude::{Expr, RankOptions, RoundMode, col, lit};
use serde_json::{Value, json};

use crate::carry::carried;
use crate::entry::tell;
use crate::iced_tests::kit::{shot, simulator};
use crate::sidebar::named;
use crate::{Result, after, document, laid, opened, press, rows};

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

/// Returns how wide what `editor` shows as `text` is.
fn wide(
    editor: &Editor,
    text: &str,
) -> Result<f32> {
    let seen = simulator(editor.view())
        .find(text)?
        .bounds();
    Ok(seen.width)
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

/// Returns an editor on a filter laid open, which keeps the rows where `n` is over one.
fn filtered() -> Result<Editor> {
    let (open, beside) = laid();
    let over = json!({ "id": "over", "block": "filter", "inputs": ["sound/frame"], "ui": open });
    let mut fields = json!({ "nodes": [rows("sound", beside), over] });
    fields["nodes"][1]["args"] = json!({ "predicates": [written(col("n").gt(lit(1)))?] });
    Ok(opened(fields)?.0)
}

#[test]
fn a_field_of_a_card_that_takes_an_expression_shows_its_chain() -> Result {
    let editor = filtered()?;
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
    let mut editor = filtered()?;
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
fn where_nothing_stands_a_chain_is_one_line_that_is_no_call() {
    let [line] = &Chain::new(&Methods::default(), &Value::Null).lines[..] else {
        panic!("nothing is one line");
    };
    assert_eq!((line.text.as_str(), &line.call), ("_", &None));
}

#[test]
fn a_call_is_on_one_line_while_each_argument_it_shows_is_drawn_there() -> Result {
    let methods = Methods::default();
    let plain = Chain::new(&methods, &written(col("n").gt(lit(3)))?);
    let nested = Chain::new(&methods, &written(col("n").gt(col("m").sum()))?);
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
fn the_pick_of_a_call_puts_another_method_in_its_place_on_what_it_was_called_on() -> Result {
    let mut editor = over()?;
    after(&mut editor, |simulator| {
        simulator.click("gt")?;
        simulator.click("add")?;
        Ok(())
    })?;
    // the new call starts from its own defaults
    assert_eq!(big(&editor)?, r#"pl.col("n").add(_)"#);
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
    assert_eq!(wide(&editor, "2")?, wide(&editor, "n")?);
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
    let dots = seen(&editor, "…")?;
    press(&mut editor, &[dots]);
    // what is held has twice the letters of the name before it, in the same font
    assert!(wide(&editor, "HalfToEven")? < 3.0 * wide(&editor, "mode=")?);
    after(&mut editor, |simulator| {
        simulator.click("HalfToEven")?;
        simulator.click("HalfAwayFromZero")?;
        Ok(())
    })?;
    let round = &editor
        .shown()
        .expressions["big"]
        .args["Function"]["function"]["Round"];
    assert_eq!(round, &json!({ "decimals": 2, "mode": "HalfAwayFromZero" }));
    Ok(())
}

#[test]
fn what_may_be_left_out_reads_none_until_it_is_typed_and_its_cross_puts_nothing_back() -> Result {
    let mut editor = chained(col("n").rank(RankOptions::default(), Some(7)))?;
    let seed = |editor: &Editor| {
        editor
            .shown()
            .expressions["big"]
            .args["Function"]["function"]["Rank"]["seed"]
            .clone()
    };
    let dots = seen(&editor, "…")?;
    press(&mut editor, &[dots]);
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
fn the_cross_of_a_line_takes_its_call_out_and_leaves_what_it_was_called_on() -> Result {
    let mut editor = over()?;
    let (literal, line) = seen(&editor, "3")?;
    // the cross stands after its line
    press(&mut editor, &[(literal + 30.0, line)]);
    assert_eq!(big(&editor)?, r#"pl.col("n")"#);
    Ok(())
}

#[test]
fn a_double_press_on_a_bracket_lays_the_arguments_of_a_call_out_under_their_names() -> Result {
    let mut editor = over()?;
    assert!(seen(&editor, "other=").is_err());
    let (literal, line) = seen(&editor, "3")?;
    let bracket = (literal + 12.0, line);
    press(&mut editor, &[bracket, bracket]);
    let (_, name) = seen(&editor, "other=")?;
    let (_, literal) = seen(&editor, "3")?;
    assert!(name == literal && name > line);
    shot(&mut simulator(editor.view()), &light(), "gui-chain-laid")?;
    Ok(())
}

/// Presses the plus under the chain of `big`, and picks `base64_encode` of `str` to call.
fn encoded(editor: &mut Editor) -> Result {
    // the plus stands under the `gt` of its chain, over what says who uses the entry
    let ((plus, _), (_, used)) = (seen(editor, "gt")?, seen(editor, "used by nothing")?);
    press(editor, &[(plus - 4.0, used - 22.0)]);
    after(editor, |simulator| {
        simulator.click("base")?;
        simulator.click("str")?;
        Ok(())
    })?;
    after(editor, |simulator| {
        simulator.click("method")?;
        simulator.click("base64_encode")?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn the_plus_under_a_chain_asks_for_a_namespace_and_calls_the_method_picked_from_it() -> Result {
    let mut editor = over()?;
    encoded(&mut editor)?;
    assert_eq!(big(&editor)?, r#"pl.col("n").gt(3).str.base64_encode()"#);
    Ok(())
}

#[test]
fn a_call_that_is_laid_out_stays_so_while_calls_come_and_go_around_it() -> Result {
    let mut editor = chained(
        col("n")
            .abs()
            .gt(lit(3)),
    )?;
    let (literal, line) = seen(&editor, "3")?;
    let bracket = (literal + 12.0, line);
    press(&mut editor, &[bracket, bracket]);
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
    let (alias, line) = seen(&editor, "alias")?;
    let bracket = (alias + 25.0, line);
    press(&mut editor, &[bracket, bracket]);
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
    let mut editor = filtered()?;
    let (literal, line) = seen(&editor, "1")?;
    let bracket = (literal + 12.0, line);
    press(&mut editor, &[bracket, bracket]);
    seen(&editor, "other=")?;
    editor.update(Message::Edit(Edit::Remove(List::File, vec![0])));
    seen(&editor, "other=")?;
    Ok(())
}
