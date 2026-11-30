//! [`Rule`]: a line across the plot area at one value, or along a span of
//! it, and [`Place`], where along it its label sits.

use kurbo::{Point, Shape, Vec2};
use zink_d3::color::Rgb;
use zink_list::{Command, List};
use zink_text::{Anchor, Key, Style, Text, anchor};

use crate::check::Issue;
use crate::figure::Fits;
use crate::mark::rect::edge;
use crate::mark::{Ctx, Mark, at, clamped, dashes, faded, positive, stroke};
use crate::scale::{Kind, Position, ScaleRef};
use crate::theme::Theme;

/// A line across the plot area at one value of one scale: vertical for
/// [`rule_x`], horizontal for [`rule_y`], with an optional label beside it.
/// A [`span`](Rule::span) runs it between two values of the other axis
/// instead.
pub struct Rule<S: Position> {
    value: <S as Kind>::Domain,
    scale: ScaleRef<S>,
    along: Along,
    color: Option<Rgb>,
    opacity: f64,
    width: Option<f64>,
    dash: Vec<f64>,
    label: Option<Text>,
    place: Place,
    offset: Vec2,
    label_size: Option<f64>,
    span: Option<Box<dyn Ends>>,
}

impl<S: Position> std::fmt::Debug for Rule<S> {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        f.debug_struct("Rule")
            .finish_non_exhaustive()
    }
}

/// Where along a rule its label sits: at the start of the line (the bottom
/// of a vertical rule, the left end of a horizontal one), its middle, or its
/// end (the top, the right end), the default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Place {
    /// The bottom of a vertical rule, the left end of a horizontal one.
    Start,
    /// The middle of the line.
    Middle,
    /// The top of a vertical rule, the right end of a horizontal one.
    #[default]
    End,
}

/// The direction a rule's or a span's values are measured in.
#[derive(Clone, Copy)]
pub(super) enum Along {
    /// x values: a vertical line or band.
    X,
    /// y values: a horizontal line or band.
    Y,
}

/// A vertical line across the plot area at `value` of `x`.
pub fn rule_x<X: Position>(
    value: <X as Kind>::Domain,
    x: ScaleRef<X>,
) -> Rule<X> {
    Rule::new(value, x, Along::X)
}

/// A horizontal line across the plot area at `value` of `y`. Its value
/// enters fitting, so a fitted handle grows to show it.
///
/// ```
/// use zink_d3::scale;
/// use zink_d3::color::Rgb;
/// use zink_figure::Figure;
/// use zink_figure::mark::rule_y;
///
/// let mut fig = Figure::new();
/// let count = fig.fit(scale::linear());
/// fig.panel(0, 0).mark(
///     rule_y(20.0, count)
///         .dash([4.0, 3.0])
///         .color(Rgb::hex(0x262626))
///         .label("min. count"),
/// );
/// ```
pub fn rule_y<Y: Position>(
    value: <Y as Kind>::Domain,
    y: ScaleRef<Y>,
) -> Rule<Y> {
    Rule::new(value, y, Along::Y)
}

impl<S: Position> Rule<S> {
    /// A rule at `value` of `scale` along `along`, in the theme palette's
    /// first color and line width, solid, unlabeled.
    fn new(
        value: <S as Kind>::Domain,
        scale: ScaleRef<S>,
        along: Along,
    ) -> Self {
        Rule {
            value,
            scale,
            along,
            color: None,
            opacity: 1.0,
            width: None,
            dash: Vec::new(),
            label: None,
            place: Place::End,
            offset: Vec2::ZERO,
            label_size: None,
            span: None,
        }
    }

    /// The line's and the label's color; by default the theme palette's
    /// first.
    #[must_use]
    pub fn color(
        self,
        c: Rgb,
    ) -> Self {
        Self {
            color: Some(c),
            ..self
        }
    }

    /// The line's and the label's opacity, clamped to [0, 1], times their
    /// color's own; 1 by default. NaN leaves it as it was.
    ///
    /// ```
    /// use zink_d3::scale;
    /// use zink_figure::Figure;
    /// use zink_figure::mark::rule_x;
    ///
    /// let mut fig = Figure::new();
    /// let x = fig.fit(scale::linear());
    /// // A mark of the start, faint behind the data.
    /// fig.panel(0, 0).mark(rule_x(2.0, x).opacity(0.4).label("start"));
    /// ```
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

    /// The line's width in px; by default the theme's line width. A width
    /// that is not finite and positive leaves it as it was.
    #[must_use]
    pub fn width(
        self,
        px: f64,
    ) -> Self {
        Self {
            width: positive(px).or(self.width),
            ..self
        }
    }

    /// Dashes: on and off lengths in px, from the line's start. A pattern
    /// with a negative or non-finite length, or none longer than 0, leaves
    /// the line as it was.
    #[must_use]
    pub fn dash(
        self,
        pattern: impl IntoIterator<Item = f64>,
    ) -> Self {
        let dash = dashes(pattern).unwrap_or(self.dash);
        Self { dash, ..self }
    }

    /// Runs the line from `from` to `to` of `other`, the handle across it (x
    /// for a [`rule_y`], y for a [`rule_x`]), in place of across the whole
    /// plot area: a level that holds over part of the data. Both ends enter
    /// `other`'s fitting, as a rule's value enters its own, and neither is
    /// held. An end past the plot area stops the line at its edge; the label
    /// sits along the part drawn. A span `other` places nowhere, or wholly
    /// outside the plot area, draws nothing.
    ///
    /// ```
    /// use zink_d3::scale;
    /// use zink_figure::Figure;
    /// use zink_figure::mark::{line, rule_y};
    ///
    /// let mut fig = Figure::new();
    /// let (hz, db) = (fig.fit(scale::linear()), fig.fit(scale::linear()));
    /// // The floor of a hill from 40 to 60 Hz, named at its right end.
    /// fig.panel(0, 0)
    ///     .mark(line([(0.0, 1.0), (50.0, 9.0), (100.0, 2.0)], hz, db))
    ///     .mark(rule_y(3.0, db).span(hz, [40.0, 60.0]).label("floor"));
    /// ```
    #[must_use]
    pub fn span<T: Position>(
        self,
        other: ScaleRef<T>,
        [from, to]: [T::Domain; 2],
    ) -> Self {
        Self {
            span: Some(Box::new(Between {
                scale: other,
                ends: [from, to],
            })),
            ..self
        }
    }

    /// Text beside the line, at tick-label size unless
    /// [`label_size`](Rule::label_size) says otherwise, in the line's
    /// color: right of a vertical rule, above a horizontal one, at its top
    /// or right end unless [`label_at`](Rule::label_at) places it elsewhere.
    #[must_use]
    pub fn label(
        self,
        text: impl Into<Text>,
    ) -> Self {
        Self {
            label: Some(text.into()),
            ..self
        }
    }

    /// Where along the line the label sits; its end (the top or the right
    /// end) by default. A label at the start or end sits a tick pad in from
    /// the line's end.
    ///
    /// ```
    /// use zink_d3::scale;
    /// use zink_figure::Figure;
    /// use zink_figure::mark::{Place, rule_y};
    ///
    /// let mut fig = Figure::new();
    /// let y = fig.fit(scale::linear());
    /// fig.panel(0, 0).mark(rule_y(2.5, y).label("limit").label_at(Place::Start));
    /// ```
    #[must_use]
    pub fn label_at(
        self,
        place: Place,
    ) -> Self {
        Self { place, ..self }
    }

    /// Moves the label `dx` px right and `dy` px down from where
    /// [`label_at`](Rule::label_at) puts it, as a note's offset moves a
    /// note: a positive `dy` puts a horizontal rule's label below the line.
    /// An offset that is not finite leaves it as it was.
    #[must_use]
    pub fn label_offset(
        self,
        dx: f64,
        dy: f64,
    ) -> Self {
        let offset = Vec2::new(dx, dy);
        Self {
            offset: if offset.is_finite() {
                offset
            } else {
                self.offset
            },
            ..self
        }
    }

    /// The label's text size in px (typst's `pt`, as in a label's markup);
    /// by default the tick-label size, 11 pt. A size that is not finite and
    /// positive leaves it as it was.
    ///
    /// ```
    /// use zink_d3::scale;
    /// use zink_figure::Figure;
    /// use zink_figure::mark::rule_y;
    ///
    /// let mut fig = Figure::new();
    /// let y = fig.fit(scale::linear());
    /// fig.panel(0, 0).mark(rule_y(2.5, y).label("limit").label_size(9.0));
    /// ```
    #[must_use]
    pub fn label_size(
        self,
        px: f64,
    ) -> Self {
        Self {
            label_size: positive(px).or(self.label_size),
            ..self
        }
    }

    /// The label's key under `theme`, if the rule has a label.
    fn key(
        &self,
        theme: &Theme,
    ) -> Option<Key> {
        // Lines align as the label's box: by its start beside a vertical
        // rule, by where it sits along a horizontal one.
        let align = match (self.along, self.place) {
            (Along::X, _) | (Along::Y, Place::Start) => anchor::Horizontal::Start,
            (Along::Y, Place::Middle) => anchor::Horizontal::Middle,
            (Along::Y, Place::End) => anchor::Horizontal::End,
        };
        let text = self
            .label
            .as_ref()?;
        let style = theme.mark_label(align, self.ink(theme));
        let style = Style {
            size: self
                .label_size
                .unwrap_or(style.size),
            ..style
        };
        Some(Key::new(text, &style))
    }

    /// Where the line starts and ends along the other axis of `ctx`'s plot
    /// area, `side` px long, least first: all of it, or the part of it its
    /// span covers; `None` for a span that leaves nothing.
    fn reach(
        &self,
        ctx: &Ctx<'_>,
        side: f64,
    ) -> Option<[f64; 2]> {
        let Some(span) = &self.span else {
            return Some([0.0, side]);
        };
        span.place(ctx, self.along, side)
            .filter(|[lo, hi]| lo < hi)
    }

    /// The line's and the label's color under `theme`, at its opacity.
    fn ink(
        &self,
        theme: &Theme,
    ) -> Rgb {
        let color = self
            .color
            .unwrap_or_else(|| theme.get_color());
        faded(color, self.opacity)
    }
}

impl<'a, S: Position> Mark<'a> for Rule<S> {
    fn fit(
        &self,
        fits: &mut Fits,
    ) {
        fits.add(self.scale, &self.value);
        match self.along {
            Along::X => fits.across(self.scale),
            Along::Y => {}
        }
        if let Some(span) = &self.span {
            span.fit(fits, self.along);
        }
        if let Some(key) = self.key(fits.get_theme()) {
            fits.label(key);
        }
    }

    /// A stroke across the plot area (or its span, within it) and the
    /// label's runs, when the value is placed within half the line's width
    /// of the plot area; nothing otherwise. On raster targets the line
    /// covers whole device pixels.
    fn draw(
        &self,
        ctx: &Ctx<'_>,
        list: &mut List,
    ) {
        let theme = ctx.get_theme();
        let (w, h) = (
            ctx.get_rect()
                .width(),
            ctx.get_rect()
                .height(),
        );
        let width = self
            .width
            .unwrap_or(theme.get_line_width());
        let (pos, length, side) = match self.along {
            Along::X => (
                ctx.x(self.scale)
                    .and_then(|s| at(&s, &self.value)),
                w,
                h,
            ),
            Along::Y => (
                ctx.y(self.scale)
                    .and_then(|s| at(&s, &self.value)),
                h,
                w,
            ),
        };
        let Some(pos) = pos.filter(|p| (-width / 2.0..=length + width / 2.0).contains(p)) else {
            return;
        };
        let Some([lo, hi]) = self.reach(ctx, side) else {
            return;
        };
        let snap = ctx.snap();
        let (pos, width) = (snap.line(pos, width), snap.width(width));
        let pad = theme.tick_pad();
        let (line, label, corner) = match self.along {
            Along::X => {
                let (y, v) = match self.place {
                    Place::Start => (hi - pad, anchor::Vertical::Bottom),
                    Place::Middle => ((lo + hi) / 2.0, anchor::Vertical::Middle),
                    Place::End => (lo + pad, anchor::Vertical::Top),
                };
                (
                    kurbo::Line::new((pos, lo), (pos, hi)),
                    Point::new(pos + pad, y),
                    (anchor::Horizontal::Start, v),
                )
            }
            Along::Y => {
                let (x, across) = match self.place {
                    Place::Start => (lo + pad, anchor::Horizontal::Start),
                    Place::Middle => ((lo + hi) / 2.0, anchor::Horizontal::Middle),
                    Place::End => (hi - pad, anchor::Horizontal::End),
                };
                (
                    kurbo::Line::new((lo, pos), (hi, pos)),
                    Point::new(x, pos - pad),
                    (across, anchor::Vertical::Bottom),
                )
            }
        };
        list.commands
            .push(Command::Stroke {
                path: line.to_path(0.1),
                style: stroke(width, &self.dash),
                paint: zink_list::brush(self.ink(theme)),
            });
        if let Some(key) = self.key(theme)
            && let Some(shaped) = ctx.get_label(&key)
        {
            let (h, v) = corner;
            shaped.place(list, label + self.offset, Anchor { h, v }, 0.0);
        }
    }

    /// A value, or an end of its span, outside a band or point domain,
    /// which draws nothing.
    fn issues(
        &self,
        ctx: &Ctx<'_>,
        issues: &mut Vec<Issue>,
    ) {
        if ctx
            .scale(self.scale)
            .is_some_and(|s| {
                s.position(&self.value)
                    .is_none()
            })
        {
            issues.push(Issue::OutsideDomain {
                handle: self
                    .scale
                    .get_index(),
                count: 1,
            });
        }
        if let Some(span) = &self.span {
            span.issues(ctx, issues);
        }
    }
}

/// A rule's span: two values of a handle across the line, with the
/// handle's type erased.
trait Ends {
    /// Reports both ends to the handle's fitting, across the plot area for
    /// a horizontal rule (`along`), whose span is on x.
    fn fit(
        &self,
        fits: &mut Fits,
        along: Along,
    );

    /// The ends along the other axis of `ctx`'s plot area, `side` px long,
    /// clamped to it, least first; `None` for a handle of another figure or
    /// an end it places nowhere.
    fn place(
        &self,
        ctx: &Ctx<'_>,
        along: Along,
        side: f64,
    ) -> Option<[f64; 2]>;

    /// Ends outside the handle's band or point domain.
    fn issues(
        &self,
        ctx: &Ctx<'_>,
        issues: &mut Vec<Issue>,
    );
}

/// Two values of `scale`'s domain.
struct Between<T: Position> {
    scale: ScaleRef<T>,
    ends: [<T as Kind>::Domain; 2],
}

impl<T: Position> Ends for Between<T> {
    fn fit(
        &self,
        fits: &mut Fits,
        along: Along,
    ) {
        for v in &self.ends {
            fits.add(self.scale, v);
        }
        match along {
            Along::X => {}
            Along::Y => fits.across(self.scale),
        }
    }

    fn place(
        &self,
        ctx: &Ctx<'_>,
        along: Along,
        side: f64,
    ) -> Option<[f64; 2]> {
        let scale = match along {
            Along::X => ctx.y(self.scale)?,
            Along::Y => ctx.x(self.scale)?,
        };
        let [a, b] = [&self.ends[0], &self.ends[1]].map(|v| edge(&scale, v, [0.0, side]));
        let (a, b) = (a?, b?);
        Some([a.min(b), a.max(b)])
    }

    fn issues(
        &self,
        ctx: &Ctx<'_>,
        issues: &mut Vec<Issue>,
    ) {
        let Some(scale) = ctx.scale(self.scale) else {
            return;
        };
        let count = self
            .ends
            .iter()
            .filter(|v| {
                scale
                    .position(v)
                    .is_none()
            });
        super::outside_count(
            self.scale
                .get_index(),
            count.count(),
            issues,
        );
    }
}
