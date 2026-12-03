//! The worker's tests: each one pins a rule of the handbook, and its name says the rule.

mod wire;

use std::error::Error;
use std::sync::Arc;

use polaroid_core::Document;
use polars::VERSION;
use serde_json::{Value, json};

/// The result of a test: any error fails it.
type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;

/// Returns the document of `fields`, for this version of Polars, as a question holds it.
fn document(mut fields: Value) -> Result<Arc<Document>> {
    fields
        .as_object_mut()
        .ok_or("a file is an object")?
        .insert("polars".to_owned(), json!(VERSION));
    Ok(Arc::new(serde_json::from_value(fields)?))
}
