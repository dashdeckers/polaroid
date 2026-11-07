//! Ids: what names a node, a frame, and an expression, a value or a group.

use polaroid_core::{FrameId, Name, NodeId};
use serde_json::json;

use crate::texts;

/// Every id a list may hold: not empty, and without a `/`.
fn ids() -> impl Iterator<Item = NodeId> {
    texts()
        .filter(|text| !text.is_empty() && !text.contains('/'))
        .map(|text| NodeId::from(text.as_str()))
}

/// The frame a file's text reads as, or why it is refused.
fn read(written: &str) -> Result<FrameId, String> {
    serde_json::from_value(json!(written)).map_err(|e| e.to_string())
}

#[test]
fn the_node_under_a_use_is_named_by_the_path_of_both() {
    let path = NodeId::from("left").join(&"keep".into());
    assert_eq!(path.as_str(), "left/keep");
    // a use inside a use is a path of three
    for id in ids() {
        let under = format!("left/keep/{id}");
        assert_eq!(
            path.join(&id)
                .as_str(),
            under
        );
    }
}

#[test]
fn a_frame_is_split_at_its_last_slash_and_written_back_as_it_was() {
    assert_eq!(
        read("left/keep/frame"),
        Ok(FrameId::new("left/keep".into(), "frame"))
    );
    for (node, output) in texts().zip(ids()) {
        let written = format!("{node}/{output}");
        let frame = FrameId::new(node.as_str().into(), output.as_str());
        assert_eq!(read(&written), Ok(frame.clone()));
        assert_eq!(serde_json::to_value(frame).ok(), Some(json!(written)));
    }
}

#[test]
fn a_frame_without_a_slash_is_refused() {
    for written in texts().filter(|text| !text.contains('/')) {
        let why = format!("a frame is written `node/output`, not `{written}`");
        assert_eq!(read(&written), Err(why));
    }
}

#[test]
fn an_id_is_refused_when_it_is_empty_holds_a_slash_or_is_taken_in_its_list() {
    let refused = |ids: &[&str]| {
        let ids: Vec<NodeId> = ids
            .iter()
            .map(|&id| id.into())
            .collect();
        NodeId::refused(&ids)
    };
    assert_eq!(
        refused(&["a", ""]),
        Some("a node has an empty id".to_owned())
    );
    assert_eq!(
        refused(&["a", "x/1"]),
        Some("the id `x/1` holds a `/`".to_owned())
    );
    assert_eq!(
        refused(&["a", "b", "a"]),
        Some("two nodes have the id `a`".to_owned())
    );
    // the first id that is refused is the one named
    assert_eq!(
        refused(&["a", "a", ""]),
        Some("two nodes have the id `a`".to_owned())
    );
    for id in ids() {
        let why = format!("two nodes have the id `{id}`");
        assert_eq!(refused(&[id.as_str(), id.as_str()]), Some(why));
    }
}

#[test]
fn ids_that_differ_and_are_neither_empty_nor_hold_a_slash_stand_together() {
    let ids: Vec<NodeId> = ids().collect();
    assert_eq!(NodeId::refused(&ids), None);
    assert_eq!(NodeId::refused(&[]), None);
}

#[test]
fn a_name_is_refused_when_it_is_empty_or_taken_and_may_hold_a_slash() {
    let refused = |names: &[&str]| {
        let names: Vec<Name> = names
            .iter()
            .map(|&name| name.into())
            .collect();
        Name::refused(&names)
    };
    assert_eq!(
        refused(&["is_long", ""]),
        Some("a name is empty".to_owned())
    );
    let why = "two things are called `is_long`".to_owned();
    assert_eq!(refused(&["is_long", "keep", "is_long"]), Some(why));
    assert_eq!(refused(&["per/kg", "a~b"]), None);
}

#[test]
fn ids_frames_and_names_are_written_as_plain_text() {
    let written = (
        NodeId::from("left/keep"),
        FrameId::new("left".into(), "frame"),
        Name::from("is_long"),
    );
    let text = json!([
        "left/keep",
        "left/frame",
        "is_long"
    ]);
    assert_eq!(serde_json::to_value(&written).ok(), Some(text.clone()));
    assert_eq!(serde_json::from_value(text).ok(), Some(written));
}
