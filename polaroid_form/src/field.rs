//! A form as data: its lines, the control of each, and how its value stands.

use std::sync::Arc;

use polaroid_core::Pointer;
use serde::Deserialize;
use serde_json::{Number as Json, Value};

use crate::number::Number;

/// One line of a form.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    /// Where its value is, under the form's root.
    pub at: Pointer,
    /// The schema's `title`, else the key.
    pub label: String,
    /// The schema's `description`: the doc comment of the block's field.
    pub help: Option<String>,
    pub control: Control,
    pub stands: Stands,
    /// The default it is a part of, where that is left out and only written whole: the place of
    /// that default, and the default.
    pub whole: Option<(Pointer, Value)>,
    /// Whether the place may hold null, so that a cross clears it while it shows something.
    pub may_be_null: bool,
    /// The least a list, a tuple or an object holds, while the place holds nothing.
    pub start: Value,
    /// Whether the place takes an expression, by its schema.
    pub is_expr: bool,
    /// Whether the place takes anything, as its schema says nothing of what it holds.
    pub is_any: bool,
    pub look: Look,
}

/// Where a field stands in its form, as its schema marks it under `x-form`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Look {
    /// Whether it stays on a card whose form is folded.
    #[serde(rename = "pinned")]
    pub is_pinned: bool,
    /// The word its group stands under and folds under.
    pub group: Option<String>,
    /// Whether it stands on the line of the field before it.
    #[serde(rename = "beside")]
    pub is_beside: bool,
    /// How many parts of its line it is wide.
    pub span: Option<u32>,
    /// A line of fine print under it.
    pub note: Option<String>,
}

/// How the value of a field stands in the file.
#[derive(Clone, Debug, PartialEq)]
pub enum Stands {
    Given,
    /// Left out; the schema's default is shown in its place.
    Default(Value),
    /// Left out, though the schema requires it and gives no default.
    Missing,
    Null,
}

/// What is drawn for a field. A control with fields of its own has them after it in the form.
#[derive(Clone, Debug, PartialEq)]
pub enum Control {
    Text(Format),
    Number(Number),
    Flag,
    /// One of a few values, each with the label and the help its schema gives it.
    Choice(Vec<Choice>),
    /// Several of a few values, in a list.
    Ticks(Vec<Choice>),
    /// A tagged enum: the variant picked decides which fields follow.
    Variant(Vec<Choice>),
    Object,
    /// A list, with the value that `+` adds.
    List(Value),
    Tuple,
    /// Two numbers on one slider: its track, and the numbers it stops at where only some may be.
    Pair(Number, Vec<Json>),
    /// A map, with the value a new key gets.
    Map(Value),
    /// A map with a line for each of these keys, held or not, and no `+`.
    Keyed(Vec<String>),
    /// Nothing to offer until the field at this pointer holds a column.
    Waits(Pointer),
    /// Polars' expression, drawn as a chain.
    Expression,
    /// A reference: a named expression or value, a hole, a call, a kernel's call.
    Name,
    /// Rows of the same keys and plain cells, under any JSON: a grid of these columns.
    Grid(Vec<String>),
    /// Any of several kinds: those offered, and the one held with the control of what it holds.
    Kind(Arc<[Choice]>, Option<(usize, Box<Control>)>),
    /// A schema the walk does not understand: the JSON as text.
    Json,
}

impl Control {
    /// Returns the control of what the place holds: itself, or that of the kind it holds.
    pub fn held(&self) -> &Control {
        match self {
            Control::Kind(_, Some((_, held))) => held.held(),
            control => control,
        }
    }
}

/// What a string is for, by the `format` of its schema.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Format {
    #[default]
    Line,
    Lines,
    Path,
    Directory,
    Color,
}

impl Format {
    /// Returns what the `format` of `schema` says a string is for; a line where it says nothing.
    pub(crate) fn of(schema: &Value) -> Format {
        match schema["format"].as_str() {
            Some("lines") => Format::Lines,
            Some("path") => Format::Path,
            Some("directory") => Format::Directory,
            Some("color") => Format::Color,
            _ => Format::Line,
        }
    }
}

/// One choice of a pick: the value it writes, and how it is offered.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub value: Value,
    pub label: String,
    pub help: Option<String>,
    /// Whether it is offered greyed: a column of another kind, or one another field holds.
    pub is_greyed: bool,
}
