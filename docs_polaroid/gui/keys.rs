//! The keys of cards.

use polaroid_core::Name;
use polaroid_edit::{Around, Edit, List, apply};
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

#[test]
fn through_an_edit_a_node_that_stays_keeps_its_key_and_a_new_one_gets_a_key_never_used() -> Result {
    let document = document(json!({ "nodes": [
        rows("a", json!({})), rows("b", json!({})), rows("c", json!({})),
    ] }))?;
    let mut keys = Keys::new(&document);
    let before = keys
        .of(&List::File)
        .to_vec();
    let around = Around::default();

    let removed = apply(&document, &around, &Edit::Remove(List::File, vec![1]))?;
    keys.follow(&removed.came);
    assert_eq!(keys.of(&List::File), [before[0], before[2]]);

    let node = serde_json::from_value(rows("d", json!({})))?;
    let added = apply(
        &removed.document,
        &around,
        &Edit::Add(List::File, vec![node]),
    )?;
    keys.follow(&added.came);
    let after = keys.of(&List::File);
    assert_eq!(after[..2], [before[0], before[2]]);
    assert!(!before.contains(&after[2]));
    Ok(())
}
