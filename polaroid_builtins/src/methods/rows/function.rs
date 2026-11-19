//! The methods of a function in no namespace: so far the random picks and `replace_strict`.

use polars::prelude::*;

use crate::methods::derive::Payload::{Except, Fields};
use crate::methods::derive::{Namespace, Row};

/// Returns the rows of the functions in no namespace.
#[rustfmt::skip]
pub(super) fn rows() -> Vec<Row> {
    let function = Namespace { name: "", at: "/Function/function" };
    let random = Namespace { name: "", at: "/Function/function/Random/method" };

    vec![
        function.method("replace_strict", ["old", "new", "?default"], Fields,
            |s, [old, new, default]| s.replace_strict(old, new, Some(default), None::<DataType>)),

        random.method("sample_frac", ["frac"], Except(&["is_fraction"]), |s, [frac]| s.sample_frac(frac, false, None, None))
            .beside(&["seed"]),
        random.method("sample_n",    ["n"],    Except(&["is_fraction"]), |s, [n]| s.sample_n(n, false, None, None))
            .beside(&["seed"]),
        random.method("shuffle",     [],       Fields,                   |s, []| s.shuffle(None))
            .beside(&["seed"]),
    ]
}
