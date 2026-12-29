//! The walk: the fields of a form, from a schema and the value under it.

use polaroid_core::Pointer;
use polaroid_core::schema::{is_expr, step, takes_null};
use serde_json::Value;

mod hinted;

use crate::control::control;
use crate::field::{Control, Field, Stands};
use crate::hint::{Facts, Hint};
use crate::kind::says_nothing;
use crate::schema::{blank, drawn, keyword};

/// The form walked, what it is told about data, and the fields found so far.
struct Walk<'a> {
    defs: &'a Value,
    schema: &'a Value,
    value: &'a Value,
    facts: &'a Facts,
    found: Vec<Field>,
}

/// A place the walk is at: its schema, and the value there, if any.
struct At<'a> {
    schema: &'a Value,
    value: Option<&'a Value>,
    is_required: bool,
    /// Whether what it stands in is written in the file, and not shown for a default.
    is_in_file: bool,
    /// The default it is a part of and is written with, and where that lies.
    whole: Option<(Pointer, Value)>,
}

/// Returns the fields of a form: what to draw for `value` under `schema`, the value itself first.
pub fn fields(
    defs: &Value,
    schema: &Value,
    value: &Value,
    facts: &Facts,
) -> Vec<Field> {
    let mut walk = Walk {
        defs,
        schema,
        value,
        facts,
        found: Vec::new(),
    };
    let root = At {
        schema,
        value: Some(value),
        is_required: true,
        is_in_file: true,
        whole: None,
    };
    walk.field(&root, &"".into(), "");
    walk.found
}

impl Walk<'_> {
    /// Adds the field of `place`, whose value is at `at` under `key`, then the fields of its parts.
    fn field(
        &mut self,
        place: &At,
        at: &Pointer,
        key: &str,
    ) {
        let defs = self.defs;
        let default = keyword(defs, place.schema, "default");
        let held = place
            .value
            .or(default)
            .unwrap_or(&Value::Null);
        let (control, schema) = control(defs, place.schema, held);
        let hint = Hint::of(defs, place.schema);
        let control = self.hinted(control, schema, &hint, at);
        let may_be_null = takes_null(defs, place.schema);
        let is_given = place.is_in_file
            && place
                .value
                .is_some();
        // an object left out is drawn open only where the file wrote what it stands in
        let is_left_open = place.is_in_file && !is_given && !may_be_null;
        let is_object = control.held() == &Control::Object;
        let is_shut = is_object && !held.is_object() && !is_left_open;
        let parts = match is_shut {
            true => Vec::new(),
            false => keys(control.held(), schema, held),
        };
        let start = match control.held() {
            Control::List(_) | Control::Tuple | Control::Object if held.is_null() => {
                blank(defs, schema, &mut Vec::new())
            }
            _ => Value::Null,
        };
        let text = |keyword: Option<&Value>| {
            keyword
                .and_then(Value::as_str)
                .map(str::to_owned)
        };
        self.found
            .push(Field {
                at: at.clone(),
                label: text(keyword(defs, place.schema, "title")).unwrap_or_else(|| key.to_owned()),
                help: text(keyword(defs, place.schema, "description")),
                control,
                stands: place.stands(default),
                whole: place.whole.clone(),
                may_be_null,
                start,
                is_expr: is_expr(defs, place.schema),
                is_any: says_nothing(drawn(defs, place.schema)),
                look: hint.look,
            });
        for key in parts {
            let Some(part) = step(defs, schema, &key) else {
                continue;
            };
            // a field of an object that has a default of its own is left out by itself
            let is_apart = is_object && keyword(defs, part, "default").is_some();
            let inner = At {
                schema: part,
                value: match held {
                    Value::Array(items) => key
                        .parse()
                        .ok()
                        .and_then(|row: usize| items.get(row)),
                    held => held.get(&key),
                },
                is_required: schema["required"]
                    .as_array()
                    .is_some_and(|required| required.contains(&key.as_str().into())),
                is_in_file: is_given,
                whole: match &place.whole {
                    None if is_given || is_apart || held.is_null() => None,
                    None => Some((at.clone(), held.clone())),
                    whole => whole.clone(),
                },
            };
            // a part that is refused is drawn only to be taken out
            let is_held = inner.is_in_file
                && inner
                    .value
                    .is_some_and(|value| !value.is_null());
            if hint
                .refused
                .contains(&key)
                && !is_held
            {
                continue;
            }
            self.field(&inner, &at.join(&key), &key);
        }
    }
}

impl At<'_> {
    /// Returns how the value stands, `default` being what its schema gives the place left out.
    fn stands(
        &self,
        default: Option<&Value>,
    ) -> Stands {
        match (self.value, default) {
            (Some(shown), _) if !self.is_in_file => Stands::Default(shown.clone()),
            (Some(Value::Null), _) => Stands::Null,
            (Some(_), _) => Stands::Given,
            (None, None) if self.is_required => Stands::Missing,
            (None, default) => Stands::Default(
                default
                    .cloned()
                    .unwrap_or_default(),
            ),
        }
    }
}

/// Returns the key of each part drawn under a control: those an object's schema has, else its own.
fn keys(
    control: &Control,
    schema: &Value,
    held: &Value,
) -> Vec<String> {
    match (control, held) {
        (Control::Object, _) => schema["properties"]
            .as_object()
            .into_iter()
            .flat_map(|properties| {
                properties
                    .keys()
                    .cloned()
            })
            .collect(),
        (Control::Keyed(columns), _) => {
            let held = held
                .as_object()
                .into_iter()
                .flat_map(|entries| entries.keys());
            columns
                .iter()
                .chain(held.filter(|key| !columns.contains(key)))
                .cloned()
                .collect()
        }
        (Control::Variant(_), Value::Object(tagged)) => tagged
            .keys()
            .take(1)
            .cloned()
            .collect(),
        (Control::Map(_), Value::Object(entries)) => entries
            .keys()
            .cloned()
            .collect(),
        (Control::List(_) | Control::Tuple, Value::Array(items)) => (0..items.len())
            .map(|row| row.to_string())
            .collect(),
        _ => Vec::new(),
    }
}
