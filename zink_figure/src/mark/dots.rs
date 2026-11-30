//! [`Dots`]: a scatter of points.

use std::collections::HashMap;
use std::f64::consts::PI;

use kurbo::{BezPath, Cap, Join, Point, Shape};
use peniko::Brush;
use zink_d3::color::Rgb;
use zink_d3::shape::Symbol;
use zink_list::{Command, List, Paints};
use zink_series::{Data, Points};

use crate::check::Issue;
use crate::figure::Fits;
use crate::legend::Swatch;
use crate::mark::channel::Channel;
use crate::mark::color::{Alpha, Color};
use crate::mark::{Ctx, Error, Mark, Words, across, at, clamped, faded, positive, told, within};
use crate::scale::{Kind, Paint, Position, ScaleRef};
use crate::{hit, path};

/// How closely a dot's circle, or a hollow dot's outline, follows the true
/// shape, in px.
const TOLERANCE: f64 = 1e-3;

/// A scatter: one symbol per point, a filled circle unless told otherwise,
/// in one color or colored and sized per point through handles, drawn as
/// `Markers` commands.
pub struct Dots<'a, X: Position, Y: Position> {
    points: Points<'a, <X as Kind>::Domain, <Y as Kind>::Domain>,
    x: ScaleRef<X>,
    y: ScaleRef<Y>,
    color: Color,
    r: Option<f64>,
    opacity: f64,
    dodge: bool,
    jitter: f64,
    fill_by: Option<Result<Channel<Rgb>, Error>>,
    size_by: Option<Result<Channel<f64>, Error>>,
    symbol: Symbol,
    hollow: bool,
    tip: Option<Words>,
}

impl<'a, X: Position, Y: Position> std::fmt::Debug for Dots<'a, X, Y> {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        f.debug_struct("Dots")
            .finish_non_exhaustive()
    }
}

/// One dot as drawn: its datum's index, where it is centered in the
/// panel's coordinates, its color from `fill_by` and its radius in px.
struct Placed {
    index: usize,
    at: Point,
    fill: Option<Rgb>,
    r: f64,
}

/// A scatter of `data` (pairs, a recording channel or two slices) through
/// `x` and `y`, in the theme palette's first color, each dot the theme's
/// marker size across.
///
/// ```
/// use zink_d3::scale;
/// use zink_palette::COLORBLIND;
/// use zink_figure::Figure;
/// use zink_figure::mark::dots;
///
/// let mut fig = Figure::new();
/// let (x, y) = (fig.fit(scale::linear()), fig.fit(scale::linear()));
/// let color = fig.scale(scale::ordinal(["a", "b"], COLORBLIND));
/// fig.panel(0, 0)
///     .mark(dots([(0.0, 1.0), (1.0, 3.0)], x, y).fill(color, "a"))
///     .mark(dots([(0.5, 2.0)], x, y).fill(color, "b").r(6.0).opacity(0.5));
/// ```
///
/// The data's types are the handles' domains: timestamps on a linear
/// handle do not compile (E0271, `<Linear as Kind>::Domain ==
/// Timestamp`), on a time handle they do.
///
/// ```compile_fail,E0271
/// # use zink_figure::Figure;
/// # use zink_figure::mark::dots;
/// # use zink_d3::scale;
/// let mut fig = Figure::new();
/// let x = fig.fit(scale::linear());
/// let y = fig.fit(scale::linear());
/// let t = zink_d3::jiff::Timestamp::UNIX_EPOCH;
/// fig.panel(0, 0).mark(dots([(t, 1.0)], x, y)); // E0271
/// ```
/// ```
/// # use zink_figure::Figure;
/// # use zink_figure::mark::dots;
/// # use zink_d3::{scale, time};
/// let mut fig = Figure::new();
/// let x = fig.fit(time::utc());
/// let y = fig.fit(scale::linear());
/// let t = zink_d3::jiff::Timestamp::UNIX_EPOCH;
/// fig.panel(0, 0).mark(dots([(t, 1.0)], x, y));
/// ```
///
/// A palette is not a position: an ordinal color handle as y does not
/// compile (E0277, `Ordinal<Source, Rgb>: Position` is not satisfied);
/// it colors dots through [`fill`](Dots::fill).
///
/// ```compile_fail,E0277
/// # use zink_figure::Figure;
/// # use zink_figure::mark::dots;
/// # use zink_d3::scale;
/// #[derive(Clone, PartialEq)]
/// enum Source { Hub, Bearing }
///
/// let mut fig = Figure::new();
/// let speed = fig.fit(scale::linear());
/// let color = fig.scale(scale::ordinal([Source::Hub, Source::Bearing], zink_palette::COLORBLIND));
/// fig.panel(0, 0).mark(dots([(0.0, Source::Hub)], speed, color)); // E0277
/// ```
/// ```
/// # use zink_figure::Figure;
/// # use zink_figure::mark::dots;
/// # use zink_d3::scale;
/// #[derive(Clone, PartialEq)]
/// enum Source { Hub, Bearing }
///
/// let mut fig = Figure::new();
/// let (speed, value) = (fig.fit(scale::linear()), fig.fit(scale::linear()));
/// let color = fig.scale(scale::ordinal([Source::Hub, Source::Bearing], zink_palette::COLORBLIND));
/// fig.panel(0, 0).mark(dots([(0.0, 1.0)], speed, value).fill(color, Source::Hub));
/// ```
pub fn dots<'a, X: Position, Y: Position>(
    data: impl Data<'a, <X as Kind>::Domain, <Y as Kind>::Domain>,
    x: ScaleRef<X>,
    y: ScaleRef<Y>,
) -> Dots<'a, X, Y> {
    Dots {
        points: data.into_points(),
        x,
        y,
        color: Color::Theme,
        r: None,
        opacity: 1.0,
        dodge: false,
        jitter: 0.0,
        fill_by: None,
        size_by: None,
        symbol: Symbol::Circle,
        hollow: false,
        tip: None,
    }
}

impl<X: Position, Y: Position> Dots<'_, X, Y> {
    /// Fills the dots with `palette`'s color for `key`, looked up when the
    /// figure draws; a key the palette lacks draws the theme's gray. The
    /// key has the palette's key type: a key of another type does not
    /// compile (E0308).
    ///
    /// ```compile_fail,E0308
    /// # use zink_figure::Figure;
    /// # use zink_figure::mark::dots;
    /// # use zink_d3::scale;
    /// #[derive(Clone, PartialEq)]
    /// enum Source { Hub, Bearing }
    /// enum Wheel { FL, FR }
    ///
    /// let mut fig = Figure::new();
    /// let (x, y) = (fig.fit(scale::linear()), fig.fit(scale::linear()));
    /// let color = fig.scale(scale::ordinal([Source::Hub, Source::Bearing], zink_palette::COLORBLIND));
    /// fig.panel(0, 0).mark(dots([(0.0, 1.0)], x, y).fill(color, Wheel::FL)); // E0308
    /// ```
    /// ```
    /// # use zink_figure::Figure;
    /// # use zink_figure::mark::dots;
    /// # use zink_d3::scale;
    /// #[derive(Clone, PartialEq)]
    /// enum Source { Hub, Bearing }
    ///
    /// let mut fig = Figure::new();
    /// let (x, y) = (fig.fit(scale::linear()), fig.fit(scale::linear()));
    /// let color = fig.scale(scale::ordinal([Source::Hub, Source::Bearing], zink_palette::COLORBLIND));
    /// fig.panel(0, 0).mark(dots([(0.0, 1.0)], x, y).fill(color, Source::Bearing));
    /// ```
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

    /// Fills the dots with `c`.
    #[must_use]
    pub fn color(
        self,
        c: Rgb,
    ) -> Self {
        Self {
            color: Color::Fixed(c),
            ..self
        }
    }

    /// Each dot's radius in px; by default half the theme's marker size.
    /// A radius that is not finite and positive leaves it as it was. Radii
    /// from this and from `size_by` are drawn at most three times the plot
    /// area's larger side, the guard band's reach.
    #[must_use]
    pub fn r(
        self,
        px: f64,
    ) -> Self {
        Self {
            r: positive(px).or(self.r),
            ..self
        }
    }

    /// Draws each dot as `symbol` in place of a circle, with the circle's
    /// area (π r²), so that dots of different shapes look as large; the
    /// hexagon is as wide as the circle, as in Observable Plot. d3's
    /// line symbols ([`Symbol::Plus`], [`Symbol::Times`] and
    /// [`Symbol::Asterisk`]) have no inside and are drawn as outlines, as
    /// [`hollow`](Dots::hollow) draws the others.
    ///
    /// ```
    /// use zink_d3::scale;
    /// use zink_palette::COLORBLIND;
    /// use zink_d3::shape::Symbol;
    /// use zink_figure::Figure;
    /// use zink_figure::mark::dots;
    ///
    /// let mut fig = Figure::new();
    /// let (x, y) = (fig.fit(scale::linear()), fig.fit(scale::linear()));
    /// let run = fig.scale(scale::ordinal(["pass", "fail"], COLORBLIND));
    /// fig.panel(0, 0)
    ///     .mark(dots([(0.0, 1.0), (1.0, 3.0)], x, y).fill(run, "pass"))
    ///     .mark(dots([(0.5, 2.0)], x, y).fill(run, "fail").symbol(Symbol::Diamond).hollow(true));
    /// ```
    #[must_use]
    pub fn symbol(
        self,
        symbol: Symbol,
    ) -> Self {
        Self { symbol, ..self }
    }

    /// With or without a filled inside; filled by default. A hollow dot is
    /// its symbol's outline in the dot's color, as wide as the theme's patch
    /// edges (1 pt), at every radius `size_by` gives. Legend swatches of the
    /// dot's key are hollow too.
    #[must_use]
    pub fn hollow(
        self,
        yes: bool,
    ) -> Self {
        Self {
            hollow: yes,
            ..self
        }
    }

    /// Places the dots in their fill key's slot of the band. The band is
    /// split into one sub-band per palette key, in the palette's order, so
    /// that dots, bars and lines of one key line up. It acts along x when
    /// x has bands, else along y when y has them. Scales without bands
    /// place dots at their value.
    ///
    /// ```
    /// use zink_d3::scale;
    /// use zink_palette::COLORBLIND;
    /// use zink_figure::Figure;
    /// use zink_figure::mark::dots;
    ///
    /// let mut fig = Figure::new();
    /// let day = fig.scale(scale::band(["mon", "tue"]).padding(0.1));
    /// let y = fig.fit(scale::linear());
    /// let color = fig.scale(scale::ordinal(["a", "b"], COLORBLIND));
    /// fig.panel(0, 0)
    ///     .mark(dots([("mon", 1.0), ("mon", 2.0)], day, y).fill(color, "a").dodge().jitter(0.8))
    ///     .mark(dots([("tue", 1.5)], day, y).fill(color, "b").dodge());
    /// ```
    #[must_use]
    pub fn dodge(self) -> Self {
        Self {
            dodge: true,
            ..self
        }
    }

    /// Spreads the dots across `share` of their band (or dodged slot), as
    /// seaborn's `stripplot` does. Each dot sits `0.5 + share·(j − 0.5)` of
    /// the way across, where `j` in [0, 1) is a hash of the point's index,
    /// so the same data jitters the same way in every render and on every
    /// platform. `share` is clamped to [0, 1] and is 0 by default (the
    /// band's middle). NaN leaves it as it was.
    #[must_use]
    pub fn jitter(
        self,
        share: f64,
    ) -> Self {
        Self {
            jitter: if share.is_nan() {
                self.jitter
            } else {
                share.clamp(0.0, 1.0)
            },
            ..self
        }
    }

    /// The dots' opacity, clamped to [0, 1]; 1 by default. NaN leaves it as
    /// it was.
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

    /// Colors each dot through `palette`, a continuous or binned color
    /// handle, from its value in `values` (one per point, in point order),
    /// in place of [`fill`](Dots::fill)'s color, which still picks the
    /// dodge slot. The colors resolve when the figure draws, into one
    /// `Markers` command with a paint table, and a fitted handle fits to the
    /// values. A dot whose value has no color (NaN, a value the scale does
    /// not take) is skipped. A channel of another length than the points
    /// is never truncated: the mark draws nothing and
    /// [`Figure::check`](crate::Figure::check) reports
    /// [`Error::ChannelLength`].
    ///
    /// ```
    /// use zink_d3::scale;
    /// use zink_figure::Figure;
    /// use zink_figure::mark::dots;
    ///
    /// let mut fig = Figure::new();
    /// let (x, y) = (fig.fit(scale::linear()), fig.fit(scale::linear()));
    /// let heat = fig.fit(scale::sequential([0.0, 1.0], zink_palette::viridis));
    /// let radius = fig.scale(scale::sqrt().domain([0.0, 100.0]).range([0.0, 12.0]));
    /// fig.panel(0, 0).mark(
    ///     dots([(0.0, 1.0), (1.0, 3.0), (2.0, 2.0)], x, y)
    ///         .fill_by(heat, [20.0, 45.0, 80.0])
    ///         .size_by(radius, [10.0, 50.0, 100.0]),
    /// );
    /// ```
    #[must_use]
    pub fn fill_by<C>(
        self,
        palette: ScaleRef<C>,
        values: impl IntoIterator<Item = f64>,
    ) -> Self
    where
        C: Paint<Domain = f64>,
    {
        let channel = Channel::fill(
            palette,
            values
                .into_iter()
                .collect(),
        );
        Self {
            fill_by: Some(channel.of(self.points.len())),
            ..self
        }
    }

    /// Sizes each dot through `radius`, a numeric handle whose output is a
    /// radius in px, from its value in `values` (one per point, in point
    /// order), in place of [`r`](Dots::r). A fitted handle fits to the
    /// values with the theme's margin, as any numeric handle; give its
    /// domain to map values exactly. A dot whose radius is not finite is
    /// skipped. A channel of another length than the points is never
    /// truncated: the mark draws nothing and
    /// [`Figure::check`](crate::Figure::check) reports
    /// [`Error::ChannelLength`].
    #[must_use]
    pub fn size_by<S>(
        self,
        radius: ScaleRef<S>,
        values: impl IntoIterator<Item = f64>,
    ) -> Self
    where
        S: Position<Domain = f64>,
    {
        let channel = Channel::size(
            radius,
            values
                .into_iter()
                .collect(),
        );
        Self {
            size_by: Some(channel.of(self.points.len())),
            ..self
        }
    }

    /// Says `words(i)` of point `i`, in data order, when the pointer is at
    /// it: a name and a value per line. The iced `Plot` widget reports them
    /// with the hovered point, and
    /// [`Figure::tip`](crate::Figure::tip) gives them for any
    /// [`hit::Hit`]. They are asked for when a point is hovered, so a
    /// closure over the data costs nothing until then.
    ///
    /// ```
    /// use zink_d3::scale;
    /// use zink_figure::Figure;
    /// use zink_figure::mark::dots;
    ///
    /// let names = ["pump", "fan"];
    /// let mut fig = Figure::new();
    /// let (x, y) = (fig.fit(scale::linear()), fig.fit(scale::linear()));
    /// fig.panel(0, 0).mark(
    ///     dots([(0.0, 1.0), (1.0, 3.0)], x, y)
    ///         .tip(move |i| vec![("machine".into(), names[i].into())]),
    /// );
    /// assert_eq!(fig.tip(0, 0, 1), [("machine".to_owned(), "fan".to_owned())]);
    /// ```
    #[must_use]
    pub fn tip(
        self,
        words: impl Fn(usize) -> Vec<(String, String)> + 'static,
    ) -> Self {
        Self {
            tip: Some(Box::new(words)),
            ..self
        }
    }
}

impl<'a, X: Position, Y: Position> Mark<'a> for Dots<'a, X, Y> {
    /// The points, and the values of `fill_by` and `size_by` to their
    /// handles; nothing when a channel's length differs from the points.
    fn fit(
        &self,
        fits: &mut Fits,
    ) {
        if self
            .error()
            .is_some()
        {
            return;
        }
        super::fit(&self.points, self.x, self.y, fits);
        self.color
            .report(self.swatch(), None, Alpha::OPAQUE, fits);
        if let Some(Ok(channel)) = &self.fill_by {
            channel.fit(fits);
        }
        if let Some(Ok(channel)) = &self.size_by {
            channel.fit(fits);
        }
    }

    /// The dot's symbol at every point placed on both scales, finite, with a
    /// color and a finite radius from its channels, and at most its radius
    /// outside the plot area (grown by a widget's overscan). Nothing is
    /// drawn when no point qualifies. Colored dots index a table of their
    /// distinct colors (8-bit, in first-seen order).
    ///
    /// Filled dots are one `Markers` command, sized ones stamping the symbol
    /// at unit radius at per-point radii. Outlined dots (hollow, or a line
    /// symbol) are one `Markers` command per distinct radius, each stamping
    /// the outline drawn at that radius, so it is equally wide on all.
    fn draw(
        &self,
        ctx: &Ctx<'_>,
        list: &mut List,
    ) {
        // One pass over the points into the command's own vectors: the
        // centers, and the radii and colors only when a channel sets them.
        let mut at: Vec<Point> = Vec::with_capacity(self.points.len());
        let mut sizes: Option<Vec<f64>> = self
            .size_by
            .is_some()
            .then(Vec::new);
        let mut fills: Option<Vec<Rgb>> = self
            .fill_by
            .is_some()
            .then(Vec::new);
        for dot in self.placed(ctx, ctx.view()) {
            at.push(dot.at);
            if let Some(sizes) = &mut sizes {
                sizes.push(dot.r);
            }
            if let Some(fills) = &mut fills {
                fills.push(
                    dot.fill
                        .expect("invariant: placed dots of fill_by have a color"),
                );
            }
        }
        if at.is_empty() {
            return;
        }
        let color = self
            .color
            .resolve(ctx);
        let shown = |c: Rgb| faded(c, self.opacity);
        if self.outlined() {
            let width = ctx
                .get_theme()
                .get_patch_width();
            let groups = match sizes {
                Some(sizes) => by_radius(at, &sizes, fills),
                None => vec![(self.radius(ctx), at, fills)],
            };
            for (r, at, fills) in groups {
                list.commands
                    .push(Command::Markers {
                        shape: outline(self.symbol, r, width),
                        at,
                        paint: zink_list::brush(shown(color)),
                        sizes: None,
                        paints: fills.map(|fills| {
                            paints(
                                fills
                                    .into_iter()
                                    .map(shown),
                            )
                        }),
                    });
            }
            return;
        }
        // Sized dots stamp a unit circle, followed as closely at their
        // largest radius as a plain dot's circle is.
        let (r, tolerance) = match &sizes {
            Some(sizes) => (
                1.0,
                TOLERANCE
                    / sizes
                        .iter()
                        .fold(1.0, |m: f64, r| m.max(r.abs())),
            ),
            None => (self.radius(ctx), TOLERANCE),
        };
        let paints = fills.map(|fills| {
            paints(
                fills
                    .into_iter()
                    .map(shown),
            )
        });
        list.commands
            .push(Command::Markers {
                shape: symbol_path(self.symbol, r, tolerance),
                at,
                paint: zink_list::brush(shown(color)),
                sizes,
                paints,
            });
    }

    /// Every point drawn in the plot area (not past it into an overscan),
    /// with its index in the data.
    fn hits(
        &self,
        ctx: &Ctx<'_>,
        sink: &mut hit::Sink,
    ) {
        for dot in self.placed(
            ctx,
            ctx.get_rect()
                .with_origin(Point::ORIGIN),
        ) {
            sink.push(dot.index, dot.at);
        }
    }

    fn tip(
        &self,
        index: usize,
    ) -> Vec<(String, String)> {
        told(self.tip.as_ref(), index)
    }

    /// A channel whose length differs from the points; collected data over
    /// 100,000 points; a fill key the palette lacks; keys outside a band or
    /// point domain.
    fn issues(
        &self,
        ctx: &Ctx<'_>,
        issues: &mut Vec<Issue>,
    ) {
        if let Some(error) = self.error() {
            issues.push(Issue::Mark {
                panel: ctx.get_panel(),
                mark: ctx.get_mark(),
                error: error.clone(),
            });
        }
        super::issues(&self.points, &self.color, ctx, issues);
        super::outside(&self.points, (self.x, self.y), ctx, issues);
    }
}

impl<X: Position, Y: Position> Dots<'_, X, Y> {
    /// Each dot's radius in px without `size_by`.
    fn radius(
        &self,
        ctx: &Ctx<'_>,
    ) -> f64 {
        cap(
            self.r.unwrap_or(
                ctx.get_theme()
                    .get_marker()
                    / 2.0,
            ),
            largest(ctx),
        )
    }

    /// Whether each dot is drawn as its symbol's outline: hollow, or a line
    /// symbol, which has no inside.
    fn outlined(&self) -> bool {
        self.hollow
            || self
                .symbol
                .is_open()
    }

    /// The legend swatch of the dot: a plain dot for a filled circle, else
    /// its symbol, hollow when outlined.
    fn swatch(&self) -> Swatch {
        if self.symbol == Symbol::Circle && !self.outlined() {
            Swatch::Dot
        } else {
            Swatch::Symbol {
                symbol: self.symbol,
                hollow: self.outlined(),
            }
        }
    }

    /// The error a channel keeps, `fill_by`'s first.
    fn error(&self) -> Option<&Error> {
        [
            self.fill_by
                .as_ref()
                .and_then(|c| c.as_ref().err()),
            self.size_by
                .as_ref()
                .and_then(|c| c.as_ref().err()),
        ]
        .into_iter()
        .flatten()
        .next()
    }

    /// Each dot drawn, in data order: placed on both scales, finite, with
    /// a color and a finite radius when its channels give them, and at
    /// most its radius outside `area` (in the panel's coordinates, the plot
    /// area or the view a widget grows it to). None when a channel keeps an
    /// error or a handle is of another figure.
    fn placed<'c>(
        &'c self,
        ctx: &Ctx<'_>,
        area: kurbo::Rect,
    ) -> impl Iterator<Item = Placed> + 'c {
        let scales = ctx
            .x(self.x)
            .zip(ctx.y(self.y));
        let r = self.radius(ctx);
        let most = largest(ctx);
        let slot = self
            .color
            .slot(ctx)
            .filter(|_| self.dodge);
        let along_y = scales
            .as_ref()
            .is_some_and(|(sx, sy)| sx.bandwidth() == 0.0 && sy.bandwidth() > 0.0);
        // Unjittered dots skip the hash: 0.5 + 0 × (u − 0.5) is 0.5.
        let share = move |i: usize| {
            if self.jitter == 0.0 {
                0.5
            } else {
                0.5 + self.jitter * (jitter(i) - 0.5)
            }
        };
        let count = if self
            .error()
            .is_some()
            || scales.is_none()
        {
            0
        } else {
            self.points.len()
        };
        let fills = self
            .fill_by
            .as_ref()
            .and_then(|c| c.as_ref().ok())
            .map(|c| c.resolve(ctx));
        let sizes = self
            .size_by
            .as_ref()
            .and_then(|c| c.as_ref().ok())
            .map(|c| c.resolve(ctx));
        self.points
            .iter()
            .enumerate()
            .take(count)
            .filter_map(move |(i, (a, b))| {
                let (sx, sy) = scales.as_ref()?;
                let fill = match &fills {
                    Some(fills) => Some(
                        fills
                            .get(i)
                            .copied()
                            .flatten()?,
                    ),
                    None => None,
                };
                let r = match &sizes {
                    Some(sizes) => cap(
                        sizes
                            .get(i)
                            .copied()
                            .flatten()?,
                        most,
                    ),
                    None => r,
                };
                let at = if along_y {
                    Point::new(at(sx, &a)?, across(sy, &b, slot, share(i))?)
                } else {
                    Point::new(across(sx, &a, slot, share(i))?, at(sy, &b)?)
                };
                within(area.inflate(r.abs(), r.abs()), at).then_some(Placed {
                    index: i,
                    at,
                    fill,
                    r,
                })
            })
    }
}

/// The guard band's reach, three times the plot area's larger side: a
/// dot that wide covers the band from anywhere it is drawn.
fn largest(ctx: &Ctx<'_>) -> f64 {
    let rect = ctx.get_rect();
    3.0 * rect
        .width()
        .abs()
        .max(rect.height().abs())
}

/// `r` at most `most` in magnitude, keeping its sign, so that its circle
/// is followed by a path of bounded length.
fn cap(
    r: f64,
    most: f64,
) -> f64 {
    if r.abs() > most { most.copysign(r) } else { r }
}

/// The paint table of `colors`, one per dot: their distinct 8-bit colors
/// in first-seen order, and each dot's index into it.
fn paints(colors: impl Iterator<Item = Rgb>) -> Paints {
    let mut seen: HashMap<[u8; 4], u32> = HashMap::new();
    let mut table: Vec<Brush> = Vec::new();
    let index = colors
        .map(|c| {
            *seen
                .entry(zink_list::channels(c))
                .or_insert_with(|| {
                    table.push(zink_list::brush(c));
                    u32::try_from(table.len() - 1)
                        .expect("invariant: fewer than 2^32 distinct colors")
                })
        })
        .collect();
    Paints { table, index }
}

/// Point `i`'s jitter in [0, 1): a splitmix64-style hash of its index,
/// the same on every run and platform.
fn jitter(i: usize) -> f64 {
    let mut z = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z ^= z >> 29;
    z = z.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z ^= z >> 32;
    (z >> 11) as f64 / (1_u64 << 53) as f64
}

/// `symbol` centered on the origin with the area of a circle of radius
/// `r`, its curves within `tolerance` px. A circle is kurbo's, as every dot
/// before symbols was drawn.
pub(crate) fn symbol_path(
    symbol: Symbol,
    r: f64,
    tolerance: f64,
) -> BezPath {
    if symbol == Symbol::Circle {
        kurbo::Circle::new(Point::ORIGIN, r).to_path(tolerance)
    } else {
        path::bez(|p| symbol.draw(PI * r * r, p))
    }
}

/// The outline of `symbol` at radius `r`, `width` px wide with round caps
/// and mitered corners, as a shape to fill.
fn outline(
    symbol: Symbol,
    r: f64,
    width: f64,
) -> BezPath {
    let style = kurbo::Stroke::new(width)
        .with_caps(Cap::Round)
        .with_join(Join::Miter);
    let path = symbol_path(symbol, r, TOLERANCE);
    kurbo::stroke(path, &style, &kurbo::StrokeOpts::default(), TOLERANCE)
}

/// The dots at `at` grouped by their radius in `sizes`, each group with its
/// colors from `fills`, in the order their radii first appear.
fn by_radius(
    at: Vec<Point>,
    sizes: &[f64],
    fills: Option<Vec<Rgb>>,
) -> Vec<(f64, Vec<Point>, Option<Vec<Rgb>>)> {
    let mut groups: Vec<(f64, Vec<Point>, Option<Vec<Rgb>>)> = Vec::new();
    let mut index: HashMap<u64, usize> = HashMap::new();
    for (i, (p, r)) in at
        .into_iter()
        .zip(sizes)
        .enumerate()
    {
        let g = *index
            .entry(r.to_bits())
            .or_insert_with(|| {
                groups.push((
                    *r,
                    Vec::new(),
                    fills
                        .as_ref()
                        .map(|_| Vec::new()),
                ));
                groups.len() - 1
            });
        groups[g].1.push(p);
        if let (Some(fills), Some(group)) = (&fills, &mut groups[g].2) {
            group.push(fills[i]);
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jitter_is_a_fixed_hash_of_the_index_in_the_unit_interval() {
        assert_eq!(jitter(0), 0.0);
        let first: Vec<f64> = (0..1000)
            .map(jitter)
            .collect();
        assert!(
            first
                .iter()
                .all(|j| (0.0..1.0).contains(j))
        );
        let mean = first
            .iter()
            .sum::<f64>()
            / 1000.0;
        assert!((mean - 0.5).abs() < 0.03, "{mean}");
        assert_eq!(
            first,
            (0..1000)
                .map(jitter)
                .collect::<Vec<_>>()
        );
        assert_eq!(format!("{:.12}", jitter(1)), format!("{:.12}", first[1]));
    }
}
