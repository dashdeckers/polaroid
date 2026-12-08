//! The kernels of plugins in a chain: offered among the functions, and read as a call.

use polaroid_form::Control;
use polaroid_gui::sidebar::Message::Toggle;
use polaroid_gui::{Editor, Message};
use polaroid_iced::theme::light;
use polaroid_work::Answer;
use serde_json::{Value, json};

use crate::entry::tell;
use crate::iced_tests::kit::{shot, simulator};
use crate::sidebar::named;
use crate::{Result, after, document, told};

/// Returns an editor on a file that names `expr` as `big`, its entry laid open, that was told
/// of the kernel `kit.scale`, which takes a whole number, and of one that is refused.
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
    known.kernels = vec![
        ("kit.scale".to_owned(), Ok(kwargs)),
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
        json!({ "$kernel": "kit.scale", "inputs": [], "kwargs": {} })
    );
    Ok(())
}

#[test]
fn a_call_of_a_kernel_is_a_line_of_its_chain_with_a_field_for_each_kwarg() -> Result {
    let call = json!({ "$kernel": "kit.scale", "inputs": [{ "Column": "n" }], "kwargs": {} });
    let editor = kernelled(call)?;
    let chain = &editor
        .shown()
        .expressions["big"]
        .chains[&"".into()];
    let [line] = &chain.lines[..] else {
        return Err("a kernel is called on nothing, so its chain is one line".into());
    };
    // what its line leaves out is an ellipsis, as for any call
    assert_eq!(line.text, r#"kit.scale(pl.col("n"), …)"#);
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
            ("inputs", Control::List(_)),
            ("by", Control::Number(_))
        ]
    ));
    shot(&mut simulator(editor.view()), &light(), "gui-chain-kernel")?;
    Ok(())
}
