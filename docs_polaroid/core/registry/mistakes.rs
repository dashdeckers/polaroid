//! A block registered wrongly: a mistake in the program, which panics with its reason.

use std::panic::{AssertUnwindSafe, catch_unwind};

use polaroid_core::registry::{Entry, block};
use polaroid_core::{Block, Input, Refusal, Registry};
use polars::prelude::LazyFrame;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::blocks::{Filter, Rows};

/// Gives one output whose name has a `/`.
#[derive(Deserialize, JsonSchema)]
struct Slashed {}

/// Reads two inputs of one name.
#[derive(Deserialize, JsonSchema)]
struct Twice {}

/// Gives two outputs of one name.
#[derive(Deserialize, JsonSchema)]
struct Doubled {}

/// Reads one input with no name.
#[derive(Deserialize, JsonSchema)]
struct Blank {}

impl Block for Slashed {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 1] = ["a/b"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame])
    }
}

impl Block<2, 1> for Twice {
    const INPUTS: [&'static str; 2] = ["frame", "frame"];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input, _]: [Input; 2],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame])
    }
}

impl Block<1, 2> for Doubled {
    const INPUTS: [&'static str; 1] = ["frame"];
    const OUTPUTS: [&'static str; 2] = ["frame", "frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 2], Refusal> {
        Ok([
            input.frame.clone(),
            input.frame,
        ])
    }
}

impl Block for Blank {
    const INPUTS: [&'static str; 1] = [""];
    const OUTPUTS: [&'static str; 1] = ["frame"];

    fn plan(
        &self,
        [input]: [Input; 1],
    ) -> Result<[LazyFrame; 1], Refusal> {
        Ok([input.frame])
    }
}

/// Returns the reason that registering `entries` panics with.
pub fn stops<const K: usize>(entries: impl FnOnce() -> [Entry; K]) -> String {
    let panic = catch_unwind(AssertUnwindSafe(|| Registry::new(entries()))).err();
    panic
        .and_then(|panic| {
            panic
                .downcast_ref::<String>()
                .cloned()
        })
        .unwrap_or_default()
}

#[test]
fn a_block_registered_wrongly_panics_with_the_reason() {
    let cases = [
        (
            stops(|| {
                [
                    block::<Rows, _, _>("rows"),
                    block::<Rows, _, _>("rows"),
                ]
            }),
            "block `rows`: the name is taken",
        ),
        (
            stops(|| [block::<Filter, _, _>("input")]),
            "block `input`: the name is taken",
        ),
        (
            stops(|| {
                [block::<Filter, _, _>(
                    "output",
                )]
            }),
            "block `output`: the name is taken",
        ),
        (
            stops(|| [block::<Filter, _, _>("a/b")]),
            "block `a/b`: its name has a `/`",
        ),
        (
            stops(|| [block::<Filter, _, _>("a.b")]),
            "block `a.b`: its name has a `.`, which only a group of a plugin has",
        ),
        (
            stops(|| [block::<Slashed, _, _>("x")]),
            "block `x`: the output `a/b` has a `/`",
        ),
        (
            stops(|| [block::<Twice, _, _>("x")]),
            "block `x`: two of its inputs are called `frame`",
        ),
        (
            stops(|| [block::<Doubled, _, _>("x")]),
            "block `x`: two of its outputs are called `frame`",
        ),
        (
            stops(|| [block::<Blank, _, _>("x")]),
            "block `x`: one of its inputs has no name",
        ),
    ];
    for (why, expected) in cases {
        assert_eq!(why, expected);
    }
}
