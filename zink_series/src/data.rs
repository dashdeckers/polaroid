//! What marks take as data.

use crate::{Coordinate, Points, Series, Slices};

/// Mark data: collected pairs, a borrowed indexed view, borrowed slices, or
/// [`Points`] as another builder kept them. There is no bound on `X` or
/// `Y`, so band keys, which are only `PartialEq`, work.
///
/// A borrowed `Vec` yields references, not pairs, so it is rejected (E0271):
///
/// ```compile_fail,E0271
/// use zink_series::{Data, Points};
///
/// fn mark<'a, X, Y>(data: impl Data<'a, X, Y>) -> Points<'a, X, Y> {
///     data.into_points()
/// }
///
/// let pairs: Vec<(f64, f64)> = vec![(0.0, 1.0), (1.0, 3.0)];
/// mark(&pairs);
/// ```
///
/// Copy the pairs out instead, or pass two columns with
/// [`slices`](crate::slices):
///
/// ```
/// use zink_series::{Data, Points};
///
/// fn mark<'a, X, Y>(data: impl Data<'a, X, Y>) -> Points<'a, X, Y> {
///     data.into_points()
/// }
///
/// let pairs: Vec<(f64, f64)> = vec![(0.0, 1.0), (1.0, 3.0)];
/// assert_eq!(mark(pairs.iter().copied()).len(), 2);
/// assert_eq!(mark(zink_series::slices(&[0.0, 1.0], &["a", "b"])).get(1), Some((1.0, "b")));
/// ```
///
/// A generic function that calls `into_points` without naming `Points<'a,
/// X, Y>` (or a type that holds it) in its signature needs `X: 'a, Y: 'a`
/// spelled out, because `Points` can hold borrowed slices.
pub trait Data<'a, X, Y>: crate::sealed::Data<'a, X, Y> {
    /// The data as a mark holds it.
    fn into_points(self) -> Points<'a, X, Y>;
}

/// Collected: small, computed or filtered data.
impl<'a, X, Y, I: IntoIterator<Item = (X, Y)>> Data<'a, X, Y> for I {
    fn into_points(self) -> Points<'a, X, Y> {
        Points::collected(
            self.into_iter()
                .collect(),
        )
    }
}

impl<'a, X, Y, I: IntoIterator<Item = (X, Y)>> crate::sealed::Data<'a, X, Y> for I {}

/// Indexed: one channel, the view by value, nothing copied.
impl<'a, X: Coordinate> Data<'a, X, f64> for Series<'a, X> {
    fn into_points(self) -> Points<'a, X, f64> {
        Points::from_series(self)
    }
}

impl<'a, X: Coordinate> crate::sealed::Data<'a, X, f64> for Series<'a, X> {}

/// Borrowed columns without an index.
impl<'a, X, Y> Data<'a, X, Y> for Slices<'a, X, Y> {
    fn into_points(self) -> Points<'a, X, Y> {
        Points::borrowed(self)
    }
}

impl<'a, X, Y> crate::sealed::Data<'a, X, Y> for Slices<'a, X, Y> {}

/// As they are: data a builder took as `impl Data` and kept passes on to
/// a mark unchanged, still collected, borrowed or indexed.
///
/// ```
/// use zink_series::{Data, Points};
///
/// let (x, y) = ([0.0, 1.0], [2.0, 3.0]);
/// let kept: Points<'_, f64, f64> = zink_series::slices(&x, &y).into_points();
/// let passed = kept.into_points();
/// assert!(!passed.is_collected());
/// assert_eq!(passed.get(1), Some((1.0, 3.0)));
/// ```
impl<'a, X, Y> Data<'a, X, Y> for Points<'a, X, Y> {
    fn into_points(self) -> Points<'a, X, Y> {
        self
    }
}

impl<'a, X, Y> crate::sealed::Data<'a, X, Y> for Points<'a, X, Y> {}
