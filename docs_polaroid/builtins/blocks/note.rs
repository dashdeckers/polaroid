//! The note: a text in Typst that checks sound, reads no frame and makes none.

use std::fs;
use std::path::Path;

use polaroid_builtins::Note;
use polaroid_core::{Document, FrameId, Kernels, NodeId, Pointer, Stage, State, check};
use serde_json::{Value, json};

use crate::{Result, checked, node, registry, temporary};

/// Returns the stage, the place and the reason of the fault of a note's `args`, if it has one.
fn refused(args: Value) -> Option<(Stage, Option<Pointer>, String)> {
    registry()
        .read("note", &args, Path::new(""))
        .err()
        .map(|fault| (fault.stage, fault.at, fault.why))
}

#[test]
fn a_note_checks_sound_with_no_inputs_and_no_frames_and_is_written_back_as_it_was() -> Result {
    let typst = "= Wheel bearings\nThe *order* $k = f / f_r$.";
    let file = json!({
        "polars": polars::VERSION,
        "nodes": [
            { "id": "about", "block": "note", "args": { "typst": typst, "width": 320 },
              "ui": { "x": 40, "y": 40 } },
        ],
    });
    let text = format!("{file:#}\n");
    let path = temporary();
    fs::write(&path, &text)?;
    let document = Document::load(&path)?;
    let pipeline = check(
        &document,
        &registry(),
        &Kernels::default(),
        Some(Path::new("")),
    );
    assert_eq!(
        pipeline
            .faults()
            .next(),
        None
    );
    let about = pipeline
        .node(&NodeId::from("about"))
        .ok_or("no note")?;
    assert_eq!((about.inputs.len(), &about.state), (0, &State::Sound));
    document.save(&path)?;
    let saved = fs::read_to_string(&path)?;
    fs::remove_file(&path)?;
    assert_eq!(saved, text);
    Ok(())
}

#[test]
fn a_note_takes_any_text_since_the_core_does_not_compile_typst() {
    for typst in [
        "",
        "#nonsense(",
        "$ k = ",
        "*bold _and",
    ] {
        assert_eq!(refused(json!({ "typst": typst })), None, "{typst}");
    }
}

#[test]
fn a_note_refuses_a_width_out_of_160_to_960_at_width_and_takes_both_ends() {
    for width in [0, 100, 2000] {
        let why = format!("a width is from 160 to 960, and {width} is not");
        let fault = Some((Stage::Args, Some("/width".into()), why));
        assert_eq!(refused(json!({ "width": width })), fault);
    }
    assert_eq!(refused(json!({ "width": 160 })), None);
    assert_eq!(refused(json!({ "width": 960 })), None);
}

#[test]
fn a_note_with_nothing_given_has_an_empty_text_and_a_width_of_400() -> Result {
    let note: Note = serde_json::from_value(json!({}))?;
    assert_eq!((note.typst.as_str(), note.width), ("", 400.0));
    Ok(())
}

#[test]
fn a_pipeline_with_a_note_has_no_writer_and_no_frame_of_it() -> Result {
    let pipeline = checked(json!([
        node(
            "rows",
            "table",
            json!([]),
            json!({ "rows": { "n": [1, 2] } })
        ),
        node(
            "about",
            "note",
            json!([]),
            json!({ "typst": "Writes the rows." })
        ),
        node(
            "written",
            "write_csv",
            json!(["rows/frame"]),
            json!({ "path": "rows.csv" })
        ),
    ]))?;
    let writers: Vec<FrameId> = pipeline
        .writes()
        .map(|writing| writing.frame)
        .collect();
    assert_eq!(
        writers,
        [FrameId::new(
            "written".into(),
            "frame"
        )]
    );
    let frame = pipeline
        .columns(&FrameId::new("about".into(), "frame"))
        .map_err(|fault| fault.why);
    assert!(frame.is_err_and(|why| why == "`note` gives no output 'frame'"));
    Ok(())
}

#[test]
fn a_note_inside_a_group_is_a_node_of_the_group_like_any_other() -> Result {
    let file = json!({
        "polars": polars::VERSION,
        "nodes": [
            node("rows", "table", json!([]), json!({ "rows": { "n": [1, 2] } })),
            node("kept", "keep", json!(["rows/frame"]), json!({})),
        ],
        "keep": ["kept/frame"],
        "groups": { "keep": { "nodes": [
            node("rows", "input", json!([]), json!({})),
            node("about", "note", json!([]), json!({ "typst": "Keeps every row." })),
            node("frame", "output", json!(["rows/frame"]), json!({})),
        ] } },
    });
    let document: Document = serde_json::from_value(file)?;
    let pipeline = check(
        &document,
        &registry(),
        &Kernels::default(),
        Some(Path::new("")),
    );
    assert_eq!(
        pipeline
            .faults()
            .next(),
        None
    );
    let about = pipeline
        .node(&NodeId::from("kept/about"))
        .ok_or("no note")?;
    assert_eq!(
        (about.block.as_str(), &about.state),
        ("note", &State::Sound)
    );
    let kept = pipeline.columns(&FrameId::new("kept".into(), "frame"))?;
    assert_eq!(
        kept.iter_names()
            .collect::<Vec<_>>(),
        ["n"]
    );
    Ok(())
}

#[test]
fn a_note_must_be_enabled_since_it_has_no_input_to_hand_on() -> Result {
    let off = json!([{ "id": "about", "block": "note", "args": {}, "enabled": false }]);
    let faults: Vec<_> = checked(off)?
        .faults()
        .map(|fault| (fault.node.clone(), fault.stage, fault.why.clone()))
        .collect();
    let why = "`enabled`: `note` has no input to pass on".to_owned();
    assert_eq!(faults, [(Some("about".into()), Stage::Args, why)]);
    Ok(())
}
