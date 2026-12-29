//! What a block's schema marks under `x-form`.

use serde::Deserialize;
use serde_json::Value;

use crate::field::Look;
use crate::schema::keyword;

/// The marks of a field under `x-form`; a mark the walk does not know is passed over.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(crate) struct Hint {
    /// The parts of it that its block takes no value for.
    pub(crate) refused: Vec<String>,
    #[serde(flatten)]
    pub(crate) look: Look,
}

impl Hint {
    /// Returns the marks of `schema`, or none where they do not read.
    pub(crate) fn of(
        defs: &Value,
        schema: &Value,
    ) -> Hint {
        keyword(defs, schema, "x-form")
            .and_then(|marks| Hint::deserialize(marks).ok())
            .unwrap_or_default()
    }
}
