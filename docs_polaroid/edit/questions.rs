//! What a window asks of the file: who names a name, the holes of a node, a free id or name.

use std::collections::HashMap;

use polaroid_core::Name;
use polaroid_edit::{Around, List, Place, Root, Spot, free_id, free_name, holes, users};
use serde_json::json;

use super::names::file;
use super::{Result, document, in_file, in_node};

/// Returns the place `at` in the node that stands at `node` of the group `group`.
pub(crate) fn in_group(
    group: &str,
    node: usize,
    at: &str,
) -> Place {
    let spot = Spot {
        list: List::Group(group.into()),
        at: node,
    };
    Place {
        root: Root::Node(spot),
        at: at.into(),
    }
}

#[test]
fn the_users_of_a_name_are_the_places_of_its_references_and_the_cards_of_a_group() -> Result {
    let file = document(file())?;
    let limits = [
        in_node(0, "/args/predicate/with/most/Literal"),
        in_node(1, "/with/n"),
        in_file("/values/copy"),
        in_file("/groups/trim/defaults/n"),
    ];
    assert_eq!(users(&file, &Name::from("limits")), limits);
    let clean = [
        in_node(0, "/args/predicate"),
        in_file("/expressions/wide"),
    ];
    assert_eq!(users(&file, &Name::from("clean")), clean);
    let trim = [
        in_node(1, "/block"),
        in_group("outer", 0, "/block"),
    ];
    assert_eq!(users(&file, &Name::from("trim")), trim);
    assert_eq!(users(&file, &Name::from("on")), []);
    Ok(())
}

#[test]
fn the_holes_of_a_node_are_named_in_the_order_they_first_stand_in_its_args_and_enabled() -> Result {
    let call = json!({ "$expr": "clean", "with": { "most": { "$arg": "y" } } });
    let args = json!({ "a": { "$arg": "x" }, "b": [call, { "$arg": "x" }] });
    let node = json!({ "id": "a", "block": "any", "args": args, "enabled": { "$arg": "on" } });
    let file = document(json!({ "nodes": [node] }))?;
    let spot = |at| Spot {
        list: List::File,
        at,
    };
    assert_eq!(holes(&file, &Around::default(), &spot(0)), ["x", "y", "on"]);
    assert_eq!(
        holes(&file, &Around::default(), &spot(1)),
        Vec::<String>::new()
    );
    Ok(())
}

#[test]
fn the_holes_of_a_card_of_a_group_are_those_of_its_group() -> Result {
    let limit = |id, hole| json!({ "id": id, "block": "limit", "args": { "n": { "$arg": hole } } });
    let card = |id, block| json!({ "id": id, "block": block });
    let mut switched = card("b", "kit.trim");
    switched["enabled"] = json!({ "$arg": "on" });
    let trim = json!({ "nodes": [limit("x", "n"), limit("y", "m"), limit("z", "n")] });
    let file = document(json!({
        "nodes": [card("a", "trim"), switched],
        "groups": { "trim": trim },
    }))?;
    let around = Around {
        groups: [(Name::from("kit.trim"), file.groups["trim"].clone())].into(),
        ..Around::default()
    };
    let spot = |at| Spot {
        list: List::File,
        at,
    };
    assert_eq!(holes(&file, &around, &spot(0)), ["n", "m"]);
    assert_eq!(holes(&file, &around, &spot(1)), ["on", "n", "m"]);
    Ok(())
}

#[test]
fn a_free_id_is_the_stem_with_the_first_number_no_node_of_the_list_has() -> Result {
    let node = |id| json!({ "id": id, "block": "limit" });
    let file = document(json!({
        "nodes": [node("limit_1"), node("limit_3")],
        "groups": { "trim": { "nodes": [node("limit_2")] } },
    }))?;
    assert_eq!(free_id(&file, &List::File, "limit").as_str(), "limit_2");
    assert_eq!(
        free_id(&file, &List::Group("trim".into()), "limit").as_str(),
        "limit_1"
    );
    assert_eq!(
        free_id(&file, &List::Group("fresh".into()), "limit").as_str(),
        "limit_1"
    );
    Ok(())
}

#[test]
fn a_free_name_is_the_stem_or_the_stem_numbered_from_two_that_nothing_has() -> Result {
    let file = document(file())?;
    let around = Around {
        blocks: HashMap::from([
            ("filter".to_owned(), Vec::new()),
            ("trim_2".to_owned(), Vec::new()),
        ]),
        groups: [(Name::from("kit.trim"), file.groups["outer"].clone())].into(),
    };
    assert_eq!(free_name(&file, &around, "group").as_str(), "group");
    assert_eq!(free_name(&file, &around, "limits").as_str(), "limits_2");
    // a block and a group of a plugin have their names too
    assert_eq!(free_name(&file, &around, "filter").as_str(), "filter_2");
    assert_eq!(free_name(&file, &around, "trim").as_str(), "trim_3");
    assert_eq!(free_name(&file, &around, "kit.trim").as_str(), "kit.trim_2");
    Ok(())
}
