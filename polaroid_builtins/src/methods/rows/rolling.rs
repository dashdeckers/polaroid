//! The methods of a rolling window, and the correlations.

use polars::prelude::*;

use crate::methods::derive::Payload::{Except, Fields, Named};
use crate::methods::derive::{Namespace, Row};

/// A window of rows to correlate over, as small as one can be.
const COV: RollingCovOptions = RollingCovOptions {
    window_size: 2,
    min_periods: 2,
    ddof: 1,
};

/// The ranks of a window as Python's `rolling_rank` takes them: ties by their average.
const RANK: Option<RollingFnParams> = Some(RollingFnParams::Rank {
    method: RollingRankMethod::Average,
    seed: None,
});

/// The kurtosis of a window as Python's: Fisher's, and biased.
const KURTOSIS: Option<RollingFnParams> = Some(RollingFnParams::Kurtosis {
    fisher: true,
    bias: true,
});

/// The skew of a window as Python's: biased.
const SKEW: Option<RollingFnParams> = Some(RollingFnParams::Skew { bias: true });

/// The variance and the deviation of a window as Python's: of `ddof` 1.
const VAR: Option<RollingFnParams> = Some(RollingFnParams::Var(RollingVarParams { ddof: 1 }));

/// Returns a window of rows whose value is null until it is full, as Python's is by default.
fn fixed(fn_params: Option<RollingFnParams>) -> RollingOptionsFixedWindow {
    let default = RollingOptionsFixedWindow::default();
    RollingOptionsFixedWindow {
        min_periods: default.window_size,
        fn_params,
        ..default
    }
}

/// Returns a window over a column of times, of a day as Python's examples have it.
fn window(fn_params: Option<RollingFnParams>) -> RollingOptionsDynamicWindow {
    RollingOptionsDynamicWindow {
        window_size: Duration::parse("1d"),
        min_periods: 1,
        closed_window: ClosedWindow::Right,
        fn_params,
    }
}

/// Returns the rows of `Correlation`, `RollingExpr` and `RollingExprBy`.
#[rustfmt::skip]
pub(super) fn rows() -> Vec<Row> {
    let correlation = Namespace { name: "", at: "/Function/function/Correlation/method" };
    let rolling = Namespace { name: "", at: "/Function/function/RollingExpr/function" };
    let rolling_by = Namespace { name: "", at: "/Function/function/RollingExprBy/function_by" };

    vec![
        correlation.method("corr",               ["a", "b"], Fields,                     |_, [a, b]| pearson_corr(a, b)),
        correlation.method("cov",                ["a", "b"], Named(&["ddof"]),           |_, [a, b]| cov(a, b, 1)),
        correlation.method("spearman_rank_corr", ["a", "b"], Named(&["propagate_nans"]), |_, [a, b]| spearman_rank_corr(a, b, false)),

        rolling.method("rolling_corr",     ["a", "b"], Except(&["is_corr"]), |_, [a, b]| rolling_corr(a, b, COV))
            .beside(&["options"]),
        rolling.method("rolling_cov",      ["a", "b"], Except(&["is_corr"]), |_, [a, b]| rolling_cov(a, b, COV))
            .beside(&["options"]),
        rolling.method("rolling_kurtosis", [],         Fields,               |s, []| s.rolling_kurtosis(fixed(KURTOSIS)))
            .beside(&["options"]),
        rolling.method("rolling_max",      [],         Fields,               |s, []| s.rolling_max(fixed(None)))
            .beside(&["options"]),
        rolling.method("rolling_mean",     [],         Fields,               |s, []| s.rolling_mean(fixed(None)))
            .beside(&["options"]),
        rolling.method("rolling_min",      [],         Fields,               |s, []| s.rolling_min(fixed(None)))
            .beside(&["options"]),
        rolling.method("rolling_quantile", [],         Fields,               |s, []| s.rolling_quantile(QuantileMethod::Nearest, 0.5, fixed(None)))
            .beside(&["options"]),
        rolling.method("rolling_rank",     [],         Fields,               |s, []| s.rolling_rank(fixed(RANK)))
            .beside(&["options"]),
        rolling.method("rolling_skew",     [],         Fields,               |s, []| s.rolling_skew(fixed(SKEW)))
            .beside(&["options"]),
        rolling.method("rolling_std",      [],         Fields,               |s, []| s.rolling_std(fixed(VAR)))
            .beside(&["options"]),
        rolling.method("rolling_sum",      [],         Fields,               |s, []| s.rolling_sum(fixed(None)))
            .beside(&["options"]),
        rolling.method("rolling_var",      [],         Fields,               |s, []| s.rolling_var(fixed(VAR)))
            .beside(&["options"]),

        rolling_by.method("rolling_max_by",      ["by"], Fields, |s, [by]| s.rolling_max_by(by, window(None)))
            .beside(&["options"]),
        rolling_by.method("rolling_mean_by",     ["by"], Fields, |s, [by]| s.rolling_mean_by(by, window(None)))
            .beside(&["options"]),
        rolling_by.method("rolling_min_by",      ["by"], Fields, |s, [by]| s.rolling_min_by(by, window(None)))
            .beside(&["options"]),
        rolling_by.method("rolling_quantile_by", ["by"], Fields, |s, [by]| s.rolling_quantile_by(by, QuantileMethod::Nearest, 0.5, window(None)))
            .beside(&["options"]),
        rolling_by.method("rolling_rank_by",     ["by"], Fields, |s, [by]| s.rolling_rank_by(by, window(RANK)))
            .beside(&["options"]),
        rolling_by.method("rolling_std_by",      ["by"], Fields, |s, [by]| s.rolling_std_by(by, window(VAR)))
            .beside(&["options"]),
        rolling_by.method("rolling_sum_by",      ["by"], Fields, |s, [by]| s.rolling_sum_by(by, RollingOptionsDynamicWindow { min_periods: 0, ..window(None) }))
            .beside(&["options"]),
        rolling_by.method("rolling_var_by",      ["by"], Fields, |s, [by]| s.rolling_var_by(by, window(VAR)))
            .beside(&["options"]),
    ]
}
