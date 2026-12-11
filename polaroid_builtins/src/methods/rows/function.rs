//! The methods of `FunctionExpr` in no namespace, and the random picks.

use polars::prelude::*;
use polars::series::ops::NullBehavior;
use polars_plan::dsl::functions as dsl;
use polars_plan::plans::AExprSorted;

use crate::methods::derive::Payload::{Except, Fields, Named};
use crate::methods::derive::{Namespace, Row};

/// The options of `ewm_mean` and the others: an alpha of a half, as Python has no default decay,
/// and Python's defaults for the rest.
const EWM: EWMOptions = EWMOptions {
    alpha: 0.5,
    adjust: true,
    bias: false,
    min_periods: 1,
    ignore_nulls: false,
};

/// Returns the rows of `FunctionExpr` in no namespace; `repeat` is built whole, as it aliases.
#[rustfmt::skip]
pub(super) fn rows() -> Vec<Row> {
    let function = Namespace { name: "", at: "/Function/function" };
    let random = Namespace { name: "", at: "/Function/function/Random/method" };

    vec![
        function.method("abs",                     [],                             Fields,                          |s, []| s.abs()),
        function.method("append",                  ["other"],                      Fields,                          |s, [other]| s.append(other, true)),
        function.method("approx_n_unique",         [],                             Fields,                          |s, []| s.approx_n_unique()),
        function.method("arctan2",                 ["y", "x"],                     Fields,                          |_, [y, x]| y.arctan2(x)),
        function.method("arg_max",                 [],                             Fields,                          |s, []| s.arg_max()),
        function.method("arg_min",                 [],                             Fields,                          |s, []| s.arg_min()),
        function.method("arg_sort",                [],                             Fields,                          |s, []| s.arg_sort(false, false)),
        function.method("arg_unique",              [],                             Fields,                          |s, []| s.arg_unique()),
        function.method("arg_where",               ["condition"],                  Fields,                          |_, [condition]| arg_where(condition)),
        function.method("as_list",                 ["*exprs"],                     Fields,                          |_, [exprs]| as_list([exprs])),
        function.method("bottom_k",                ["k"],                          Except(&["descending"]),         |s, [k]| s.bottom_k(k))
            .with_default(&["k"], lit(5)),
        function.method("bottom_k_by",             ["by", "k"],                    Except(&["descending"]),
            |s, [by, k]| s.bottom_k_by(k, [by], vec![false]))
            .with_default(&["k"], lit(5)),
        function.method("ceil",                    [],                             Fields,                          |s, []| s.ceil()),
        function.method("clip",                    ["lower_bound", "upper_bound"], Except(&["has_min", "has_max"]),
            |s, [lower_bound, upper_bound]| s.clip(lower_bound, upper_bound)),
        function.method("clip_max",                ["upper_bound"],                Except(&["has_min", "has_max"]), |s, [upper_bound]| s.clip_max(upper_bound)),
        function.method("clip_min",                ["lower_bound"],                Except(&["has_min", "has_max"]), |s, [lower_bound]| s.clip_min(lower_bound)),
        function.method("coalesce",                ["*exprs"],                     Fields,                          |_, [exprs]| coalesce(&[exprs])),
        function.method("concat_expr",             ["*exprs"],                     Named(&["rechunk"]),             |_, [exprs]| concat_expr([exprs], true)),
        function.method("cum_count",               [],                             Fields,                          |s, []| s.cum_count(false)),
        function.method("cum_max",                 [],                             Fields,                          |s, []| s.cum_max(false)),
        function.method("cum_min",                 [],                             Fields,                          |s, []| s.cum_min(false)),
        function.method("cum_prod",                [],                             Fields,                          |s, []| s.cum_prod(false)),
        function.method("cum_sum",                 [],                             Fields,                          |s, []| s.cum_sum(false)),
        function.method("cut",                     [],                             Fields,
            |s, []| s.cut(vec![], None::<Vec<PlSmallStr>>, false, false)),
        function.method("diff",                    ["n"],                          Named(&["null_behavior"]),       |s, [n]| s.diff(n, NullBehavior::Ignore))
            .with_default(&["n"], lit(1)),
        function.method("drop_nans",               [],                             Fields,                          |s, []| s.drop_nans()),
        function.method("drop_nulls",              [],                             Fields,                          |s, []| s.drop_nulls()),
        function.method("entropy",                 [],                             Fields,
            |s, []| s.entropy(std::f64::consts::E, true)),
        function.method("ewm_mean",                [],                             Fields,                          |s, []| s.ewm_mean(EWM)),
        function.method("ewm_mean_by",             ["by"],                         Fields,
            |s, [by]| s.ewm_mean_by(by, Duration::parse("1d"))),
        function.method("ewm_std",                 [],                             Fields,                          |s, []| s.ewm_std(EWM)),
        function.method("ewm_sum",                 [],                             Fields,                          |s, []| s.ewm_sum(EWM)),
        function.method("ewm_sum_by",              ["by"],                         Fields,
            |s, [by]| s.ewm_sum_by(by, Duration::parse("1d"))),
        function.method("ewm_var",                 [],                             Fields,                          |s, []| s.ewm_var(EWM)),
        function.method("exp",                     [],                             Fields,                          |s, []| s.exp()),
        function.method("extend_constant",         ["value", "n"],                 Fields,
            |s, [value, n]| s.extend_constant(value, n)),
        function.method("fill_null",               ["value"],                      Fields,                          |s, [value]| s.fill_null(value)),
        function.method("fill_null_with_strategy", [],                             Named(&["strategy"]),
            |s, []| s.fill_null_with_strategy(FillNullStrategy::Forward(None))),
        function.method("floor",                   [],                             Fields,                          |s, []| s.floor()),
        function.method("gather_every",            [],                             Fields,                          |s, []| s.gather_every(1, 0)),
        function.method("hash",                    [], Named(&["seed", "seed_1", "seed_2", "seed_3"]),                            |s, []| s.hash(0, 0, 0, 0)),
        function.method("hist",                    [],                             Fields,                          |s, []| s.hist(None, None, false, false)),
        function.method("index_of",                ["element"],                    Fields,                          |s, [element]| s.index_of(element)),
        function.method("interpolate",             [],                             Named(&["method"]),
            |s, []| s.interpolate(InterpolationMethod::Linear)),
        function.method("interpolate_by",          ["by"],                         Fields,                          |s, [by]| s.interpolate_by(by)),
        function.method("kurtosis",                [],                             Named(&["fisher", "bias"]),      |s, []| s.kurtosis(true, true)),
        function.method("log",                     ["base"],                       Fields,                          |s, [base]| s.log(base))
            .with_default(&["base"], lit(std::f64::consts::E)),
        function.method("log1p",                   [],                             Fields,                          |s, []| s.log1p()),
        function.method("lower_bound",             [],                             Fields,                          |s, []| s.lower_bound()),
        function.method("max_by",                  ["by"],                         Fields,                          |s, [by]| s.max_by(by)),
        function.method("max_horizontal",          ["*exprs"],                     Fields,                          |_, [exprs]| dsl::max_horizontal([exprs])),
        function.method("mean_horizontal",         ["*exprs"],                     Fields,
            |_, [exprs]| dsl::mean_horizontal([exprs], true)),
        function.method("min_by",                  ["by"],                         Fields,                          |s, [by]| s.min_by(by)),
        function.method("min_horizontal",          ["*exprs"],                     Fields,                          |_, [exprs]| dsl::min_horizontal([exprs])),
        function.method("mode",                    [],                             Fields,                          |s, []| s.mode(false)),
        function.method("neg",                     [],                             Fields,                          |s, []| -s),
        function.method("null_count",              [],                             Fields,                          |s, []| s.null_count()),
        function.method("pct_change",              ["n"],                          Fields,                          |s, [n]| s.pct_change(n))
            .with_default(&["n"], lit(1)),
        function.method("peak_max",                [],                             Fields,                          |s, []| s.peak_max()),
        function.method("peak_min",                [],                             Fields,                          |s, []| s.peak_min()),
        function.method("product",                 [],                             Fields,                          |s, []| s.product()),
        function.method("qcut",                    [],                             Fields,
            |s, []| s.qcut(vec![], None::<Vec<PlSmallStr>>, false, false, false)),
        function.method("quantile",                ["quantile"],                   Fields,
            |s, [quantile]| s.quantile(quantile, QuantileMethod::Nearest)),
        function.method("rank",                    [],                             Fields,
            |s, []| s.rank(RankOptions { method: RankMethod::Average, descending: false }, None)),
        function.method("rechunk",                 [],                             Fields,                          |s, []| s.rechunk()),
        function.method("reinterpret",             [],                             Named(&["signed", "dtype"]),     |s, []| s.reinterpret(Some(true), None)),
        function.method("repeat",                  ["value", "n"],                 Fields,
            |_, [value, n]| Expr::Function { input: vec![value, n], function: FunctionExpr::Repeat }),
        function.method("repeat_by",               ["by"],                         Fields,                          |s, [by]| s.repeat_by(by)),
        function.method("replace",                 ["old", "new"],                 Fields,                          |s, [old, new]| s.replace(old, new)),
        function.method("replace_strict",          ["old", "new", "?default"],     Fields,
            |s, [old, new, default]| s.replace_strict(old, new, Some(default), None::<DataType>)),
        function.method("reshape",                 [],                             Named(&["dimensions"]),          |s, []| s.reshape(&[-1])),
        function.method("reverse",                 [],                             Fields,                          |s, []| s.reverse()),
        function.method("rle",                     [],                             Fields,                          |s, []| s.rle()),
        function.method("rle_id",                  [],                             Fields,                          |s, []| s.rle_id()),
        function.method("round",                   [],                             Fields,                          |s, []| s.round(0, RoundMode::HalfToEven)),
        function.method("round_sig_figs",          [],                             Fields,                          |s, []| s.round_sig_figs(1)),
        function.method("search_sorted",           ["element"],                    Fields,
            |s, [element]| s.search_sorted(element, SearchSortedSide::Any, false)),
        function.method("set_sorted",              [],                             Fields,
            |s, []| s.set_sorted_flag(AExprSorted { descending: Some(false), nulls_last: Some(false) })),
        function.method("shift",                   ["n"],                          Fields,                          |s, [n]| s.shift(n))
            .with_default(&["n"], lit(1)),
        function.method("shift_and_fill",          ["n", "fill_value"],            Fields,
            |s, [n, fill_value]| s.shift_and_fill(n, fill_value))
            .with_default(&["n"], lit(1)),
        function.method("sign",                    [],                             Fields,                          |s, []| s.sign()),
        function.method("skew",                    [],                             Named(&["bias"]),                |s, []| s.skew(true)),
        function.method("struct",                  ["*exprs"],                     Fields,                          |_, [exprs]| as_struct(vec![exprs])),
        function.method("sum_horizontal",          ["*exprs"],                     Fields,
            |_, [exprs]| dsl::sum_horizontal([exprs], true)),
        function.method("to_physical",             [],                             Fields,                          |s, []| s.to_physical()),
        function.method("top_k",                   ["k"],                          Except(&["descending"]),         |s, [k]| s.top_k(k))
            .with_default(&["k"], lit(5)),
        function.method("top_k_by",                ["by", "k"],                    Except(&["descending"]),
            |s, [by, k]| s.top_k_by(k, [by], vec![false]))
            .with_default(&["k"], lit(5)),
        function.method("truncate",                [],                             Fields,                          |s, []| s.truncate(0)),
        function.method("unique",                  [],                             Named(&["maintain_order"]),      |s, []| s.unique()),
        function.method("unique_counts",           [],                             Fields,                          |s, []| s.unique_counts()),
        function.method("upper_bound",             [],                             Fields,                          |s, []| s.upper_bound()),
        function.method("value_counts",            [],                             Fields,
            |s, []| s.value_counts(false, false, "count", false)),

        random.method("sample_frac", ["fraction"], Except(&["is_fraction"]), |s, [fraction]| s.sample_frac(fraction, false, None, None))
            .beside(&["seed"]),
        random.method("sample_n",    ["n"],        Except(&["is_fraction"]), |s, [n]| s.sample_n(n, false, None, None))
            .beside(&["seed"]),
        random.method("shuffle",     [],           Fields,                   |s, []| s.shuffle(None))
            .beside(&["seed"]),
    ]
}
