//! The plugins of the sidebar: how each stands, its kernels, and a person's word on one.

use std::path::PathBuf;

use polaroid_gui::sidebar::Message::Trust;
use polaroid_gui::{Editor, Message};
use polaroid_iced::theme::light;
use polaroid_work::{Answer, Ask, Library, Standing};
use serde_json::json;

use crate::iced_tests::kit::{shot, simulator};
use crate::mode::says;
use crate::sidebar::{named, search};
use crate::{Result, document, told};

/// Returns where the library of the made-up plugin `name` lies beside the file.
fn library(name: &str) -> PathBuf {
    PathBuf::from(format!("/work/plugins/{name}/lib{name}.so"))
}

/// Returns an editor, `allow` allowed, that was told of four plugins: one that waits, one of the
/// user's own that is loaded, one beside the file that is loaded, and one that is refused.
fn found(allow: &[&str]) -> Result<Editor> {
    let document = document(named())?;
    let (mut known, _) = told(&document)?;
    let plugin = |name: &str, standing, is_asked: bool| Library {
        name: name.to_owned(),
        standing,
        asked: is_asked.then(|| library(name)),
    };
    known.libraries = vec![
        plugin("utils", Standing::Waiting, true),
        plugin("kit", Standing::Loaded, false),
        plugin("own", Standing::Loaded, true),
        plugin(
            "bad",
            Standing::Refused("it has two libraries".to_owned()),
            true,
        ),
    ];
    known.kernels = vec![
        ("own.fft".to_owned(), Ok(json!({}))),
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
    editor.update(Message::Told(Ok(Answer::Known(known))));
    Ok(editor)
}

#[test]
fn the_plugins_found_are_listed_below_the_rest_each_with_how_it_stands_and_its_kernels() -> Result {
    let mut editor = found(&[])?;
    for said in [
        "Plugins",
        "utils",
        "waits for you",
        "loaded",
        "it has two libraries",
        "own.fft",
    ] {
        assert!(says(&editor, said), "{said}");
    }
    search(&mut editor, "uti");
    assert!(says(&editor, "utils") && !says(&editor, "kit"));
    Ok(())
}

#[test]
fn a_plugin_that_waits_has_load_and_one_loaded_beside_the_file_has_unload_and_no_other_has_either()
-> Result {
    let editor = found(&[])?;
    for (word, plugin, is_allowed) in [
        ("load", "utils", true),
        ("unload", "own", false),
    ] {
        let mut simulator = simulator(editor.view());
        simulator.click(word)?;
        let pressed: Vec<_> = simulator
            .into_messages()
            .collect();
        let trust = Trust(plugin.to_owned(), library(plugin), is_allowed);
        assert_eq!(pressed, [Message::Sidebar(trust)]);
    }
    Ok(())
}

#[test]
fn a_word_on_a_plugin_that_was_written_opens_the_file_anew_in_new_workers_and_checks_it() -> Result
{
    let mut editor = found(&[])?;
    let asks = editor.update(Message::Trusted("utils".to_owned(), true, Ok(())));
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
    assert!(!says(&editor, "Plugins"));
    Ok(())
}

#[test]
fn a_plugin_that_is_unloaded_is_no_longer_allowed_for_the_window_alone() -> Result {
    let mut editor = found(&["own", "utils"])?;
    let asks = editor.update(Message::Trusted("own".to_owned(), false, Ok(())));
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
    let asks = editor.update(Message::Trusted("utils".to_owned(), true, Err(why.clone())));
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
    let editor = found(&[])?;
    shot(&mut simulator(editor.view()), &light(), "gui-plugins")?;
    Ok(())
}
