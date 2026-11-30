//! [`Labels`]: one axis's tick labels and title as text-cache keys, and
//! the boxes they take beside the axis.

use kurbo::{Rect, Vec2};
use zink_d3::axis::Orient;
use zink_d3::color::Rgb;
use zink_text::{Anchor, Key, Shaped, Text, anchor};

use crate::axis::{Draw, across};
use crate::figure::Resolved;
use crate::layout::{Obb, collide};
use crate::theme::Theme;

/// One axis's labels for a layout pass. It holds the axis's side and
/// color, and the keys of its tick labels (none when it is not labeled,
/// `None` for an empty label) with their ticks' absolute indices, how each
/// follows the one before it on a time axis, and their rotation. It also
/// holds which ticks the scale's format blanks, the line box its tick
/// labels share, its group labels, and the keys of its offset or
/// multiplier label and of its title, all set in that color.
#[derive(Clone)]
pub(crate) struct Labels {
    pub(super) orient: Orient,
    /// The tick labels' rotation, radians counter-clockwise; 0 unrotated.
    pub(super) angle: f64,
    pub(super) ink: Rgb,
    pub(super) tinted: bool,
    pub(super) ticks: Vec<Option<Key>>,
    pub(super) indices: Vec<i64>,
    pub(super) restarts: Vec<collide::Restart>,
    /// Which ticks have a label the scale's own format leaves empty (d3's
    /// log blanking), in tick order whether labeled or not. These are
    /// drawn as minor ticks.
    pub(super) minor: Vec<bool>,
    /// The text face's ascender and descender at the tick-label size.
    pub(super) line: [f64; 2],
    /// The group labels (`Axis::group`), in tick order.
    pub(super) groups: Vec<Group>,
    pub(super) notation: Option<Key>,
    pub(super) title: Option<Key>,
}

/// One group label: its key, and the first and last of the ticks it
/// names, as positions among the axis's ticks.
#[derive(Clone)]
pub(super) struct Group {
    pub(super) key: Key,
    pub(super) first: usize,
    pub(super) last: usize,
}

impl Labels {
    /// The labels of `axis` over the resolved scales for about `count`
    /// ticks, in `theme`'s styles, with the line box of `text`'s fonts.
    /// Without `labeled` there are no tick labels or offset label, and
    /// without `titled` no title.
    pub(crate) fn new<'a>(
        axis: &(dyn Draw<'a> + 'a),
        resolved: &Resolved,
        theme: &Theme,
        text: &zink_text::Cache,
        [labeled, titled]: [bool; 2],
        count: usize,
    ) -> Labels {
        let orient = axis.orient();
        let tint = axis.tint(resolved);
        let ink = tint.unwrap_or(theme.get_ink());
        let style = theme.tick_label(align(orient), ink);
        let texts = axis.texts(resolved, count);
        let groups = if labeled {
            runs(&axis.groups(resolved, count), &style)
        } else {
            Vec::new()
        };
        let blanking = !axis.formats();
        let minor = texts
            .iter()
            .map(|t| blanking && t.is_empty())
            .collect();
        let (ticks, indices, restarts) = if labeled {
            let keys = texts
                .into_iter()
                .map(|t| (!t.is_empty()).then(|| Key::new(&Text::from(t), &style)))
                .collect();
            let restarts = axis.restarts(resolved, count);
            (keys, axis.indices(resolved, count), restarts)
        } else {
            (Vec::new(), Vec::new(), Vec::new())
        };
        let notation = axis
            .notation(resolved, count)
            .filter(|_| labeled)
            .map(|t| Key::new(&Text::from(t), &theme.tick_label(notation(orient).h, ink)));
        let title = axis
            .title()
            .filter(|_| titled)
            .map(|t| Key::new(t, &theme.axis_label(ink)));
        Labels {
            orient,
            angle: axis
                .rotation()
                .to_radians(),
            ink,
            tinted: tint.is_some(),
            ticks,
            indices,
            restarts,
            minor,
            line: text
                .fonts()
                .line(theme.tick_text()),
            groups,
            notation,
            title,
        }
    }

    /// The side of the panel the axis is on.
    #[cfg(feature = "fonts")]
    pub(crate) fn orient(&self) -> Orient {
        self.orient
    }

    /// The title's key, when labeled with one.
    pub(crate) fn title(&self) -> Option<&Key> {
        self.title.as_ref()
    }

    /// Leaves the title undrawn, once its room is taken: another axis draws
    /// it for both.
    pub(crate) fn untitle(&mut self) {
        self.title = None;
    }

    /// Each tick label's tick's absolute index.
    pub(crate) fn indices(&self) -> &[i64] {
        &self.indices
    }

    /// How each tick label's tick follows the one before it on a time
    /// axis ([`Draw::restarts`]); empty for other axes.
    pub(crate) fn restarts(&self) -> &[collide::Restart] {
        &self.restarts
    }

    /// Every key, for the text cache's batch.
    pub(crate) fn keys(&self) -> impl Iterator<Item = &Key> {
        self.ticks
            .iter()
            .flatten()
            .chain(
                self.groups
                    .iter()
                    .map(|g| &g.key),
            )
            .chain(&self.notation)
            .chain(&self.title)
    }

    /// How far the axis reaches past its offset. That is its tick and, when
    /// labeled, the tick pad and its labels' extent across the axis (the
    /// widest advance beside a vertical axis, the tallest box under a
    /// horizontal one). Group labels add their row a tick pad further. A
    /// horizontal axis adds its offset or multiplier label a tick pad
    /// further, and a title adds the label pad and the title's ink height.
    pub(crate) fn thickness(
        &self,
        text: &zink_text::Cache,
        theme: &Theme,
    ) -> f64 {
        let mut thickness = theme.tick();
        if self
            .ticks
            .is_empty()
            && self.title.is_none()
        {
            return thickness;
        }
        thickness += theme.tick_pad() + self.extent(text) + self.grouped(text, theme);
        if across(self.orient) {
            thickness += self.raise(text, theme);
        }
        if let Some(title) = self
            .title
            .as_ref()
            .and_then(|key| get(text, key))
        {
            thickness += theme.label_pad() + ink(title);
        }
        thickness
    }

    /// The room the offset or multiplier label takes: a tick pad and its
    /// ink height (beyond the tick labels of a horizontal axis, above the
    /// top end of a vertical one); 0 without one.
    pub(crate) fn raise(
        &self,
        text: &zink_text::Cache,
        theme: &Theme,
    ) -> f64 {
        self.notation
            .as_ref()
            .and_then(|key| get(text, key))
            .map_or(0.0, |s| theme.tick_pad() + ink(s))
    }

    /// The room the group labels take past the tick labels: a tick pad and
    /// their extent across the axis (the line box's height under or over a
    /// horizontal axis, the widest advance beside a vertical one); 0
    /// without group labels.
    pub(super) fn grouped(
        &self,
        text: &zink_text::Cache,
        theme: &Theme,
    ) -> f64 {
        let shaped = self
            .groups
            .iter()
            .filter_map(|g| get(text, &g.key));
        let [ascender, descender] = self.line;
        let extent = if across(self.orient) {
            shaped
                .map(|_| ascender + descender)
                .fold(0.0, f64::max)
        } else {
            shaped
                .map(Shaped::get_width)
                .fold(0.0, f64::max)
        };
        if extent > 0.0 {
            theme.tick_pad() + extent
        } else {
            0.0
        }
    }

    /// The tick labels' extent across the axis: the widest advance beside
    /// a vertical axis, the tallest box under a horizontal one; 0 without
    /// labels.
    pub(super) fn extent(
        &self,
        text: &zink_text::Cache,
    ) -> f64 {
        let across = across(self.orient);
        shaped(text, &self.ticks)
            .flatten()
            .map(|s| {
                let b = self.bounds(s);
                if across { b.height() } else { b.width() }
            })
            .fold(0.0, f64::max)
    }

    /// Where tick label `shaped` has its first baseline, px below its
    /// anchor point (the end of its tick plus the tick pad; above it when
    /// negative). Rows share baselines through the text face's line box,
    /// as matplotlib places tick labels. Under a bottom axis the first
    /// baseline lies the ascender below the point, and over a top axis the
    /// last baseline lies the descender above it. Beside a vertical axis
    /// the box from the first line's ascender to the last line's descender
    /// is centered on the point.
    pub(super) fn baseline(
        &self,
        shaped: &Shaped,
    ) -> f64 {
        let [ascender, descender] = self.line;
        match self.orient {
            Orient::Bottom => ascender,
            Orient::Top => -descender - shaped.get_last(),
            Orient::Left | Orient::Right => (ascender - descender - shaped.get_last()) / 2.0,
        }
    }

    /// Tick label `shaped`'s axis-aligned box relative to its anchor point.
    /// For an unrotated label it spans its advance width, aligned by the
    /// axis's side, by its line box (the text face's ascender above its
    /// first baseline to its descender below the last) united with its
    /// ink. For a rotated label it is the bounding rectangle of its turned
    /// box ([`oriented`](Labels::oriented)).
    pub(crate) fn bounds(
        &self,
        shaped: &Shaped,
    ) -> Rect {
        if self.angle != 0.0 {
            return self
                .oriented(shaped)
                .aabb();
        }
        let [ascender, descender] = self.line;
        let width = shaped.get_width();
        let x0 = match align(self.orient) {
            anchor::Horizontal::Start => 0.0,
            anchor::Horizontal::Middle => -width / 2.0,
            anchor::Horizontal::End => -width,
        };
        let b = self.baseline(shaped);
        let top = (b - ascender).min(b - shaped.get_ascent());
        let bottom = (b + shaped.get_last() + descender).max(b + shaped.get_descent());
        Rect::new(x0, top, x0 + width, bottom)
    }

    /// Tick label `shaped`'s box relative to its anchor point, as
    /// collisions test it. For an unrotated label it is
    /// [`bounds`](Labels::bounds). For a rotated one it is its ink box
    /// (advance width by ink height) turned by the angle, with its bounding
    /// rectangle placed as matplotlib aligns a rotated label:
    ///
    /// - on a bottom axis, its top on the anchor, with its right edge there
    ///   for positive angles (the label ends at its tick, as
    ///   `autofmt_xdate`'s `ha="right"`) and its left edge for negative
    ///   ones;
    /// - on a top axis, mirrored: its bottom on the anchor, with its left
    ///   edge there for positive angles;
    /// - beside a left or right axis, ending or starting at the anchor and
    ///   centered on it vertically.
    pub(crate) fn oriented(
        &self,
        shaped: &Shaped,
    ) -> Obb {
        if self.angle == 0.0 {
            return Obb::rect(self.bounds(shaped));
        }
        self.turned(shaped) + self.origin(shaped)
    }

    /// Where rotated tick label `shaped` has its first baseline's left end
    /// relative to its anchor point (see [`oriented`](Labels::oriented)).
    pub(super) fn origin(
        &self,
        shaped: &Shaped,
    ) -> Vec2 {
        let aabb = self
            .turned(shaped)
            .aabb();
        let positive = self.angle > 0.0;
        let x = match (self.orient, positive) {
            (Orient::Bottom, true) | (Orient::Top, false) | (Orient::Left, _) => -aabb.x1,
            (Orient::Bottom, false) | (Orient::Top, true) | (Orient::Right, _) => -aabb.x0,
        };
        let y = match self.orient {
            Orient::Bottom => -aabb.y0,
            Orient::Top => -aabb.y1,
            Orient::Left | Orient::Right => -(aabb.y0 + aabb.y1) / 2.0,
        };
        Vec2::new(x, y)
    }

    /// Rotated tick label `shaped`'s ink box turned about its first
    /// baseline's left end.
    fn turned(
        &self,
        shaped: &Shaped,
    ) -> Obb {
        let ink = Rect::new(
            0.0,
            -shaped.get_ascent(),
            shaped.get_width(),
            shaped.get_descent(),
        );
        Obb::rotated(ink, self.angle)
    }

    /// How far the tick labels at `positions` (aligned with the ticks)
    /// reach past the two ends of a panel `length` px long, along the
    /// axis: [before its start, after its end] (left and right of a
    /// horizontal axis, above and below a vertical one).
    pub(crate) fn overhang(
        &self,
        positions: &[Option<f64>],
        length: f64,
        text: &zink_text::Cache,
    ) -> [f64; 2] {
        let across = across(self.orient);
        shaped(text, &self.ticks)
            .zip(positions)
            .filter_map(|(s, p)| Some((s?, (*p)?)))
            .fold([0.0, 0.0], |[before, after], (s, p)| {
                let b = self.bounds(s);
                let (low, high) = if across { (b.x0, b.x1) } else { (b.y0, b.y1) };
                [
                    before.max(-(p + low)),
                    after.max(p + high - length),
                ]
            })
    }

    /// How far the tick labels would reach past the two ends of the panel
    /// along the axis, wherever their ticks sit, as [before its start,
    /// after its end]. Each side is the most any label reaches before or
    /// after its tick, as if one sat at each end. An axis on a `Fit::Window`
    /// handle reserves this, so ticks sliding past the ends move no layout.
    pub(crate) fn reserve(
        &self,
        text: &zink_text::Cache,
    ) -> [f64; 2] {
        let across = across(self.orient);
        shaped(text, &self.ticks)
            .flatten()
            .fold([0.0, 0.0], |[before, after], s| {
                let b = self.bounds(s);
                let (low, high) = if across { (b.x0, b.x1) } else { (b.y0, b.y1) };
                [
                    before.max(-low),
                    after.max(high),
                ]
            })
    }
}

/// How a tick label aligns on the end of its tick plus the tick pad:
/// centered under or over a horizontal axis, ending left of a left axis and
/// starting right of a right one.
pub(crate) fn align(orient: Orient) -> anchor::Horizontal {
    match orient {
        Orient::Bottom | Orient::Top => anchor::Horizontal::Middle,
        Orient::Left => anchor::Horizontal::End,
        Orient::Right => anchor::Horizontal::Start,
    }
}

/// Where an axis's offset or multiplier label sits. On a horizontal axis
/// it is at the right end, beyond the tick labels. On a vertical axis it
/// is above the top end, over the plot area, starting at a left axis's
/// line or ending at a right one's.
pub(crate) fn notation(orient: Orient) -> Anchor {
    let (h, v) = match orient {
        Orient::Bottom => (anchor::Horizontal::End, anchor::Vertical::Top),
        Orient::Top | Orient::Right => (anchor::Horizontal::End, anchor::Vertical::Bottom),
        Orient::Left => (anchor::Horizontal::Start, anchor::Vertical::Bottom),
    };
    Anchor { h, v }
}

/// The group labels of ticks named `names`, in `style`: one for each run
/// of neighboring ticks with the same name. Ticks with an empty name
/// belong to no group.
fn runs(
    names: &[String],
    style: &zink_text::Style,
) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    let mut open: Option<&String> = None;
    for (i, name) in names
        .iter()
        .enumerate()
    {
        match groups.last_mut() {
            Some(group) if open == Some(name) => group.last = i,
            _ if name.is_empty() => {}
            _ => groups.push(Group {
                key: Key::new(&Text::from(name.as_str()), style),
                first: i,
                last: i,
            }),
        }
        open = (!name.is_empty()).then_some(name);
    }
    groups
}

/// The ink height of a shaped label.
fn ink(shaped: &Shaped) -> f64 {
    shaped.get_ascent() + shaped.get_descent()
}

/// Each key's shaped label; `None` for an empty label, or one typst
/// rejected or not cached.
fn shaped<'c>(
    text: &'c zink_text::Cache,
    keys: &'c [Option<Key>],
) -> impl Iterator<Item = Option<&'c Shaped>> {
    keys.iter()
        .map(|key| get(text, key.as_ref()?))
}

/// `key`'s shaped label; `None` when typst rejected it or it is not
/// cached.
pub(super) fn get<'c>(
    text: &'c zink_text::Cache,
    key: &Key,
) -> Option<&'c Shaped> {
    text.get(key)?.ok()
}
