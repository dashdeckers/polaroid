//! Legends: what an axis is to a position scale, a legend is to a palette.
//! A [`Legend`] is a value built once from an ordinal color handle and
//! placed in a figure [`Slot`] outside the grid
//! ([`Figure::legend`](crate::Figure::legend)) or in a corner of a panel
//! ([`Panel::legend`](crate::Panel::legend)), and one value may go in
//! both. Both places take any [`Guide`]: a legend, or a
//! [`Colorbar`](crate::colorbar::Colorbar) of a continuous or binned color
//! scale.
//!
//! ```
//! use zink_d3::scale;
//! use zink_palette::COLORBLIND;
//! use zink_figure::Figure;
//! use zink_figure::legend::{Inset, Slot, legend};
//!
//! let mut fig = Figure::new();
//! let color = fig.scale(scale::ordinal(["accel x", "accel z"], COLORBLIND));
//! let key = legend(color).title("source");
//! fig.panel(0, 0).legend(Inset::TopLeft, key.clone());
//! fig.legend(Slot::Bottom, key);
//! ```

mod block;
mod content;
mod entry;
mod frame;
mod guide;
mod inset;
pub(crate) mod keys;
mod slot;
mod swatch;

use std::any::Any;
use std::fmt::Display;

pub(crate) use block::Block;
pub(crate) use content::Content;
pub(crate) use entry::Entry;
pub use frame::Frame;
pub use guide::Guide;
pub(crate) use guide::{Erased, Stored};
pub use inset::Inset;
pub use slot::Slot;
pub use swatch::Swatch;
use zink_d3::color::Rgb;
use zink_d3::scale::Ordinal;
use zink_text::Text;

use crate::figure::{Remap, Resolved};
use crate::scale::ScaleRef;
use crate::theme::Theme;

/// A legend of an ordinal palette, under an optional title. It has one
/// entry per key of the domain, in domain order: a swatch in the key's
/// color beside the key's `Display` text. Each key's swatch stands for the
/// figure's marks drawn in its color. It is a square when one of them is
/// an area, ribbon, bar, histogram, density, span or rectangle, hatched as
/// the first hatched one is. Otherwise it is a line when one is a line,
/// dashed by the first on and off lengths of its dash, or else a dot (or
/// the dots' symbol) for dots. A key no mark uses gets a square.
/// [`glyph`](Legend::glyph) sets one swatch for every key. A figure-slot
/// legend that facets sharing scales bring once
/// ([`Figure::facet`](crate::Figure::facet)) lists the keys of every
/// facet's palette, each once, in the order first seen.
///
/// ```
/// use zink_d3::scale;
/// use zink_palette::COLORBLIND;
/// use zink_figure::Figure;
/// use zink_figure::legend::{Inset, legend};
/// use zink_figure::mark::{dots, line};
///
/// let mut fig = Figure::new();
/// let (x, y) = (fig.fit(scale::linear()), fig.fit(scale::linear()));
/// let color = fig.scale(scale::ordinal(["model", "measured"], COLORBLIND));
/// fig.panel(0, 0)
///     .mark(line([(0.0, 0.0), (1.0, 1.0)], x, y).stroke(color, "model"))
///     .mark(dots([(0.5, 0.6)], x, y).fill(color, "measured"))
///     // A line beside "model", a dot beside "measured".
///     .legend(Inset::TopLeft, legend(color));
/// ```
pub struct Legend<K> {
    palette: ScaleRef<Ordinal<K, Rgb>>,
    /// The palettes of the facets whose legend joined this one.
    joined: Vec<ScaleRef<Ordinal<K, Rgb>>>,
    title: Option<Text>,
    glyph: Option<Swatch>,
    label_size: Option<f64>,
    font: Option<&'static str>,
    frame: Option<Frame>,
}

impl<K> std::fmt::Debug for Legend<K> {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        f.debug_struct("Legend")
            .finish_non_exhaustive()
    }
}

impl<K> Clone for Legend<K> {
    fn clone(&self) -> Self {
        Legend {
            palette: self.palette,
            joined: self.joined.clone(),
            title: self.title.clone(),
            glyph: self.glyph,
            label_size: self.label_size,
            font: self.font,
            frame: self.frame,
        }
    }
}

/// A legend of `palette`'s keys.
#[must_use]
pub fn legend<K>(palette: ScaleRef<Ordinal<K, Rgb>>) -> Legend<K>
where
    K: PartialEq + Clone + Display + 'static,
{
    Legend {
        palette,
        joined: Vec::new(),
        title: None,
        glyph: None,
        label_size: None,
        font: None,
        frame: None,
    }
}

impl<K> Legend<K> {
    /// A title before the entries: left of a row, above a column.
    #[must_use]
    pub fn title(
        self,
        t: impl Into<Text>,
    ) -> Self {
        Legend {
            title: Some(t.into()),
            ..self
        }
    }

    /// What every entry shows in its key's color, a square, a dot, a symbol
    /// or a line, in place of the swatch of the key's marks.
    #[must_use]
    pub fn glyph(
        self,
        g: Swatch,
    ) -> Self {
        Legend {
            glyph: Some(g),
            ..self
        }
    }

    /// The entries' text size in px (typst's `pt`), as matplotlib's
    /// `legend(prop={"size": …})`; by default the tick-label size, 11 of
    /// the theme's pt (14.67 px at `Context::Notebook`). The legend's
    /// spacing is in em of this size, as matplotlib's is in its font size;
    /// the title keeps its own. A size that is not finite and positive
    /// leaves it as it was.
    ///
    /// ```
    /// use zink_d3::scale;
    /// use zink_palette::COLORBLIND;
    /// use zink_figure::Figure;
    /// use zink_figure::legend::{Frame, Inset, legend};
    ///
    /// let mut fig = Figure::new();
    /// let color = fig.scale(scale::ordinal(["FL", "FR"], COLORBLIND));
    /// let key = legend(color).label_size(6.5 * 4.0 / 3.0).frame(Frame::Round);
    /// fig.panel(0, 0).legend(Inset::TopLeft, key);
    /// ```
    #[must_use]
    pub fn label_size(
        self,
        px: f64,
    ) -> Self {
        Legend {
            label_size: (px.is_finite() && px > 0.0)
                .then_some(px)
                .or(self.label_size),
            ..self
        }
    }

    /// The legend's font family, its entries and title alike, as its name
    /// table gives it; the theme's ([`Theme::font`](crate::Theme::font))
    /// by default. In DejaVu Sans Mono, bundled with the `fonts` feature,
    /// padded names and counts line up while tick labels keep the theme's
    /// family. An empty name leaves it as it was.
    ///
    /// ```
    /// use zink_d3::scale;
    /// use zink_palette::COLORBLIND;
    /// use zink_figure::Figure;
    /// use zink_figure::legend::{Inset, legend};
    ///
    /// let mut fig = Figure::new();
    /// let color = fig.scale(scale::ordinal(["FL     12", "RR    340"], COLORBLIND));
    /// let key = legend(color).font("DejaVu Sans Mono").label_size(8.0);
    /// fig.panel(0, 0).legend(Inset::TopLeft, key);
    /// ```
    #[must_use]
    pub fn font(
        self,
        family: &'static str,
    ) -> Self {
        Legend {
            font: Some(family)
                .filter(|f| !f.is_empty())
                .or(self.font),
            ..self
        }
    }

    /// The box behind the legend, in a panel corner or a figure slot alike;
    /// [`Frame::Square`] in a corner and [`Frame::Off`] in a slot by
    /// default.
    #[must_use]
    pub fn frame(
        self,
        f: Frame,
    ) -> Self {
        Legend {
            frame: Some(f),
            ..self
        }
    }
}

impl<'a, K> Guide<'a> for Legend<K>
where
    K: PartialEq + Clone + Display + 'static,
{
    fn erase(self) -> Erased<'a> {
        Erased(Stored::Keys(Box::new(self)))
    }
}

/// A legend with its key type erased: what layout and drawing ask of it.
pub(crate) trait Draw {
    /// The handle it is drawn from.
    fn scale(&self) -> ScaleRef<()>;

    /// The entries over the resolved scales, in `theme`'s colors. For a
    /// legend of an ordinal palette, they are each key's color, text,
    /// swatch and the hatch of the marks filled with it, in domain order. A
    /// square's color takes the most opaque fill of its marks.
    fn entries(
        &self,
        resolved: &Resolved,
        theme: &Theme,
    ) -> Vec<Entry>;

    /// The title.
    fn title(&self) -> Option<&Text>;

    /// The entries' text size `.label_size(px)` set.
    fn label_size(&self) -> Option<f64> {
        None
    }

    /// The font family `.font(family)` set.
    fn font(&self) -> Option<&'static str> {
        None
    }

    /// The box `.frame(f)` set.
    fn frame(&self) -> Option<Frame> {
        None
    }

    /// Moves its handle to the table of the figure taking it in.
    fn remap(
        &mut self,
        _to: &Remap<'_>,
    ) {
    }

    /// The palettes whose keys it lists: its own, then those joined.
    fn palettes(&self) -> Vec<ScaleRef<()>> {
        vec![self.scale()]
    }

    /// Adds the keys of `other`, the same legend of another facet, after
    /// its own.
    fn join(
        &mut self,
        _other: &dyn Draw,
    ) {
    }
}

impl<K> Draw for Legend<K>
where
    K: PartialEq + Clone + Display + 'static,
{
    fn scale(&self) -> ScaleRef<()> {
        self.palette
            .erased()
    }

    fn entries(
        &self,
        resolved: &Resolved,
        _theme: &Theme,
    ) -> Vec<Entry> {
        let mut seen: Vec<&K> = Vec::new();
        let mut entries = Vec::new();
        for h in std::iter::once(&self.palette).chain(&self.joined) {
            let (Some(palette), Some(index)) = (resolved.get_scale(*h), resolved.position(*h))
            else {
                continue;
            };
            // A key an earlier palette listed keeps its first entry.
            for key in palette.get_domain() {
                if seen.contains(&key) {
                    continue;
                }
                seen.push(key);
                let is = |k: &dyn Any| k.downcast_ref::<K>() == Some(key);
                let glyph = self
                    .glyph
                    .or_else(|| resolved.glyph(index, is))
                    .unwrap_or_default();
                // A square repeats its marks' most opaque fill, a line its most opaque line.
                let shown = |c: Rgb| match glyph {
                    Swatch::Square | Swatch::Line { .. } => {
                        c.with_opacity(resolved.opacity(index, is, glyph, c.opacity))
                    }
                    Swatch::Dot | Swatch::Symbol { .. } => c,
                };
                entries.push(Entry {
                    color: palette
                        .apply(key)
                        .copied()
                        .map(shown),
                    label: key.to_string(),
                    glyph,
                    hatch: resolved
                        .hatch(index, is)
                        .cloned(),
                    size: None,
                });
            }
        }
        entries
    }

    fn title(&self) -> Option<&Text> {
        self.title.as_ref()
    }

    fn label_size(&self) -> Option<f64> {
        self.label_size
    }

    fn font(&self) -> Option<&'static str> {
        self.font
    }

    fn frame(&self) -> Option<Frame> {
        self.frame
    }

    fn remap(
        &mut self,
        to: &Remap<'_>,
    ) {
        self.palette = to.apply(self.palette);
        for h in &mut self.joined {
            *h = to.apply(*h);
        }
    }

    fn palettes(&self) -> Vec<ScaleRef<()>> {
        let joined = self
            .joined
            .iter()
            .map(|h| h.erased());
        std::iter::once(
            self.palette
                .erased(),
        )
        .chain(joined)
        .collect()
    }

    fn join(
        &mut self,
        other: &dyn Draw,
    ) {
        let palettes = other
            .palettes()
            .into_iter()
            .map(ScaleRef::cast);
        self.joined
            .extend(palettes);
    }
}
