//! The chain of an expression: its lines, a call put on, replaced and taken out, its arguments.

use polaroid_builtins::Methods;
use polaroid_gui::sidebar::Message::Toggle;
use polaroid_gui::{Chain, Editor, Form};
use polaroid_iced::theme::light;
use polars::prelude::{Expr, col, lit};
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

#[test]
fn the_plus_under_a_chain_asks_for_a_namespace_and_calls_the_method_picked_from_it() -> Result {
    let mut editor = over()?;
    let (plus, line) = seen(&editor, "gt")?;
    press(&mut editor, &[(plus - 4.0, line + 22.0)]);
    after(&mut editor, |simulator| {
        simulator.click("base")?;
        simulator.click("str")?;
        Ok(())
    })?;
    after(&mut editor, |simulator| {
        simulator.click("method")?;
        simulator.click("base64_encode")?;
        Ok(())
    })?;
    assert_eq!(big(&editor)?, r#"pl.col("n").gt(3).str.base64_encode()"#);
    Ok(())
}
