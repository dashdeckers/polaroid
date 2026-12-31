//! The plugins of the sidebar: how each stands, its kernels, and a person's word on one.

use std::path::PathBuf;

use polaroid_core::kernels::Takes;
use polaroid_gui::sidebar::Message::Toggle;
use polaroid_gui::{Command, Deed, Editor, Message, Status};
use polaroid_iced::View;
use polaroid_iced::theme::light;
use polaroid_work::{Answer, Ask, Library, Standing};
use serde_json::{Value, json};

use crate::chain::seen;
use crate::iced_tests::kit::{shot, simulator};
use crate::mode::says;
use crate::run::{file, ran, run};
use crate::sidebar::{named, search};
use crate::{Result, after, answered, document, press, questions, told};

/// Why the plugin `bad`, which a person allowed, is refused.
const REFUSED: &str = "was built with Polars 0.54.0, and polaroid uses Polars 0.55.2";

/// Returns where the library of the made-up plugin `name` lies beside the file.
fn library(name: &str) -> PathBuf {
    PathBuf::from(format!("/work/plugins/{name}/lib{name}.so"))
}

/// Returns an editor, `allow` allowed, that was told of four plugins: one of the user's own that is
/// loaded, and three beside the file, of which one waits, one is loaded and one is refused.
fn found(allow: &[&str]) -> Result<Editor> {
    found_in(named(), allow)
}

/// Returns `found(allow)` on the file `fields`.
fn found_in(
    fields: Value,
    allow: &[&str],
) -> Result<Editor> {
    let document = document(fields)?;
    let (mut known, _) = told(&document)?;
    let plugin = |name: &str, standing, is_asked: bool| Library {
        name: name.to_owned(),
        standing,
        asked: is_asked.then(|| library(name)),
        built: None,
    };
    known.libraries = vec![
        plugin("utils", Standing::Waiting, true),
        plugin("kit", Standing::Loaded, false),
        plugin("own", Standing::Loaded, true),
        plugin("bad", Standing::Refused(REFUSED.to_owned()), true),
    ];
    let clean = serde_json::from_value(json!({ "nodes": [] }))?;
    known
        .groups
        .insert("own.clean".to_owned(), clean);
    let takes = Takes {
        inputs: Vec::new(),
        kwargs: json!({}),
    };
    known.kernels = vec![
        ("own.fft".to_owned(), Ok(takes)),
        (
            "utils".to_owned(),
            Err("the plugin `utils` is found and not loaded".to_owned()),
        ),
    ];
    let allow = allow
        .iter()
        .map(ToString::to_string)
        .collect();
    let (mut editor, _) = Editor::open(document, None, allow);
    editor.update(Message::View(View::default()));
    editor.update(Message::Told(Ok(Answer::Known(known))));
    Ok(editor)
}

/// Presses the arrow of the plugin `name` in the sidebar of `editor`.
fn unfold(
    editor: &mut Editor,
    name: &str,
) {
    editor.update(Message::Sidebar(Toggle(
        format!("{name}.")
            .as_str()
            .into(),
    )));
}

#[test]
fn the_plugins_found_are_listed_below_the_rest_each_with_how_it_stands_and_how_much_it_brings()
-> Result {
    let mut editor = found(&[])?;
    for said in [
        "Plugins",
        "utils",
        "waits for your word · 0 groups · its functions are read once it is loaded",
        "loaded · 1 function · 1 group",
        REFUSED,
    ] {
        assert!(says(&editor, said), "{said}");
    }
    search(&mut editor, "uti");
    assert!(says(&editor, "utils") && !says(&editor, "kit"));
    Ok(())
}

#[test]
fn a_plugin_laid_open_shows_each_function_and_group_it_brings() -> Result {
    let mut editor = found(&[])?;
    let brought = [
        "functions",
        "own.fft",
        "groups",
        "own.clean",
    ];
    assert!(
        !brought
            .iter()
            .any(|said| says(&editor, said))
    );
    unfold(&mut editor, "own");
    for said in brought {
        assert!(says(&editor, said), "{said}");
    }
    // a plugin that brings none of a kind has no list of that kind
    unfold(&mut editor, "own");
    unfold(&mut editor, "kit");
    assert!(!says(&editor, "functions") && !says(&editor, "groups"));
    Ok(())
}

#[test]
fn a_plugin_is_laid_open_and_closed_by_its_arrow_and_by_a_double_press_on_its_name() -> Result {
    let mut editor = found(&[])?;
    // searched for, so that it is in the window
    search(&mut editor, "ow");
    let own = seen(&editor, "own")?;
    for at in [
        vec![own, own],
        vec![(24.0, own.1)],
    ] {
        press(&mut editor, &at);
        assert!(says(&editor, "own.fft"));
        press(&mut editor, &at);
        assert!(!says(&editor, "own.fft"));
    }
    Ok(())
}

#[test]
fn a_double_press_on_a_function_of_a_plugin_lays_the_plugin_open_in_the_sidebar() -> Result {
    let calling = |predicate: Value| -> Result<Editor> {
        let mut fields = crate::carry::file();
        fields["nodes"][2]["args"]["predicates"] = json!([predicate]);
        let mut editor = found_in(fields, &[])?;
        editor.update(Message::Command(Command::Names));
        Ok(editor)
    };
    let mut editor =
        calling(json!({ "$kernel": "utils.apply_fft", "inputs": [{ "Column": "n" }] }))?;
    let called = seen(&editor, "utils.apply_fft")?;
    press(&mut editor, &[called, called]);
    assert!(says(&editor, "Plugins"));
    assert_eq!(editor.document().ui["open"], json!({ "utils.": true }));
    // a name that nothing has opens nothing
    let mut editor = calling(json!({ "$expr": "my.rate" }))?;
    let before = editor
        .document()
        .clone();
    let gone = seen(&editor, "@my.rate")?;
    press(&mut editor, &[gone, gone]);
    assert_eq!(editor.document(), &before);
    Ok(())
}

#[test]
fn the_search_finds_a_plugin_by_what_it_brings() -> Result {
    let mut editor = found(&[])?;
    search(&mut editor, "fft");
    assert!(says(&editor, "own") && !says(&editor, "kit"));
    // it is closed as it was
    assert!(!says(&editor, "own.fft"));
    Ok(())
}

#[test]
fn look_again_has_a_new_worker_find_the_plugins_and_what_was_run_stays_unless_they_changed()
-> Result {
    let (mut editor, mut worker) = ran(file())?;
    editor.update(Message::Command(Command::Names));
    let asks = after(&mut editor, |window| {
        window.click("look again")?;
        Ok(())
    })?;
    assert!(
        matches!(
            &asks[..],
            [
                Ask::Open { .. },
                Ask::Check { .. }
            ]
        ),
        "{asks:?}"
    );
    answered(&mut editor, &mut worker, asks);
    let is_run = |editor: &Editor| {
        let cards = &editor.shown().cards;
        cards
            .values()
            .all(|card| card.status == Status::Ran)
    };
    assert!(is_run(&editor));

    // a plugin that was not there before, with a group that says no places
    let (mut known, _) = told(editor.document())?;
    known.libraries = vec![Library {
        name: "kit".to_owned(),
        standing: Standing::Loaded,
        asked: None,
        built: None,
    }];
    let group = json!({ "nodes": [{ "id": "in", "block": "input" }] });
    known
        .groups
        .insert("kit.clean".to_owned(), serde_json::from_value(group)?);
    let other = Message::Told(Ok(Answer::Known(known)));
    assert!(
        editor
            .update(other.clone())
            .contains(&Deed::End)
    );
    assert!(!is_run(&editor) && !editor.holds());
    assert!(says(
        &editor,
        "The plugins have changed, and what the runner held is gone."
    ));

    // the plugins of the last Run are no others when a worker tells of them again
    let asks = run(&mut editor)?;
    answered(&mut editor, &mut worker, asks);
    assert!(is_run(&editor));
    assert_eq!(editor.update(other), []);
    assert!(is_run(&editor));
    Ok(())
}

#[test]
fn a_file_opened_anew_after_a_worker_was_lost_is_opened_in_two_new_workers() -> Result {
    let why = "the worker has ended";
    let (mut editor, _) = ran(file())?;
    editor.update(Message::Command(Command::Names));
    editor.update(Message::Told(Err(why.to_owned())));
    assert!(editor.holds() && says(&editor, why));
    after(&mut editor, |window| {
        window.click("look again")?;
        Ok(())
    })?;
    // the program keeps no runner of an editor that holds nothing
    assert!(!editor.holds());
    assert!(!says(&editor, why));
    Ok(())
}

#[test]
fn a_plugin_that_waits_has_load_one_loaded_beside_the_file_has_unload_and_one_refused_after_a_word_has_forget()
-> Result {
    let mut editor = found(&[])?;
    for (word, plugin, is_allowed) in [
        ("load", "utils", true),
        ("unload", "own", false),
        ("forget", "bad", false),
    ] {
        // searched for, so that it is in the window
        search(&mut editor, plugin);
        let mut simulator = simulator(editor.view());
        simulator.click(word)?;
        let pressed: Vec<_> = simulator
            .into_messages()
            .collect();
        let trust = Message::Trust(plugin.to_owned(), library(plugin), is_allowed);
        assert_eq!(pressed, std::slice::from_ref(&trust));
        let deed = Deed::Trust(plugin.to_owned(), library(plugin), is_allowed);
        assert_eq!(editor.update(trust), [deed]);
    }
    Ok(())
}

#[test]
fn a_word_on_a_plugin_that_was_written_opens_the_file_anew_in_a_new_worker_and_checks_it() -> Result
{
    let mut editor = found(&[])?;
    let asks = questions(editor.update(Message::Trusted("utils".to_owned(), true, Ok(()))));
    assert!(
        matches!(
            &asks[..],
            [
                Ask::Open { .. },
                Ask::Check { .. }
            ]
        ),
        "{asks:?}"
    );
    // the list stays until the new one comes
    assert!(says(&editor, "Plugins"));
    Ok(())
}

#[test]
fn a_plugin_that_is_unloaded_is_no_longer_allowed_for_the_window_alone() -> Result {
    let mut editor = found(&["own", "utils"])?;
    let asks = questions(editor.update(Message::Trusted("own".to_owned(), false, Ok(()))));
    let open = Ask::Open {
        file: None,
        allow: vec!["utils".to_owned()],
    };
    assert_eq!(asks.first(), Some(&open));
    Ok(())
}

#[test]
fn a_word_on_a_plugin_that_could_not_be_written_is_said_and_opens_nothing() -> Result {
    let mut editor = found(&[])?;
    let why = "`allowed.json` cannot be written".to_owned();
    let asks =
        questions(editor.update(Message::Trusted("utils".to_owned(), true, Err(why.clone()))));
    assert_eq!(asks, []);
    assert!(says(&editor, &why) && says(&editor, "Plugins"));
    Ok(())
}

#[test]
fn a_word_on_a_plugin_is_a_line_of_the_log() {
    let line = |is_allowed, done| {
        polaroid_gui::log::told(&Message::Trusted("utils".to_owned(), is_allowed, done))
    };
    assert_eq!(line(true, Ok(())), ["plugin `utils` allowed"]);
    assert_eq!(line(false, Ok(())), ["plugin `utils` forgotten"]);
    assert_eq!(
        line(true, Err("no".to_owned())),
        ["plugin `utils` stays as it is: no"]
    );
}

#[test]
fn the_plugins_of_the_sidebar_are_pictured() -> Result {
    let mut editor = found(&[])?;
    // searched for and laid open, so that the plugins are in the window with all they show
    search(&mut editor, "o");
    unfold(&mut editor, "own");
    shot(&mut simulator(editor.view()), &light(), "gui-plugins")?;
    Ok(())
}
