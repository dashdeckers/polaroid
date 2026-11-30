//! [`Span`]: bands across the whole plot area between two values of one
//! scale.

use zink_d3::color::Rgb;
use zink_list::List;

use crate::check::Issue;
use crate::figure::Fits;
use crate::legend::Swatch;
use crate::mark::color::{Alpha, Color};
use crate::mark::rect::{edge, fill};
use crate::mark::rule::Along;
use crate::mark::{Ctx, Mark, clamped, faded};
use crate::scale::{Kind, Paint, Position, ScaleRef};

/// A rect whose edges along the other axis are left open: one band per row
/// of two values of one scale, across the whole plot area, vertical for
/// [`span_x`] and horizontal for [`span_y`], as matplotlib's `axvspan` and
/// `axhspan`. Filled in the theme palette's first color unless given a
/// fill.
pub struct Span<S: Position> {
    rows: Vec<[<S as Kind>::Domain; 2]>,
    scale: ScaleRef<S>,
    along: Along,
    color: Color,
    opacity: f64,
}

impl<S: Position> std::fmt::Debug for Span<S> {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        f.debug_struct("Span")
            .finish_non_exhaustive()
    }
}

/// One band per row `[x0, x1]` of `x`, from the bottom of the plot area to
/// its top whatever y shows. Both edges enter x's fitting and none is
/// held; nothing enters y's, as with [`rule_x`](crate::mark::rule_x). The
/// edges are values of the handle's domain, so a span of time on a time
/// handle is a pair of timestamps. On a band or point handle an edge lies
/// at its band's middle, so `[k, k]` is empty, and a key outside the
/// domain draws nothing and is reported by
/// [`Figure::check`](crate::Figure::check).
///
/// ```
/// use zink_d3::jiff::Timestamp;
/// use zink_d3::{scale, time};
/// use zink_figure::Figure;
/// use zink_figure::mark::{line, span_x};
///
/// let night: [Timestamp; 2] = ["2026-10-24T18:00:00Z".parse()?, "2026-10-25T06:00:00Z".parse()?];
/// let morning: Timestamp = "2026-10-25T09:00:00Z".parse()?;
/// let mut fig = Figure::new();
/// let (t, kw) = (fig.fit(time::utc()), fig.fit(scale::linear()));
/// // The night shaded over the whole height; kW fits to the line alone.
/// fig.panel(0, 0)
///     .mark(span_x([night], t))
///     .mark(line([(night[0], 40.0), (morning, 75.0)], t, kw));
/// # Ok::<(), zink_d3::jiff::Error>(())
/// ```
pub fn span_x<X: Position>(
    rows: impl IntoIterator<Item = [<X as Kind>::Domain; 2]>,
    x: ScaleRef<X>,
) -> Span<X> {
    Span::new(rows, x, Along::X)
}

/// One band per row `[y0, y1]` of `y`, from the left of the plot area to
/// its right whatever x shows. Both edges enter y's fitting and none is
/// held; nothing enters x's, as with [`rule_y`](crate::mark::rule_y).
pub fn span_y<Y: Position>(
    rows: impl IntoIterator<Item = [<Y as Kind>::Domain; 2]>,
    y: ScaleRef<Y>,
) -> Span<Y> {
    Span::new(rows, y, Along::Y)
}

impl<S: Position> Span<S> {
    /// Bands of `rows` of `scale` along `along`, in the theme palette's
    /// first color.
    fn new(
        rows: impl IntoIterator<Item = [<S as Kind>::Domain; 2]>,
        scale: ScaleRef<S>,
        along: Along,
    ) -> Self {
        Span {
            rows: rows
                .into_iter()
                .collect(),
            scale,
            along,
            color: Color::Theme,
            opacity: 1.0,
        }
    }

    /// Fills the bands with `palette`'s color for `key`, looked up when the
    /// figure draws; a key the palette lacks draws the theme's gray.
    #[must_use]
    pub fn fill<C: Paint>(
        self,
        palette: ScaleRef<C>,
        key: C::Domain,
    ) -> Self {
        Self {
            color: Color::keyed(palette, key),
            ..self
        }
    }

    /// Fills the bands with `c`, a tint no palette names.
    #[must_use]
    pub fn fill_color(
        self,
        c: Rgb,
    ) -> Self {
        Self {
            color: Color::Fixed(c),
            ..self
        }
    }

    /// The fill's opacity, clamped to [0, 1], times its color's own; 1 by
    /// default. NaN leaves it as it was. Legend squares of its key repeat
    /// it.
    #[must_use]
    pub fn opacity(
        self,
        a: f64,
    ) -> Self {
        Self {
            opacity: clamped(a, self.opacity),
            ..self
        }
    }
}

impl<'a, S: Position> Mark<'a> for Span<S> {
    fn fit(
        &self,
        fits: &mut Fits,
    ) {
        for v in self
            .rows
            .iter()
            .flatten()
        {
            fits.add(self.scale, v);
        }
        match self.along {
            Along::X => fits.across(self.scale),
            Along::Y => {}
        }
        let alpha = Alpha::Times(self.opacity);
        self.color
            .report(Swatch::Square, None, alpha, fits);
    }

    /// Per row whose edges are placed, a `Fill` command of the band between
    /// them across the view (the plot area, grown by a widget's overscan),
    /// clipped to the guard band, its edges on device pixels on raster
    /// targets; nothing for a row with no area.
    fn draw(
        &self,
        ctx: &Ctx<'_>,
        list: &mut List,
    ) {
        let (band, view) = (ctx.band(), ctx.view());
        let (scale, ends) = match self.along {
            Along::X => (ctx.x(self.scale), [band.x0, band.x1]),
            Along::Y => (ctx.y(self.scale), [band.y0, band.y1]),
        };
        let Some(scale) = scale else {
            return;
        };
        let paint = zink_list::brush(faded(
            self.color
                .resolve(ctx),
            self.opacity,
        ));
        for [a, b] in &self.rows {
            let (Some(a), Some(b)) = (edge(&scale, a, ends), edge(&scale, b, ends)) else {
                continue;
            };
            let r = match self.along {
                Along::X => kurbo::Rect::new(a, view.y0, b, view.y1),
                Along::Y => kurbo::Rect::new(view.x0, a, view.x1, b),
            };
            fill(list, ctx, r, &paint);
        }
    }

    /// A fill key the palette lacks; edges outside a band or point domain,
    /// which draw nothing.
    fn issues(
        &self,
        ctx: &Ctx<'_>,
        issues: &mut Vec<Issue>,
    ) {
        super::unknown(&self.color, ctx, issues);
        let Some(scale) = ctx.scale(self.scale) else {
            return;
        };
        let edges = self
            .rows
            .iter()
            .flatten();
        let outside = edges
            .filter(|v| {
                scale
                    .position(v)
                    .is_none()
            })
            .count();
        super::outside_count(
            self.scale
                .get_index(),
            outside,
            issues,
        );
    }
}
