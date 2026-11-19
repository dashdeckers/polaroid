//! The methods that answer with booleans, powers, bits and angles.

use polars::prelude::*;
use polars_plan::dsl::functions as dsl;

use crate::methods::derive::Payload::Fields;
use crate::methods::derive::{Namespace, Row};

/// Returns the rows of `Boolean`, `Pow`, `Bitwise` and `Trigonometry`.
#[rustfmt::skip]
pub(super) fn rows() -> Vec<Row> {
    let boolean = Namespace { name: "", at: "/Function/function/Boolean" };
    let pow = Namespace { name: "", at: "/Function/function/Pow" };
    let bitwise = Namespace { name: "", at: "/Function/function/Bitwise" };
    let trigonometry = Namespace { name: "", at: "/Function/function/Trigonometry" };

    vec![
        boolean.method("all",               [],                             Fields, |s, []| s.all(true)),
        boolean.method("all_horizontal",    ["*exprs"],                     Fields, |_, [exprs]| dsl::all_horizontal([exprs])),
        boolean.method("any",               [],                             Fields, |s, []| s.any(true)),
        boolean.method("any_horizontal",    ["*exprs"],                     Fields, |_, [exprs]| dsl::any_horizontal([exprs])),
        boolean.method("has_nulls",         [],                             Fields, |s, []| s.has_nulls()),
        boolean.method("is_between",        ["lower_bound", "upper_bound"], Fields,
            |s, [lower_bound, upper_bound]| s.is_between(lower_bound, upper_bound, ClosedInterval::Both)),
        boolean.method("is_close",          ["other"],                      Fields, |s, [other]| s.is_close(other, 0.0, 1e-9, false)),
        boolean.method("is_duplicated",     [],                             Fields, |s, []| s.is_duplicated()),
        boolean.method("is_empty",          [],                             Fields, |s, []| s.is_empty(false)),
        boolean.method("is_finite",         [],                             Fields, |s, []| s.is_finite()),
        boolean.method("is_first_distinct", [],                             Fields, |s, []| s.is_first_distinct()),
        boolean.method("is_in",             ["other"],                      Fields, |s, [other]| s.is_in(other, false)),
        boolean.method("is_infinite",       [],                             Fields, |s, []| s.is_infinite()),
        boolean.method("is_last_distinct",  [],                             Fields, |s, []| s.is_last_distinct()),
        boolean.method("is_nan",            [],                             Fields, |s, []| s.is_nan()),
        boolean.method("is_not_nan",        [],                             Fields, |s, []| s.is_not_nan()),
        boolean.method("is_not_null",       [],                             Fields, |s, []| s.is_not_null()),
        boolean.method("is_null",           [],                             Fields, |s, []| s.is_null()),
        boolean.method("is_sorted",         [],                             Fields, |s, []| s.is_sorted(Some(false), Some(false))),
        boolean.method("is_unique",         [],                             Fields, |s, []| s.is_unique()),
        boolean.method("not_",              [],                             Fields, |s, []| s.not()),

        pow.method("cbrt", [],           Fields, |s, []| s.cbrt()),
        pow.method("pow",  ["exponent"], Fields, |s, [exponent]| s.pow(exponent)),
        pow.method("sqrt", [],           Fields, |s, []| s.sqrt()),

        bitwise.method("bitwise_and",            [], Fields, |s, []| s.bitwise_and()),
        bitwise.method("bitwise_count_ones",     [], Fields, |s, []| s.bitwise_count_ones()),
        bitwise.method("bitwise_count_zeros",    [], Fields, |s, []| s.bitwise_count_zeros()),
        bitwise.method("bitwise_leading_ones",   [], Fields, |s, []| s.bitwise_leading_ones()),
        bitwise.method("bitwise_leading_zeros",  [], Fields, |s, []| s.bitwise_leading_zeros()),
        bitwise.method("bitwise_or",             [], Fields, |s, []| s.bitwise_or()),
        bitwise.method("bitwise_trailing_ones",  [], Fields, |s, []| s.bitwise_trailing_ones()),
        bitwise.method("bitwise_trailing_zeros", [], Fields, |s, []| s.bitwise_trailing_zeros()),
        bitwise.method("bitwise_xor",            [], Fields, |s, []| s.bitwise_xor()),

        trigonometry.method("arccos",  [], Fields, |s, []| s.arccos()),
        trigonometry.method("arccosh", [], Fields, |s, []| s.arccosh()),
        trigonometry.method("arcsin",  [], Fields, |s, []| s.arcsin()),
        trigonometry.method("arcsinh", [], Fields, |s, []| s.arcsinh()),
        trigonometry.method("arctan",  [], Fields, |s, []| s.arctan()),
        trigonometry.method("arctanh", [], Fields, |s, []| s.arctanh()),
        trigonometry.method("cos",     [], Fields, |s, []| s.cos()),
        trigonometry.method("cosh",    [], Fields, |s, []| s.cosh()),
        trigonometry.method("cot",     [], Fields, |s, []| s.cot()),
        trigonometry.method("degrees", [], Fields, |s, []| s.degrees()),
        trigonometry.method("radians", [], Fields, |s, []| s.radians()),
        trigonometry.method("sin",     [], Fields, |s, []| s.sin()),
        trigonometry.method("sinh",    [], Fields, |s, []| s.sinh()),
        trigonometry.method("tan",     [], Fields, |s, []| s.tan()),
        trigonometry.method("tanh",    [], Fields, |s, []| s.tanh()),
    ]
}
