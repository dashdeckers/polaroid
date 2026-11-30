//! [`Theme`]: the sizes, colors and domain rule a figure is drawn with.

use zink_d3::color::Rgb;
use zink_text::anchor;

use crate::theme::{Context, Domains, Style};

/// px per pt: the CSS ratio.
const PX_PER_PT: f64 = 4.0 / 3.0;

/// seaborn's ".15": text, tick labels, tick marks and, in the white
/// styles, axis lines.
const INK: Rgb = Rgb::hex(0x262626);

/// What a mark whose key its palette lacks is drawn in: seaborn's gray
/// (the colorblind palette's eighth color).
const GRAY: Rgb = Rgb::hex(0x949494);

/// The sizes, colors and domain rule a figure is drawn with: seaborn
/// 0.13.2's split of a [`Style`], a [`Context`] that scales every size, a
/// font scale for text alone, a palette and [`Domains`]. Sizes are
/// seaborn's `plotting_context` values in points at 4/3 px per pt, times
/// the context's factor (text also times the font scale):
///
/// | Setting | pt at notebook |
/// | --- | --- |
/// | text, axis labels, panel titles, notes | 12 |
/// | tick labels, legend entries (`em`) | 11 |
/// | legend titles | 12 |
/// | figure title | 14.4 (matplotlib's `large`) |
/// | axis lines and major ticks: width | 1.25 |
/// | grid lines: width | 1 |
/// | lines and rules: width | 1.5 |
/// | outlines of bars and rects: width | 1 |
/// | major ticks: length | 6 |
/// | minor ticks: length / width | 4 / 1 |
/// | markers: diameter | 6 |
/// | pads: tick label, axis label, title | 3.5, 4, 6 |
///
/// Fields are private and set by builders only. A builder given input it
/// rejects leaves the theme as it was: there is no theme error type.
///
/// ```
/// use zink_figure::Theme;
/// use zink_figure::theme::{Context, Domains, Style, palette};
///
/// assert_eq!(
///     Theme::default(),
///     Theme::seaborn(Style::Ticks, Context::Notebook)
///         .palette(palette::COLORBLIND)
///         .domains(Domains::Margin(0.05)),
/// );
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    /// Colors, and which decorations are drawn.
    style: Style,
    /// The factor every size is multiplied by.
    context: Context,
    /// The factor text alone is multiplied by.
    font_scale: f64,
    /// The palette, whose first color marks without a key take.
    palette: Vec<Rgb>,
    /// How fitted domains end.
    domains: Domains,
    /// The color of text, tick labels, tick marks and the white styles'
    /// axis lines.
    ink: Rgb,
    /// The color behind the whole figure.
    background: Rgb,
    /// The color behind each plot area, in place of the style's.
    panel: Option<Rgb>,
    /// The font family of all text, in place of the fonts' fallback order.
    font: Option<&'static str>,
    /// The font family of `raw` markup, in place of typst's.
    mono: Option<&'static str>,
    /// The length and width of major tick marks, px, in place of the
    /// context's.
    ticks: [Option<f64>; 2],
}

impl Default for Theme {
    /// seaborn's `ticks` style at `notebook` size with the colorblind
    /// palette and 5% margins: tick labels 11 pt, axis labels and titles
    /// 12 pt, the figure title 14.4 pt, ink `#262626` for text, ticks and
    /// axis lines, white panels and figure, no grid; lines 1.5 pt wide,
    /// markers 6 pt across.
    fn default() -> Self {
        Theme::seaborn(Style::Ticks, Context::Notebook)
    }
}

impl Theme {
    /// seaborn's `style` at `context`, with the colorblind palette, 5%
    /// margins, the ink `#262626` and a white figure.
    #[must_use]
    pub fn seaborn(
        style: Style,
        context: Context,
    ) -> Self {
        Theme {
            style,
            context,
            font_scale: 1.0,
            palette: zink_palette::COLORBLIND.to_vec(),
            domains: Domains::Margin(0.05),
            ink: INK,
            background: Rgb::hex(0xffffff),
            panel: None,
            font: None,
            mono: None,
            ticks: [None; 2],
        }
    }

    /// The palette marks without a key are drawn from (its first color);
    /// the colors are copied. An empty palette, or one with a color whose
    /// channels or opacity are not finite, leaves the theme as it was.
    ///
    /// ```
    /// use zink_d3::color::Rgb;
    /// use zink_figure::Theme;
    /// use zink_figure::theme::palette;
    ///
    /// let mine = vec![Rgb::hex(0x336699)];
    /// let _ = Theme::default().palette(palette::DEEP).palette(&mine);
    /// assert_eq!(Theme::default().palette(Vec::<Rgb>::new()), Theme::default());
    /// ```
    #[must_use]
    pub fn palette(
        self,
        colors: impl AsRef<[Rgb]>,
    ) -> Self {
        let colors = colors.as_ref();
        if colors.is_empty()
            || !colors
                .iter()
                .copied()
                .all(finite)
        {
            return self;
        }
        Theme {
            palette: colors.to_vec(),
            ..self
        }
    }

    /// Scales text only, by `k`: tick labels, axis labels, titles, legends
    /// and notes, and with them the `em` lengths of gaps; line widths,
    /// tick sizes and pads stay. A `k` that is not finite and positive
    /// leaves the theme as it was.
    #[must_use]
    pub fn font_scale(
        self,
        k: f64,
    ) -> Self {
        if k.is_finite() && k > 0.0 {
            Theme {
                font_scale: k,
                ..self
            }
        } else {
            self
        }
    }

    /// How fitted continuous and time domains end: margins or nice
    /// values. `Domains::Margin(m)` with `m` outside [0, 0.5) leaves the
    /// theme as it was.
    #[must_use]
    pub fn domains(
        self,
        d: Domains,
    ) -> Self {
        match d {
            Domains::Margin(m) if !(0.0..0.5).contains(&m) => self,
            Domains::Margin(_) | Domains::Nice => Theme { domains: d, ..self },
        }
    }

    /// Text, tick labels, tick marks and the white styles' axis lines in
    /// `c`, by default seaborn's ".15", `#262626`. The iced widget draws
    /// its crosshair and highlight in it. A color with a channel or an
    /// opacity that is not finite leaves the theme as it was.
    ///
    /// ```
    /// use zink_d3::color::Rgb;
    /// use zink_figure::Theme;
    ///
    /// let red = Rgb::hex(0xff0000);
    /// assert_eq!(Theme::default().ink(red).get_ink(), red);
    /// assert_eq!(Theme::default().ink(Rgb::new(f64::NAN, 0.0, 0.0)), Theme::default());
    /// ```
    #[must_use]
    pub fn ink(
        self,
        c: Rgb,
    ) -> Self {
        if finite(c) {
            Theme { ink: c, ..self }
        } else {
            self
        }
    }

    /// The color behind the whole figure, `c`, at any opacity. Under a
    /// translucent background, what the figure is drawn over shows through,
    /// such as an app's own background under the iced widget. White by
    /// default. A color with a channel or an opacity that is not finite
    /// leaves the theme as it was.
    #[must_use]
    pub fn background(
        self,
        c: Rgb,
    ) -> Self {
        if finite(c) {
            Theme {
                background: c,
                ..self
            }
        } else {
            self
        }
    }

    /// The color behind each plot area, `c`, at any opacity, in place of
    /// the style's (white, or seaborn's gray-blue in the dark styles).
    /// With [`background`](Theme::background) and [`ink`](Theme::ink) it
    /// makes a dark figure. Grid lines and axis lines keep the style's
    /// colors. A color with a channel or an opacity that is not finite
    /// leaves the theme as it was.
    ///
    /// ```
    /// use zink_d3::color::Rgb;
    /// use zink_figure::Theme;
    ///
    /// let night = Rgb::hex(0x1f2430);
    /// let theme = Theme::default()
    ///     .background(night)
    ///     .panel(night)
    ///     .ink(Rgb::hex(0xd9dee7));
    /// assert_eq!(theme.get_panel(), night);
    /// ```
    #[must_use]
    pub fn panel(
        self,
        c: Rgb,
    ) -> Self {
        if finite(c) {
            Theme {
                panel: Some(c),
                ..self
            }
        } else {
            self
        }
    }

    /// Sets all text in font family `family`, as its name table gives it:
    /// tick labels, axis labels, titles, legends, notes and rule labels. A
    /// note or a span may name its own. By default text takes the fonts'
    /// fallback order, which starts with DejaVu Sans (`zink_fonts::SANS`)
    /// when the fonts are the bundled ones; characters the family lacks
    /// fall back as typst does. An empty name leaves the theme as it was.
    ///
    /// ```
    /// use zink_figure::Theme;
    ///
    /// let mono = Theme::default().font("DejaVu Sans Mono");
    /// assert_ne!(mono, Theme::default());
    /// assert_eq!(Theme::default().font(""), Theme::default());
    /// ```
    #[must_use]
    pub fn font(
        self,
        family: &'static str,
    ) -> Self {
        if family.is_empty() {
            self
        } else {
            Theme {
                font: Some(family),
                ..self
            }
        }
    }

    /// Sets `raw` markup (typst's monospaced text, `` `x` `` in a label's
    /// markup) in font family `family`. By default it is typst's own, DejaVu
    /// Sans Mono (`zink_fonts::MONO`), bundled with the `fonts` feature.
    /// An empty name leaves the theme as it was.
    #[must_use]
    pub fn mono(
        self,
        family: &'static str,
    ) -> Self {
        if family.is_empty() {
            self
        } else {
            Theme {
                mono: Some(family),
                ..self
            }
        }
    }

    /// The length of major tick marks in px at any context, in place of the
    /// context's (6 pt at notebook); matplotlib's default is 3.5 pt. Tick
    /// labels sit a tick pad past it, and minor ticks take 2/3 of it. A
    /// length that is not finite and 0 or more leaves the theme as it was.
    ///
    /// ```
    /// use zink_figure::Theme;
    ///
    /// // matplotlib's ticks, at 4/3 px per pt.
    /// let pt = 4.0 / 3.0;
    /// let theme = Theme::default().tick_length(3.5 * pt).tick_width(0.8 * pt);
    /// assert_ne!(theme, Theme::default());
    /// assert_eq!(Theme::default().tick_length(f64::NAN), Theme::default());
    /// ```
    #[must_use]
    pub fn tick_length(
        self,
        px: f64,
    ) -> Self {
        if px.is_finite() && px >= 0.0 {
            Theme {
                ticks: [Some(px), self.ticks[1]],
                ..self
            }
        } else {
            self
        }
    }

    /// The width of major tick marks in px at any context, in place of the
    /// context's (1.25 pt at notebook); matplotlib's default is 0.8 pt.
    /// Minor ticks take 0.8 of it. A width that is not finite and positive
    /// leaves the theme as it was.
    #[must_use]
    pub fn tick_width(
        self,
        px: f64,
    ) -> Self {
        if px.is_finite() && px > 0.0 {
            Theme {
                ticks: [self.ticks[0], Some(px)],
                ..self
            }
        } else {
            self
        }
    }

    /// The color of text, tick labels, tick marks and the white styles'
    /// axis lines.
    #[must_use]
    pub fn get_ink(&self) -> Rgb {
        self.ink
    }

    /// The color behind the whole figure.
    #[must_use]
    pub fn get_background(&self) -> Rgb {
        self.background
    }

    /// The width of axis lines and borders: 1.25 pt.
    pub(crate) fn axis_width(&self) -> f64 {
        self.pt(1.25)
    }

    /// Major ticks' width: 1.25 pt, or as [`tick_width`](Theme::tick_width)
    /// set it.
    pub(crate) fn major_width(&self) -> f64 {
        self.ticks[1].unwrap_or_else(|| self.pt(1.25))
    }

    /// Grid lines' width: 1 pt.
    pub(crate) fn grid_width(&self) -> f64 {
        self.pt(1.0)
    }

    /// Axis lines' color; `None` in the styles that draw none.
    pub(crate) fn edge(&self) -> Option<Rgb> {
        self.style
            .edge(self.ink)
    }

    /// Grid lines' color; `None` in the styles without a grid.
    pub(crate) fn grid(&self) -> Option<Rgb> {
        self.style.grid()
    }

    /// Whether tick marks are drawn (the ticks style); without them tick
    /// labels keep their distance from the axis.
    pub(crate) fn ticks(&self) -> bool {
        self.style.ticks()
    }

    /// The color behind each plot area: the one [`panel`](Theme::panel)
    /// set, or the style's.
    #[must_use]
    pub fn get_panel(&self) -> Rgb {
        self.panel
            .unwrap_or_else(|| self.style.panel())
    }

    /// The size of tick labels: 11 pt.
    pub(crate) fn tick_text(&self) -> f64 {
        self.text(11.0)
    }

    /// The size of axis labels, panel titles and notes: 12 pt.
    pub(crate) fn label_text(&self) -> f64 {
        self.text(12.0)
    }

    /// The size of the figure title: matplotlib's `large`, 1.2 × 12 pt.
    pub(crate) fn figure_title_text(&self) -> f64 {
        self.text(14.4)
    }

    /// What `em` lengths are multiples of: the tick-label size.
    pub(crate) fn em(&self) -> f64 {
        self.tick_text()
    }

    /// The length of tick marks: 6 pt, or as
    /// [`tick_length`](Theme::tick_length) set it; the room they take
    /// whether drawn or not.
    pub(crate) fn tick(&self) -> f64 {
        self.ticks[0].unwrap_or_else(|| self.pt(6.0))
    }

    /// The length of minor ticks, and of ticks whose label the scale's
    /// format leaves empty: 4 pt, or 2/3 of a set tick length.
    pub(crate) fn minor_tick(&self) -> f64 {
        self.ticks[0].map_or_else(|| self.pt(4.0), |px| px * 4.0 / 6.0)
    }

    /// Minor ticks' width: 1 pt, or 0.8 of a set tick width.
    pub(crate) fn minor_width(&self) -> f64 {
        self.ticks[1].map_or_else(|| self.pt(1.0), |px| px * 0.8)
    }

    /// The gap between a tick and its label: 3.5 pt.
    pub(crate) fn tick_pad(&self) -> f64 {
        self.pt(3.5)
    }

    /// The gap between tick labels and the axis label: 4 pt.
    pub(crate) fn label_pad(&self) -> f64 {
        self.pt(4.0)
    }

    /// The gap below a title: 6 pt.
    pub(crate) fn title_pad(&self) -> f64 {
        self.pt(6.0)
    }

    /// How fitted continuous and time domains end.
    pub(crate) fn get_domains(&self) -> Domains {
        self.domains
    }

    /// The width lines and rules are stroked at, px: 1.5 pt at this
    /// context. A custom mark that draws lines, whiskers or error bars
    /// strokes them at this width to match the line and rule marks.
    #[must_use]
    pub fn get_line_width(&self) -> f64 {
        self.pt(1.5)
    }

    /// The width outlines of filled shapes are stroked at, px: 1 pt at this
    /// context, seaborn's `patch.linewidth`. A custom mark that outlines
    /// boxes or bars strokes their edges at this width, as the rect mark
    /// does.
    #[must_use]
    pub fn get_patch_width(&self) -> f64 {
        self.pt(1.0)
    }

    /// The width a density's outline is stroked at, px: 0.75 pt at this
    /// context. A custom mark that outlines a filled curve (a violin, a
    /// ridge) strokes it at this width to match the density marks.
    #[must_use]
    pub fn get_density_width(&self) -> f64 {
        self.pt(0.75)
    }

    /// A marker's diameter, px: 6 pt at this context. A custom mark that
    /// draws points (fliers, means) sizes them by it, as dots without a
    /// radius are.
    #[must_use]
    pub fn get_marker(&self) -> f64 {
        self.pt(6.0)
    }

    /// The palette's first color. A custom mark without a key draws in it,
    /// as every built-in mark does.
    #[must_use]
    pub fn get_color(&self) -> Rgb {
        *self
            .palette
            .first()
            .expect("invariant: a theme's palette is not empty")
    }

    /// The palette, in order. A custom chart that colors series by key
    /// builds its ordinal scale over them from it, as the helpers' presets
    /// do (`scale::ordinal(keys, theme.get_palette().to_vec())`).
    #[must_use]
    pub fn get_palette(&self) -> &[Rgb] {
        &self.palette
    }

    /// seaborn's gray, `#949494`. A custom mark whose key its palette lacks
    /// draws in it, as the built-in marks do (and
    /// [`Figure::check`](crate::Figure::check) reports the key).
    #[must_use]
    pub fn get_gray(&self) -> Rgb {
        GRAY
    }

    /// A tick label's style: its lines aligned by `align`, in `fill`.
    pub(crate) fn tick_label(
        &self,
        align: anchor::Horizontal,
        fill: Rgb,
    ) -> zink_text::Style {
        self.style(self.tick_text(), align, fill)
    }

    /// An axis label's style: centered lines in `fill`.
    pub(crate) fn axis_label(
        &self,
        fill: Rgb,
    ) -> zink_text::Style {
        self.style(self.label_text(), anchor::Horizontal::Middle, fill)
    }

    /// A panel title's style: centered lines in ink.
    pub(crate) fn title(&self) -> zink_text::Style {
        self.style(self.label_text(), anchor::Horizontal::Middle, self.ink)
    }

    /// A mark's label (a rule's): tick-label size, its lines aligned by
    /// `align`, in `fill`.
    pub(crate) fn mark_label(
        &self,
        align: anchor::Horizontal,
        fill: Rgb,
    ) -> zink_text::Style {
        self.style(self.tick_text(), align, fill)
    }

    /// A note's text: the axis-label size (matplotlib's `font.size` at
    /// seaborn's notebook, 12 pt), its lines aligned by `align`, in `fill`.
    pub(crate) fn note(
        &self,
        align: anchor::Horizontal,
        fill: Rgb,
    ) -> zink_text::Style {
        self.style(self.label_text(), align, fill)
    }

    /// A legend entry's label: tick-label size (matplotlib's
    /// `legend.fontsize` at seaborn's notebook, 11 pt), in ink.
    pub(crate) fn legend_label(&self) -> zink_text::Style {
        self.style(self.tick_text(), anchor::Horizontal::Start, self.ink)
    }

    /// A legend's title: 12 pt (`legend.title_fontsize`), centered lines in
    /// ink.
    pub(crate) fn legend_title(&self) -> zink_text::Style {
        self.style(self.label_text(), anchor::Horizontal::Middle, self.ink)
    }

    /// The color behind an inset legend: the panel's color at matplotlib's
    /// `legend.framealpha`, 0.8.
    pub(crate) fn legend_face(&self) -> Rgb {
        self.get_panel()
            .with_opacity(0.8)
    }

    /// The color of an inset legend's edge: matplotlib's
    /// `legend.edgecolor`, gray 0.8.
    pub(crate) fn legend_edge(&self) -> Rgb {
        Rgb::hex(0xcccccc)
    }

    /// The figure title's style: centered lines in ink.
    pub(crate) fn figure_title(&self) -> zink_text::Style {
        self.style(
            self.figure_title_text(),
            anchor::Horizontal::Middle,
            self.ink,
        )
    }

    /// `v` pt at this context, in px.
    pub(crate) fn pt(
        &self,
        v: f64,
    ) -> f64 {
        v * PX_PER_PT
            * self
                .context
                .get_scale()
    }

    /// `v` pt of text at this context and font scale, in px.
    fn text(
        &self,
        v: f64,
    ) -> f64 {
        self.pt(v) * self.font_scale
    }

    /// Regular text in the theme's family of `size` px in `fill`, its
    /// lines aligned by `align`.
    fn style(
        &self,
        size: f64,
        align: anchor::Horizontal,
        fill: Rgb,
    ) -> zink_text::Style {
        zink_text::Style {
            font: self.font,
            mono: self.mono,
            size,
            bold: false,
            fill,
            align,
        }
    }
}

/// Whether every channel and the opacity of `c` are finite.
fn finite(c: Rgb) -> bool {
    [c.r, c.g, c.b, c.opacity]
        .iter()
        .all(|v| v.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::em;

    /// `a` within 1e-9 of `b`.
    fn close(
        a: f64,
        b: f64,
    ) -> bool {
        (a - b).abs() < 1e-9
    }

    /// `px` in pt.
    fn pt(px: f64) -> f64 {
        px / PX_PER_PT
    }

    /// Every size the tables set, in pt: text, tick labels (and legend
    /// entries), legend titles, the figure title; axis line, grid, line,
    /// patch edge, major tick and minor tick widths; major and minor tick
    /// sizes; the marker.
    fn sizes(theme: &Theme) -> [f64; 13] {
        [
            theme.label_text(),
            theme.tick_text(),
            theme
                .legend_title()
                .size,
            theme.figure_title_text(),
            theme.axis_width(),
            theme.grid_width(),
            theme.get_line_width(),
            theme.get_patch_width(),
            theme.major_width(),
            theme.minor_width(),
            theme.tick(),
            theme.minor_tick(),
            theme.get_marker(),
        ]
        .map(pt)
    }

    #[test]
    fn every_size_is_seaborns_notebook_value_times_the_context() {
        let notebook = [
            12.0, 11.0, 12.0, 14.4, 1.25, 1.0, 1.5, 1.0, 1.25, 1.0, 6.0, 4.0, 6.0,
        ];
        for context in [
            Context::Paper,
            Context::Notebook,
            Context::Talk,
            Context::Poster,
        ] {
            let theme = Theme::seaborn(Style::Ticks, context);
            let k = context.get_scale();
            for (got, want) in sizes(&theme)
                .into_iter()
                .zip(notebook)
            {
                assert!(
                    close(got, want * k),
                    "{context:?}: {got} against {}",
                    want * k
                );
            }
            assert!(close(theme.em(), theme.tick_text()));
            let pads = [
                theme.tick_pad(),
                theme.label_pad(),
                theme.title_pad(),
            ]
            .map(pt);
            assert!(close(pads[0], 3.5 * k) && close(pads[1], 4.0 * k) && close(pads[2], 6.0 * k));
        }
    }

    #[test]
    fn the_spot_rows_of_the_contexts() {
        let talk = Theme::seaborn(Style::Ticks, Context::Talk);
        assert!(close(talk.tick_text(), 22.0), "{}", talk.tick_text());
        let paper = Theme::seaborn(Style::Ticks, Context::Paper);
        assert!(close(pt(paper.get_line_width()), 1.2) && close(pt(paper.tick()), 4.8));
        let poster = Theme::seaborn(Style::Ticks, Context::Poster);
        assert!(close(pt(poster.label_text()), 24.0) && close(pt(poster.axis_width()), 2.5));
    }

    #[test]
    fn the_font_scale_scales_text_alone() {
        let base = Theme::default();
        let scaled = Theme::default().font_scale(1.1);
        assert!(
            close(pt(scaled.tick_text()), 12.1),
            "{}",
            pt(scaled.tick_text())
        );
        assert!(close(scaled.em(), scaled.tick_text()));
        let text = |t: &Theme| {
            [
                t.label_text(),
                t.tick_text(),
                t.legend_title()
                    .size,
                t.figure_title_text(),
            ]
        };
        for (s, b) in text(&scaled)
            .into_iter()
            .zip(text(&base))
        {
            assert!(close(s, 1.1 * b));
        }
        assert_eq!(sizes(&scaled)[4..], sizes(&base)[4..]);
        let pads = |t: &Theme| {
            [
                t.tick_pad(),
                t.label_pad(),
                t.title_pad(),
            ]
        };
        assert_eq!(pads(&scaled), pads(&base));
    }

    #[test]
    fn styles_set_the_panel_axis_lines_grid_and_tick_marks() {
        let white = Rgb::hex(0xffffff);
        let gray = Rgb::hex(0xcccccc);
        let dark = Rgb::hex(0xeaeaf2);
        let rows = [
            (Style::DarkGrid, dark, None, Some(white), false),
            (Style::WhiteGrid, white, Some(gray), Some(gray), false),
            (Style::Dark, dark, None, None, false),
            (Style::White, white, Some(INK), None, false),
            (Style::Ticks, white, Some(INK), None, true),
        ];
        for (style, panel, edge, grid, ticks) in rows {
            let theme = Theme::seaborn(style, Context::Notebook);
            assert_eq!(
                (theme.get_panel(), theme.edge(), theme.grid(), theme.ticks()),
                (panel, edge, grid, ticks),
                "{style:?}"
            );
            assert_eq!(
                (theme.get_ink(), theme.get_background()),
                (INK, white),
                "{style:?}"
            );
            // Tick marks or not, labels keep their distance.
            assert!(close(theme.tick(), 8.0));
        }
    }

    #[test]
    fn default_theme_sizes() {
        let theme = Theme::default();
        assert!(
            close(theme.tick_text(), 44.0 / 3.0),
            "{}",
            theme.tick_text()
        );
        assert_eq!(format!("{:.3}", theme.em()), "14.667");
        let gap = em(1.6).to_px(theme.em());
        assert_eq!(format!("{gap:.3}"), "23.467");
        assert!(close(theme.label_text(), 16.0));
        assert!(close(theme.figure_title_text(), 19.2));
        let pads = [
            theme.tick(),
            theme.tick_pad(),
            theme.label_pad(),
        ];
        assert_eq!(pads.map(|v| format!("{v:.3}")), ["8.000", "4.667", "5.333"]);
        let minor = [
            theme.minor_tick(),
            theme.minor_width(),
        ];
        assert_eq!(minor.map(|v| format!("{v:.3}")), ["5.333", "1.333"]);
        assert!(close(theme.title_pad(), 8.0));
        assert_eq!(format!("{:.3}", theme.axis_width()), "1.667");
        assert_eq!(theme.edge(), Some(theme.get_ink()));
        assert_eq!(theme.get_domains(), Domains::Margin(0.05));
        assert!(close(theme.get_line_width(), 2.0));
        assert!(close(theme.get_marker(), 8.0));
        assert_eq!(theme.get_color(), Rgb::hex(0x0173b2));
        assert_eq!(theme.get_gray(), zink_palette::COLORBLIND[7]);
        assert_eq!(theme.palette, zink_palette::COLORBLIND);
        assert_eq!(
            (theme.style, theme.context, theme.font_scale),
            (Style::Ticks, Context::Notebook, 1.0)
        );
    }

    #[test]
    fn the_panel_builder_replaces_the_styles_color_behind_plot_areas() {
        let night = Rgb::hex(0x1f2430);
        let dark = Theme::seaborn(Style::DarkGrid, Context::Notebook);
        assert_eq!(dark.get_panel(), Rgb::hex(0xeaeaf2));
        assert_eq!(
            dark.clone()
                .panel(night)
                .get_panel(),
            night
        );
        // An inset legend stands on the panel's color.
        assert_eq!(
            Theme::default()
                .panel(night)
                .legend_face(),
            night.with_opacity(0.8)
        );
        let bad = Rgb::new(f64::NAN, 0.0, 0.0);
        assert_eq!(
            dark.clone()
                .panel(bad),
            dark
        );
    }

    #[test]
    fn ink_and_background_builders_set_what_the_readers_return() {
        let red = Rgb::hex(0xff0000);
        let half = Rgb::hex(0x336699).with_opacity(0.5);
        let theme = Theme::default()
            .ink(red)
            .background(half);
        assert_eq!((theme.get_ink(), theme.get_background()), (red, half));
        // The edge and every text style follow the ink.
        assert_eq!(theme.edge(), Some(red));
        assert_eq!(theme.title().fill, red);
        assert_eq!(
            theme
                .figure_title()
                .fill,
            red
        );
        assert_eq!(
            theme
                .legend_label()
                .fill,
            red
        );
        // The panel keeps its own color, and whitegrid its gray edge.
        assert_eq!(theme.get_panel(), Rgb::hex(0xffffff));
        let grid = Theme::seaborn(Style::WhiteGrid, Context::Notebook).ink(red);
        assert_eq!(grid.edge(), Some(Rgb::hex(0xcccccc)));
    }

    #[test]
    fn colors_that_are_not_finite_leave_the_theme_as_it_was() {
        let theme = Theme::default();
        for bad in [
            Rgb::new(f64::NAN, 0.0, 0.0),
            Rgb::new(0.0, f64::INFINITY, 0.0),
            Rgb::hex(0xff0000).with_opacity(f64::NAN),
        ] {
            assert_eq!(
                theme
                    .clone()
                    .ink(bad),
                theme
            );
            assert_eq!(
                theme
                    .clone()
                    .background(bad),
                theme
            );
            assert_eq!(
                theme
                    .clone()
                    .palette([Rgb::hex(0x336699), bad]),
                theme
            );
        }
    }

    #[test]
    fn builders_reject_what_they_document() {
        let theme = Theme::default();
        for k in [
            0.0,
            -1.0,
            f64::NAN,
            f64::INFINITY,
        ] {
            assert_eq!(
                theme
                    .clone()
                    .font_scale(k),
                theme
            );
        }
        for m in [-0.01, 0.5, 0.7, f64::NAN] {
            assert_eq!(
                theme
                    .clone()
                    .domains(Domains::Margin(m)),
                theme
            );
        }
        assert_eq!(
            theme
                .clone()
                .palette(Vec::<Rgb>::new()),
            theme
        );
        let kept = theme
            .clone()
            .domains(Domains::Margin(0.0))
            .font_scale(0.5);
        assert_eq!(kept.get_domains(), Domains::Margin(0.0));
        assert!(close(kept.font_scale, 0.5));
        let deep = theme.palette(zink_palette::DEEP);
        assert_eq!(deep.get_color(), zink_palette::DEEP[0]);
    }

    #[test]
    fn tick_builders_set_major_ticks_and_minor_ones_in_proportion() {
        let theme = Theme::seaborn(Style::Ticks, Context::Talk)
            .tick_length(3.5 * PX_PER_PT)
            .tick_width(0.8 * PX_PER_PT);
        // At any context, unlike the context's sizes.
        assert!(close(pt(theme.tick()), 3.5) && close(pt(theme.major_width()), 0.8));
        assert!(close(pt(theme.minor_tick()), 3.5 * 4.0 / 6.0));
        assert!(close(pt(theme.minor_width()), 0.64));
        // The axis line keeps its width.
        assert!(close(
            theme.axis_width(),
            Theme::seaborn(Style::Ticks, Context::Talk).axis_width()
        ));
        let base = Theme::default();
        for bad in [f64::NAN, f64::INFINITY, -1.0] {
            assert_eq!(
                base.clone()
                    .tick_length(bad),
                base
            );
            assert_eq!(
                base.clone()
                    .tick_width(bad),
                base
            );
        }
        assert_eq!(
            base.clone()
                .tick_width(0.0),
            base
        );
        assert!(close(
            base.tick_length(0.0)
                .tick(),
            0.0
        ));
    }
}
