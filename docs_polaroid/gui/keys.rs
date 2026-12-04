//! The keys of cards.

use polaroid_core::Name;
use polaroid_edit::List;
use polaroid_gui::Keys;
use serde_json::json;

use crate::{Result, document, limit, rows};

#[test]
fn every_node_has_a_key_of_its_own_in_the_file_and_in_each_group() -> Result {
    let inside = json!({ "nodes": [rows("a", json!({})), rows("b", json!({}))] });
    let document = document(json!({
        "nodes": [rows("a", json!({})), limit("b", json!("a/frame"), json!({}))],
        "groups": { "inside": inside },
    }))?;
    let keys = Keys::new(&document);
    let group = List::Group(Name::from("inside"));
    let all: Vec<_> = [List::File, group.clone()]
        .iter()
        .flat_map(|list| keys.of(list))
        .collect();
    let mut different = all.clone();
    different.dedup();
    assert_eq!((all.len(), different.len()), (4, 4));

    assert_eq!(
        keys.of(&group)
            .len(),
        2
    );
    assert!(
        keys.of(&List::Library(Name::from("inside")))
            .is_empty()
    );
    Ok(())
}
