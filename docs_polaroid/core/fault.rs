//! Faults: errors as data, and a panic caught as one.

use polaroid_core::{Fault, Pointer, Refusal, Stage, caught};
use polars::prelude::{PolarsError, PolarsResult};
use serde_json::json;

use crate::texts;

/// Returns a fault with every field set.
fn full() -> Fault {
    Fault {
        node: Some("left/keep".into()),
        at: Some("/n".into()),
        row: Some(3),
        stage: Stage::Run,
        why: "refused".to_owned(),
    }
}

#[test]
fn a_refusal_is_about_one_arg_or_about_none() {
    let at = Refusal {
        at: Some("/columns/0".into()),
        row: None,
        why: "no such column".to_owned(),
    };
    assert_eq!(Refusal::at("/columns/0", "no such column"), at);
    let none = Refusal { at: None, ..at };
    assert_eq!(Refusal::of("no such column"), none);
}

#[test]
fn a_polars_error_becomes_a_refusal_with_its_message() {
    let polars = Refusal::from(PolarsError::ComputeError("the plan fails".into()));
    assert_eq!((polars.at, polars.row), (None, None));
    assert!(
        polars
            .why
            .contains("the plan fails"),
        "{}",
        polars.why
    );
}

#[test]
fn a_fault_of_polars_is_the_first_paragraph_of_its_message() {
    let error = PolarsError::ComputeError("too many fields\n\nConsider setting 'x=true'.".into());
    assert_eq!(Refusal::from(error).why, "too many fields");
}

#[test]
fn a_refusal_becomes_a_fault_of_its_stage_and_keeps_its_arg_and_row() {
    let refusal = Refusal {
        at: Some("/n".into()),
        row: Some(3),
        why: "refused".to_owned(),
    };
    let fault = Fault {
        node: None,
        ..full()
    };
    assert_eq!(Fault::refused(Stage::Run, refusal), fault);
}

#[test]
fn a_fault_prints_its_node_arg_and_row_then_its_reason() {
    assert_eq!(full().to_string(), "left/keep, at /n, row 3: refused");
    let no_row = Fault {
        row: None,
        ..full()
    };
    assert_eq!(no_row.to_string(), "left/keep, at /n: refused");
    // a fault about nothing prints just its reason
    assert_eq!(Fault::new(Stage::File, "refused").to_string(), "refused");
}

#[test]
fn a_fault_is_written_as_json_and_read_back_unchanged() {
    let written =
        json!({ "node": "left/keep", "at": "/n", "row": 3, "stage": "Run", "why": "refused" });
    assert_eq!(serde_json::to_value(full()).ok(), Some(written.clone()));
    assert_eq!(serde_json::from_value(written).ok(), Some(full()));
}

#[test]
fn a_pointer_returns_its_keys_unescaped() {
    let pointer = Pointer::from("/predicates/0/per~1kg/a~0b");
    let keys: Vec<String> = pointer
        .keys()
        .collect();
    assert_eq!(
        keys,
        [
            "predicates",
            "0",
            "per/kg",
            "a~b"
        ]
    );
    // the empty pointer, for the whole args, has no keys
    assert_eq!(
        Pointer::from("")
            .keys()
            .count(),
        0
    );
}

#[test]
fn a_key_added_to_a_pointer_is_escaped_and_read_back_unchanged() {
    let pointer = Pointer::from("/predicates")
        .join("per/kg")
        .join("a~b");
    assert_eq!(pointer.as_str(), "/predicates/per~1kg/a~0b");
    for key in texts() {
        let keys: Vec<String> = Pointer::from("/rows")
            .join(&key)
            .keys()
            .collect();
        assert_eq!(keys, ["rows", key.as_str()]);
    }
}

#[test]
fn a_panic_is_caught_as_a_fault_that_names_no_node() {
    assert_eq!(caught(|| 2 + 2), Ok(4));
    let panic = |why: &str| Err(Fault::new(Stage::Panic, why));
    assert_eq!(
        caught(|| -> i32 { panic!("the cell broke") }),
        panic("the cell broke")
    );
    assert_eq!(caught(|| -> i32 { panic!("row {}", 7) }), panic("row 7"));
    assert_eq!(
        caught(|| -> i32 { std::panic::panic_any(7) }),
        panic("a panic with no message")
    );
}

#[test]
fn the_panic_of_an_unwrap_in_polars_is_the_sentence_of_its_error() {
    let failed = || -> PolarsResult<()> {
        Err(PolarsError::SchemaMismatch(
            "expected `Enum`, got \"text\"\n\nits plan".into(),
        ))
    };
    let why = caught(|| failed().unwrap())
        .err()
        .map(|fault| fault.why);
    assert_eq!(why.as_deref(), Some("expected `Enum`, got \"text\""));
}
