//! The row of a form a fault is said on.

use polaroid_form::{Facts, fields, nearest};
use serde_json::json;

#[test]
fn a_fault_is_said_at_its_place_else_at_the_nearest_place_drawn_above_it_else_at_the_top() {
    let schema = json!({ "type": "object", "properties": {
        "by": { "type": "array", "items": { "type": "object", "additionalProperties": true } },
        "byte": { "type": "integer" },
    } });
    let value = json!({ "by": [{ "a": 1 }, { "b": 2 }], "byte": 3 });
    let form = fields(&json!({}), &schema, &value, &Facts::default());
    let said = |at: &str| {
        form[nearest(&form, &at.into())]
            .at
            .as_str()
    };
    assert_eq!(said("/by/1"), "/by/1");
    // what an item holds is not drawn here, so a fault inside it is said on the item
    assert_eq!(said("/by/1/b/deep"), "/by/1");
    assert_eq!(said("/by/7"), "/by");
    assert_eq!(said("/byte"), "/byte");
    assert_eq!(said("/gone/0"), "");
    assert_eq!(said(""), "");
}
