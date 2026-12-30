//! The kernels of plugins in a chain: offered among the functions, and read as a call.

use iced::Rectangle;
use polaroid_core::kernels::Takes;
use polaroid_form::Control;
use polaroid_gui::sidebar::Message::Toggle;
use polaroid_gui::{Editor, Message};
use polaroid_iced::theme::light;
use polaroid_work::Answer;
use serde_json::{Value, json};

use crate::chain::turned;
use crate::entry::tell;
use crate::iced_tests::kit::{shot, simulator};
use crate::sidebar::named;
use crate::{Result, after, document, press, told};

/// Returns an editor on a file that names `expr` as `big`, its entry laid open, that was told
/// of the kernel `kit.scale`, which takes a column and a whole number, of `kit.mix`, which takes
/// a column, a map, several of a few values and any of two kinds, and of one that is refused.
fn kernelled(expr: Value) -> Result<Editor> {
    let mut named = named();
    named["expressions"] = json!({ "big": expr });
    let document = document(named)?;
    let (mut known, _) = told(&document)?;
    let kwargs = json!({
        "type": "object",
        "properties": { "by": { "type": "integer" } },
        "required": ["by"],
    });
    let mixed = json!({
        "type": "object",
        "properties": {
            "weights": { "type": "object", "additionalProperties": { "type": "integer" } },
            "stats": { "type": "array", "items": { "enum": ["mean", "max", "min"] } },
            "fill": { "anyOf": [{ "type": "integer" }, { "type": "string" }] },
        },
    });
    let takes = |kwargs| {
        Ok(Takes {
            inputs: vec!["column".to_owned()],
            kwargs,
        })
    };
    known.kernels = vec![
        ("kit.scale".to_owned(), takes(kwargs)),
        ("kit.mix".to_owned(), takes(mixed)),
        ("kit.bad".to_owned(), Err("it is refused".to_owned())),
    ];
    let (mut editor, _) = Editor::open(document, None, Vec::new());
    editor.update(Message::Told(Ok(Answer::Known(known))));
    tell(&mut editor, Toggle("big".into()));
    Ok(editor)
}

#[test]
fn a_kernel_of_a_plugin_that_loaded_is_offered_where_a_chain_starts_and_its_call_is_put() -> Result
{
    let mut editor = kernelled(Value::Null)?;
    after(&mut editor, |simulator| {
        simulator.click("pl.…")?;
        simulator.typewrite("kit");
        // a kernel that is refused is not offered
        assert!(
            simulator
                .find("kit.bad")
                .is_err()
        );
        simulator.click("kit.scale")?;
        Ok(())
    })?;
    assert_eq!(
        editor
            .document()
            .expressions["big"],
        json!({ "$kernel": "kit.scale", "inputs": [null], "kwargs": {} })
    );
    Ok(())
}

#[test]
fn a_call_of_a_kernel_is_a_line_of_its_chain_with_a_field_for_each_input_and_each_kwarg() -> Result
{
    let call = json!({ "$kernel": "kit.scale", "inputs": [{ "Column": "n" }], "kwargs": {} });
    let editor = kernelled(call)?;
    let chain = &editor
        .shown()
        .expressions["big"]
        .chains[&"".into()];
    let [line] = &chain.lines[..] else {
        return Err("a kernel is called on nothing, so its chain is one line".into());
    };
    assert_eq!(line.text, r#"kit.scale(pl.col("n"), by=None)"#);
    let call = line
        .call
        .as_ref()
        .ok_or("the line is a call")?;
    let controls: Vec<_> = call
        .args
        .iter()
        .map(|arg| {
            (
                arg.name.as_str(),
                arg.form.fields[0]
                    .control
                    .held(),
            )
        })
        .collect();
    assert!(matches!(
        controls[..],
        [
            ("column", Control::Expression),
            ("by", Control::Number(_))
        ]
    ));
    shot(&mut simulator(editor.view()), &light(), "gui-chain-kernel")?;
    Ok(())
}

#[test]
fn on_its_line_a_call_names_an_option_that_has_to_be_given_and_is_not() -> Result {
    let call = json!({ "$kernel": "kit.scale", "inputs": [{ "Column": "n" }], "kwargs": {} });
    let mut editor = kernelled(call)?;
    // the sidebar has no room for the line, and the sign folds the call onto it all the same
    turned(&mut editor, "kit.scale")?;
    let (call, name) = (found(&editor, "kit.scale")?, found(&editor, "by=")?);
    assert_eq!(call.center_y(), name.center_y());
    Ok(())
}

/// Returns an editor on the call of `kit.mix` on the column `n` with these `kwargs`. The
/// sidebar has no room for the line of the call, so it is laid out.
fn mixed(kwargs: Value) -> Result<Editor> {
    kernelled(json!({ "$kernel": "kit.mix", "inputs": [{ "Column": "n" }], "kwargs": kwargs }))
}

/// Returns the kwargs of the kernel that `big` of `editor` calls, as its file has them.
fn kwargs(editor: &Editor) -> &Value {
    &editor
        .document()
        .expressions["big"]["kwargs"]
}

/// Returns where `editor` shows `text`.
fn found(
    editor: &Editor,
    text: &str,
) -> Result<Rectangle> {
    let found = simulator(editor.view())
        .find(text)?
        .bounds();
    Ok(found)
}

#[test]
fn a_map_is_its_entries_after_their_keys_in_braces_each_before_the_cross_that_takes_it_out()
-> Result {
    let mut editor = mixed(json!({ "weights": { "a": 1, "b": 2 } }))?;
    let (name, key) = (found(&editor, "weights=")?, found(&editor, "\"a\":")?);
    assert!(name.x < key.x && name.y < key.y);
    after(&mut editor, |simulator| {
        simulator.click("1")?;
        simulator.typewrite("3");
        Ok(())
    })?;
    let typed = &kwargs(&editor)["weights"]["a"];
    assert!(typed == 13 || typed == 31);
    let last = found(&editor, "2")?;
    press(
        &mut editor,
        &[(last.x + last.width + 14.0, last.center_y())],
    );
    assert_eq!(kwargs(&editor)["weights"]["b"], Value::Null);
    Ok(())
}

#[test]
fn several_of_a_few_values_are_a_pick_to_a_line_over_a_plus_that_adds_the_first_not_held() -> Result
{
    let mut editor = mixed(json!({ "stats": ["mean"] }))?;
    after(&mut editor, |simulator| {
        simulator.click("mean")?;
        simulator.click("max")?;
        Ok(())
    })?;
    assert_eq!(kwargs(&editor)["stats"], json!(["max"]));
    // the plus stands a line under the last pick
    let held = found(&editor, "max")?;
    press(&mut editor, &[(held.x + 5.0, held.center_y() + 25.0)]);
    assert_eq!(kwargs(&editor)["stats"], json!(["max", "mean"]));
    // the cross of a pick stands after it
    press(
        &mut editor,
        &[(held.x + held.width + 14.0, held.center_y())],
    );
    assert_eq!(kwargs(&editor)["stats"], json!(["mean"]));
    Ok(())
}

#[test]
fn what_takes_any_of_several_kinds_is_the_pick_of_its_kind_before_what_it_holds() -> Result {
    let mut editor = mixed(json!({ "fill": "zero" }))?;
    let (kind, held) = (found(&editor, "text")?, found(&editor, "zero")?);
    assert!(kind.center_y() == held.center_y() && kind.x < held.x);
    // a kind that is picked puts what it starts from
    after(&mut editor, |simulator| {
        simulator.click("text")?;
        simulator.click("whole number")?;
        Ok(())
    })?;
    assert_eq!(kwargs(&editor)["fill"], json!(0));
    // what holds no kind yet is the pick alone, which reads `None`
    let mut editor = mixed(json!({}))?;
    after(&mut editor, |simulator| {
        simulator.click("None")?;
        simulator.click("text")?;
        Ok(())
    })?;
    assert_eq!(kwargs(&editor)["fill"], json!(""));
    Ok(())
}
