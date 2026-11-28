//! d3-scale's scales as plain values, built by consuming builders.
//!
//! The continuous scales are generic over a [`Transform`] and the range
//! type, and are read by `apply`, `invert`, `ticks` and `tick_format`. The
//! other families are d3's identity scale, the sequential and diverging
//! scales (a transform followed by an interpolator such as a color scheme),
//! the band, point and ordinal scales over an explicit domain of keys, and
//! the quantize, quantile and threshold scales, which cut a domain into
//! bins. [`Ticks`] is what an axis or a colorbar needs from any of them, and
//! [`Pad`] fits a domain to data as matplotlib autoscales an axis.
//!
//! ```
//! use zink_d3::scale;
//!
//! let x = scale::linear().domain([0.0, 100.0]).range([0.0, 960.0]);
//! assert_eq!(x.apply(25.0), 240.0);
//! assert_eq!(x.invert(480.0), 50.0);
//!
//! let y = scale::linear().domain([0.13, 9.71]).range([300.0, 0.0]).nice(5);
//! let f = y.tick_format(5, None)?;
//! assert_eq!(y.get_domain(), [0.0, 10.0]);
//! assert_eq!(f.format_all(&y.ticks(5)), ["0", "2", "4", "6", "8", "10"]);
//! # Ok::<(), zink_d3::format::InvalidFormat>(())
//! ```

/// Calls `$then!` with the names of the built-in transforms, which are the
/// variants of `transform::Any`. The one list serves both `Any`'s
/// forwarding and the conversions into `AnyContinuous`.
macro_rules! builtin_transforms {
    ($then:ident) => {
        $then!(Identity, Pow, Log, Symlog, Logit, Asinh, Func);
    };
}

mod any;
mod band;
mod continuous;
mod diverging;
mod identity;
mod mapping;
mod ordinal;
mod pad;
mod piecewise;
mod point;
mod quantile;
mod quantize;
mod sequential;
mod threshold;
mod tick_format;
mod tick_rule;
mod ticks;
pub mod transform;

pub use any::AnyContinuous;
pub use band::{Band, band};
pub use continuous::Continuous;
pub(crate) use continuous::polymap;
pub use diverging::{Diverging, diverging};
pub use identity::{Identity, identity};
pub use mapping::Transform;
pub use ordinal::{Ordinal, ordinal};
pub use pad::Pad;
pub use piecewise::piecewise;
pub use point::{Point, point};
pub use quantile::{Quantile, quantile};
pub use quantize::{Quantize, quantize};
pub use sequential::{Sequential, sequential};
pub use threshold::{Threshold, threshold};
pub use tick_format::{TickFormat, tick_format};
pub use tick_rule::TickRule;
pub use ticks::Ticks;

/// d3's scaleLinear: a continuous scale under the identity transform.
pub type Linear<R = f64, const N: usize = 2> = Continuous<transform::Identity, R, N>;

/// d3's scalePow: a continuous scale under a power transform.
pub type Pow<R = f64, const N: usize = 2> = Continuous<transform::Pow, R, N>;

/// d3's scaleLog: a continuous scale under a log transform.
pub type Log<R = f64, const N: usize = 2> = Continuous<transform::Log, R, N>;

/// d3's scaleSymlog: a continuous scale under the symmetric log transform.
pub type Symlog<R = f64, const N: usize = 2> = Continuous<transform::Symlog, R, N>;

/// A continuous scale under the logit transform, for probabilities.
pub type Logit<R = f64, const N: usize = 2> = Continuous<transform::Logit, R, N>;

/// A continuous scale under the inverse hyperbolic sine transform.
pub type Asinh<R = f64, const N: usize = 2> = Continuous<transform::Asinh, R, N>;

/// A continuous scale under `transform` with domain [0, 1] and range
/// [0, 1], d3's `transformer()` made public.
pub fn continuous<T: Transform>(transform: T) -> Continuous<T> {
    Continuous::new(transform)
}

/// d3.scaleLinear(): domain [0, 1], range [0, 1].
#[doc(alias = "scaleLinear")]
#[must_use]
pub fn linear() -> Linear {
    continuous(transform::Identity)
}

/// d3.scalePow(): exponent 1, domain [0, 1], range [0, 1].
#[doc(alias = "scalePow")]
#[must_use]
pub fn pow() -> Pow {
    continuous(transform::Pow::new(1.0))
}

/// d3.scaleSqrt(): `pow()` with exponent 0.5.
#[doc(alias = "scaleSqrt")]
#[must_use]
pub fn sqrt() -> Pow {
    continuous(transform::Pow::new(0.5))
}

/// d3.scaleLog(): base 10, domain [1, 10], range [0, 1].
#[doc(alias = "scaleLog")]
#[must_use]
pub fn log() -> Log {
    continuous(transform::Log::new(10.0)).domain([1.0, 10.0])
}

/// d3.scaleSymlog(): constant 1, domain [0, 1], range [0, 1]. Past the
/// constant it ticks by decades, where d3 ticks linearly.
///
/// ```
/// use zink_d3::scale;
///
/// let v = scale::symlog().constant(1.0).domain([0.0, 1e6]);
/// assert_eq!(v.ticks(10), [0.0, 1.0, 10.0, 100.0, 1e3, 1e4, 1e5, 1e6]);
/// ```
#[doc(alias = "scaleSymlog")]
#[must_use]
pub fn symlog() -> Symlog {
    continuous(transform::Symlog::new(1.0))
}

/// A logit scale for probabilities, with domain [0, 1] and range [0, 1].
/// The transform sends 0 and 1 to ±∞, so set a domain inside (0, 1). Ticks
/// fall at 0.5 and at decades towards 0 and 1.
///
/// ```
/// use zink_d3::scale;
///
/// let p = scale::logit().domain([0.001, 0.999]);
/// assert_eq!(p.ticks(10), [0.001, 0.01, 0.1, 0.5, 0.9, 0.99, 0.999]);
/// ```
#[must_use]
pub fn logit() -> Logit {
    continuous(transform::Logit)
}

/// An inverse hyperbolic sine scale with linear width 1, domain [0, 1] and
/// range [0, 1]. As in matplotlib's asinh scale, ticks fall at signed
/// powers of ten, including a domain end that is an exact power of ten.
///
/// ```
/// use zink_d3::scale;
///
/// let a = scale::asinh().domain([-1000.0, 1000.0]);
/// assert_eq!(
///     a.ticks(10),
///     [-1000.0, -100.0, -10.0, -1.0, 0.0, 1.0, 10.0, 100.0, 1000.0]
/// );
/// ```
#[must_use]
pub fn asinh() -> Asinh {
    continuous(transform::Asinh::new(1.0))
}

/// A scale under the closures `forward` and `inverse`, ticked by `rule`,
/// which has no default.
///
/// ```
/// use zink_d3::scale::{self, TickRule};
///
/// let s = scale::func(f64::sqrt, |y| y * y, TickRule::Data).domain([0.0, 100.0]);
/// assert_eq!(s.ticks(5), [0.0, 20.0, 40.0, 60.0, 80.0, 100.0]);
/// ```
pub fn func(
    forward: impl Fn(f64) -> f64 + Send + Sync + 'static,
    inverse: impl Fn(f64) -> f64 + Send + Sync + 'static,
    rule: TickRule,
) -> Continuous<transform::Func> {
    continuous(transform::Func::new(forward, inverse, rule))
}

/// Extends `domain` to multiples of the tick increment for `count` ticks,
/// as d3-scale's linear nice (linear.js). The result is written back only
/// once the increment stops changing within ten tries, where d3-array's
/// `nice` writes back every try.
pub(crate) fn nice_linear(
    domain: [f64; 2],
    count: usize,
) -> [f64; 2] {
    let reverse = domain[1] < domain[0];
    let [mut start, mut stop] = if reverse {
        [domain[1], domain[0]]
    } else {
        domain
    };
    let count = count as f64;
    let mut previous = None;
    for _ in 0..10 {
        let step = crate::ticks::tick_increment(start, stop, count);
        if previous == Some(step) {
            return if reverse {
                [stop, start]
            } else {
                [start, stop]
            };
        } else if step > 0.0 {
            start = (start / step).floor() * step;
            stop = (stop / step).ceil() * step;
        } else if step < 0.0 {
            start = (start * step).ceil() / step;
            stop = (stop * step).floor() / step;
        } else {
            break;
        }
        previous = Some(step);
    }
    domain
}

/// Returns `keys` without duplicates, each kept at its first position, as
/// d3's `InternMap` dedupes a categorical domain.
fn unique<K: PartialEq>(keys: impl IntoIterator<Item = K>) -> Vec<K> {
    let mut out: Vec<K> = Vec::new();
    for key in keys {
        if !out.contains(&key) {
            out.push(key);
        }
    }
    out
}
