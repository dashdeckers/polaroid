//! [`Fit`]: how a fitted handle's domain follows its data.

/// How a fitted handle's domain follows its data, typed by the scale's
/// span (`Kind::Span`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fit<Span> {
    /// Every value of every mark that uses the handle.
    All,
    /// The newest `span` of x, for live data: the window is the view, with
    /// no margin. Take an x handle whose widest panel has a plot area `w`
    /// thinning columns wide (device px on screen, the target's column
    /// count for files and vector output). With `col = span / w` and `last`
    /// the largest x its marks admit, the domain is `[right − w·col, right]`
    /// where `right = ceil(last / col)·col`. Appends move it by whole
    /// columns, so the thinning columns of one update are the last ones
    /// shifted by a whole count, and a streaming line does not shimmer. The
    /// columns line up on linear scales; on others the window spans `span`
    /// in data units all the same. A time handle's span is a
    /// `SignedDuration` and its columns are whole nanoseconds (`span / w`
    /// rounded), counted from the Unix epoch, so the window spans `w`
    /// columns exactly, within `w / 2` ns of `span`. Recordings on
    /// different clocks share one `last`, their newest x of all.
    ///
    /// A panel narrower than the widest one using the handle gets columns
    /// that are not whole device pixels: its pixels are right, only its
    /// column edges do not repeat between updates. Horizontal axes on the
    /// handle reserve room for a tick label at either end of the plot
    /// area, so ticks sliding past its ends do not move the layout.
    ///
    /// With no admitted data, a span that is not finite and positive, or a
    /// window whose ends the scale does not admit (a log scale's left end
    /// below 0), the handle fits as `All`. So does a y handle, which no
    /// mark places across a plot area. A gesture's held domain wins
    /// until a reset releases it. Meaningless on a categorical handle,
    /// whose span is `()`.
    Window(Span),
    /// y fitted to the data inside its x handles' resolved domains, held
    /// still by steps of one eighth of its span (whole nanoseconds on a
    /// time handle). On an x handle it is fitted to all its data, then
    /// stepped the same way.
    Visible,
    /// The middle `share` of the values, a robust fit: the domain spans d3's
    /// quantiles `(1 − share) / 2` and `(1 + share) / 2` of every value the
    /// scale admits, so `Middle(0.98)` leaves the lowest and the highest
    /// hundredth out, which are drawn past the plot area's edges. Margins,
    /// sticky values and nice ends apply as with `All`. Every value is
    /// kept while fitting, and recordings are read point by point. A share
    /// that is not in (0, 1], and a domain that is not numbers (time,
    /// categorical), fit as `All`.
    Middle(f64),
}
