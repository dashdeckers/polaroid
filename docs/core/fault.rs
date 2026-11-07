//! Faults: what went wrong, as data, and a panic caught as one.

use polaroid_core::{Fault, Pointer, Refusal, Stage, caught};
use polars::prelude::PolarsError;
use serde_json::json;

use crate::texts;

/// A fault about every thing a fault can be about.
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
fn a_polars_error_is_a_refusal_about_no_one_arg_with_polars_message() {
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
fn a_refusal_becomes_a_fault_of_its_stage_that_keeps_its_arg_and_row() {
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
fn a_fault_prints_its_node_arg_and_row_before_its_reason_and_not_its_stage() {
    assert_eq!(full().to_string(), "left/keep, at /n, row 3: refused");
    let no_row = Fault {
        row: None,
        ..full()
    };
    assert_eq!(no_row.to_string(), "left/keep, at /n: refused");
    // a fault about nothing prints its reason alone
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
fn a_pointer_gives_each_key_unescaped() {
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
    // the args as a whole step through no key
    assert_eq!(
        Pointer::from("")
            .keys()
            .count(),
        0
    );
}

#[test]
fn a_key_joined_to_a_pointer_is_escaped_and_given_back_unchanged() {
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
