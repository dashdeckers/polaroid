//! What `ui` keeps under the name of an expression, a value or a group.

use polaroid_core::Node;
use serde_json::Value;

/// Moves what `ui` keeps under the name `from` to `to`, or drops it where the name is gone.
pub(super) fn kept(
    ui: &mut Value,
    from: &str,
    to: Option<&str>,
) {
    for by_name in ["tags", "chips", "groups"] {
        rekeyed(ui.get_mut(by_name), from, to);
    }
    let groups = ui
        .get_mut("groups")
        .and_then(Value::as_object_mut)
        .into_iter()
        .flat_map(|groups| groups.values_mut());
    for group in groups {
        rekeyed(group.get_mut("chips"), from, to);
    }
    if let Some(unnamed) = ui
        .get_mut("unnamed")
        .and_then(Value::as_array_mut)
    {
        unnamed.retain(|name| name != from);
    }
}

/// Gives the entry `from` of the object `by_name` the key `to`, or takes it out with none.
fn rekeyed(
    by_name: Option<&mut Value>,
    from: &str,
    to: Option<&str>,
) {
    if let Some(Value::Object(by_name)) = by_name
        && let Some(kept) = by_name.shift_remove(from)
        && let Some(to) = to
    {
        by_name.insert(to.to_owned(), kept);
    }
}

/// Returns the least `ui.x` and the least `ui.y` of `nodes`, where any of them has a place.
pub(super) fn corner<'a>(nodes: impl IntoIterator<Item = &'a Node> + Clone) -> Option<(f64, f64)> {
    let least = |key: &str| {
        nodes
            .clone()
            .into_iter()
            .filter_map(|node| node.ui[key].as_f64())
            .min_by(f64::total_cmp)
    };
    least("x").zip(least("y"))
}
