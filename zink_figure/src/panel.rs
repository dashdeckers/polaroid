//! [`Panel`]: one plot area in a grid cell.

use zink_d3::color::Rgb;
use zink_d3::scale::Ticks;
use zink_text::Text;

use crate::axis::{self, Axis};
use crate::figure::Remap;
use crate::layout::Cell;
use crate::legend::{self, Inset};
use crate::mark::Mark;
use crate::scale::{Kind, Position, ScaleRef};
use crate::{brush, figure};

/// One plot area in a grid cell, with its marks, axes, inset legends,
/// titles, border, brush, and the handles that gestures over it rescale.
/// Marks, axes and legends refer to the figure's scales only through
/// handles.
pub struct Panel<'a> {
    figure: figure::Id,
    cell: Cell,
    marks: Vec<Box<dyn Mark<'a>>>,
    axes: Vec<Box<dyn axis::Draw<'a>>>,
    insets: Vec<(Inset, legend::Stored<'a>)>,
    title: Option<Text>,
    /// The title right of the plot area, a row's label.
    side: Option<Text>,
    border: Option<Rgb>,
    /// The handles zoomed along x, then along y, each once.
    zooms: [Vec<ScaleRef<()>>; 2],
    brush: Option<brush::Placed>,
    /// The positions of the handles of other figures that axes, insets,
    /// zooms and the brush were given. Nothing is drawn for those handles.
    foreign: Vec<usize>,
}

impl<'a> std::fmt::Debug for Panel<'a> {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        f.debug_struct("Panel")
            .finish_non_exhaustive()
    }
}

impl<'a> Panel<'a> {
    /// An empty panel in grid cell `cell`.
    pub(crate) fn new(
        figure: figure::Id,
        cell: Cell,
    ) -> Panel<'a> {
        Panel {
            figure,
            cell,
            marks: Vec::new(),
            axes: Vec::new(),
            insets: Vec::new(),
            title: None,
            side: None,
            border: None,
            zooms: [Vec::new(), Vec::new()],
            brush: None,
            foreign: Vec::new(),
        }
    }

    /// Adds a mark, drawn in insertion order.
    pub fn mark(
        &mut self,
        m: impl Mark<'a>,
    ) -> &mut Self {
        self.marks
            .push(Box::new(m));
        self
    }

    /// Places an axis, given by value or by reference (so one axis value
    /// can be placed on many panels). It sits at its `outward` offset;
    /// without one it sits on the plot area, or 8 px past the decorations
    /// of an axis drawn before it on the same side. An axis on a handle of
    /// another figure is not placed, and
    /// [`Figure::check`](crate::Figure::check) reports the handle. A tint
    /// palette of another figure only leaves the axis untinted.
    pub fn axis<S>(
        &mut self,
        a: impl Into<Axis<'a, S>>,
    ) -> &mut Self
    where
        S: Position + Ticks<Domain = <S as Kind>::Domain>,
    {
        let a: Box<dyn axis::Draw<'a>> = Box::new(a.into());
        let tint: Vec<_> = a
            .tint_handle()
            .into_iter()
            .collect();
        if self.admit(&[a.scale()], &tint) {
            self.axes.push(a);
        }
        self
    }

    /// Places guide `g` in corner `at` of the plot area, framed (as
    /// `Legend::frame` says), 0.5 em of its text from the corner and drawn
    /// over the marks. A legend is a column; a colorbar runs along the plot
    /// area's longer side, at 40% of its length. A guide of a handle of
    /// another figure is not placed, and
    /// [`Figure::check`](crate::Figure::check) reports the handle.
    pub fn legend(
        &mut self,
        at: Inset,
        g: impl legend::Guide<'a>,
    ) -> &mut Self {
        let stored = g.erase().0;
        if self.admit(&stored.handles(), &[]) {
            self.insets
                .push((at, stored));
        }
        self
    }

    /// A title centered above the plot area and its top axes. A title of
    /// several lines (`\n`) centers them on each other and keeps its last
    /// baseline where the titles of its grid row have theirs; its first
    /// lines take room above.
    pub fn title(
        &mut self,
        t: impl Into<Text>,
    ) -> &mut Self {
        self.title = Some(t.into());
        self
    }

    /// A title right of the plot area and its right axes, turned to read
    /// top to bottom and centered on it: the label of a row of facets, set
    /// on the row's last panel, as seaborn's margin titles.
    ///
    /// ```
    /// use zink_figure::Figure;
    ///
    /// let mut fig = Figure::new();
    /// for (row, wheel) in ["FL", "RR"].into_iter().enumerate() {
    ///     fig.panel(row, 0);
    ///     fig.panel(row, 1).row_title(format!("wheel = {wheel}"));
    /// }
    /// ```
    pub fn row_title(
        &mut self,
        t: impl Into<Text>,
    ) -> &mut Self {
        self.side = Some(t.into());
        self
    }

    /// A frame of color `c` around the plot area, as wide as the axis
    /// lines.
    pub fn border(
        &mut self,
        c: Rgb,
    ) -> &mut Self {
        self.border = Some(c);
        self
    }

    /// Gestures over the plot area rescale `h` along x. In the iced `Plot`
    /// widget a wheel zooms it around the cursor and a left-button drag
    /// pans it, and every panel that uses `h` follows. An axis takes any
    /// number of handles, so `.zoom_y(vib).zoom_y(temp)` zooms twin axes
    /// together. Only continuous scales change. A handle of another figure
    /// is not zoomed, and [`Figure::check`](crate::Figure::check) reports
    /// it.
    pub fn zoom_x<S: Kind>(
        &mut self,
        h: ScaleRef<S>,
    ) -> &mut Self {
        self.zoom(0, h.erased())
    }

    /// Gestures over the plot area rescale `h` along y, as
    /// [`zoom_x`](Panel::zoom_x) does along x.
    pub fn zoom_y<S: Kind>(
        &mut self,
        h: ScaleRef<S>,
    ) -> &mut Self {
        self.zoom(1, h.erased())
    }

    /// Places brush `b`, so dragging in this panel brushes. A panel has one
    /// brush, and a second replaces the first. In the iced `Plot` widget a
    /// left-button drag over the plot area selects an interval along the
    /// brush's axis instead of panning, while the wheel still zooms. File
    /// outputs ignore the brush. A brush over or setting a handle of
    /// another figure is not placed, and
    /// [`Figure::check`](crate::Figure::check) reports the handle.
    ///
    /// ```
    /// use zink_d3::scale;
    /// use zink_figure::{Figure, brush};
    ///
    /// let mut fig = Figure::new();
    /// let full = fig.scale(scale::linear().domain([0.0, 100.0]));
    /// let focus = fig.scale(scale::linear().domain([0.0, 100.0]));
    /// fig.panel(0, 0).zoom_x(focus);
    /// // The overview below sets the window the panel above shows.
    /// fig.panel(1, 0).brush(brush::x(full).sets(focus));
    /// ```
    pub fn brush(
        &mut self,
        b: impl Into<brush::Placed>,
    ) -> &mut Self {
        let b = b.into();
        if self.admit(&b.handles(), &[]) {
            self.brush = Some(b);
        }
        self
    }

    /// The handles its axes, zooms and brush are on: its position scales,
    /// each with whether it runs across the plot area (x) or up it (y).
    pub(crate) fn positional(&self) -> Vec<(ScaleRef<()>, bool)> {
        let axes = self
            .axes
            .iter()
            .map(|a| (a.scale(), axis::across(a.orient())));
        let zooms = self
            .zooms
            .iter()
            .zip([true, false])
            .flat_map(|(zooms, x)| {
                zooms
                    .iter()
                    .map(move |&h| (h, x))
            });
        let brush = self
            .brush
            .iter()
            .flat_map(|b| {
                let x = b.get_dim() == brush::Dim::X;
                b.handles()
                    .into_iter()
                    .map(move |h| (h, x))
            });
        axes.chain(zooms)
            .chain(brush)
            .collect()
    }

    /// The panel taken into another figure (`Figure::facet`): its cell
    /// moved by `at`, and the handles of its axes, insets, zooms and brush
    /// remapped to that figure's table. Its marks keep theirs, which the
    /// figure finds through the figures it took in.
    pub(crate) fn moved(
        mut self,
        at: &Cell,
        to: &Remap<'_>,
    ) -> Panel<'a> {
        self.figure = to.target();
        self.cell = self
            .cell
            .shifted(at);
        for a in &mut self.axes {
            a.remap(to);
        }
        for (_, stored) in &mut self.insets {
            stored.remap(to);
        }
        for zooms in &mut self.zooms {
            for h in zooms.iter_mut() {
                *h = to.apply(*h);
            }
        }
        if let Some(brush) = &mut self.brush {
            brush.remap(to);
        }
        self
    }

    /// The table positions of the handles zoomed along x and along y, in
    /// the order they were added.
    pub(crate) fn zooms(&self) -> [Vec<usize>; 2] {
        self.zooms
            .each_ref()
            .map(|handles| {
                handles
                    .iter()
                    .map(|h| h.get_index())
                    .collect()
            })
    }

    /// The positions of the handles of other figures this panel's axes,
    /// insets, zooms and brush were given, in the order given, each once.
    #[cfg_attr(
        not(feature = "fonts"),
        expect(dead_code, reason = "fig.check reads it, and needs fonts")
    )]
    pub(crate) fn foreign(&self) -> &[usize] {
        &self.foreign
    }

    /// The brush placed on the panel, if any.
    pub(crate) fn brushing(&self) -> Option<&brush::Placed> {
        self.brush.as_ref()
    }

    /// The grid cell.
    pub(crate) fn cell(&self) -> &Cell {
        &self.cell
    }

    /// The marks, in insertion order.
    pub(crate) fn marks(&self) -> &[Box<dyn Mark<'a>>] {
        &self.marks
    }

    /// The axes, in insertion order.
    pub(crate) fn axes(&self) -> &[Box<dyn axis::Draw<'a>>] {
        &self.axes
    }

    /// The inset guides, in the order they were added.
    pub(crate) fn insets(&self) -> &[(Inset, legend::Stored<'a>)] {
        &self.insets
    }

    /// The title.
    pub(crate) fn heading(&self) -> Option<&Text> {
        self.title.as_ref()
    }

    /// The row title.
    pub(crate) fn side(&self) -> Option<&Text> {
        self.side.as_ref()
    }

    /// The border's color.
    pub(crate) fn frame(&self) -> Option<Rgb> {
        self.border
    }

    /// Adds `h` to the handles zoomed along axis `along` (0: x, 1: y)
    /// unless it is there.
    fn zoom(
        &mut self,
        along: usize,
        h: ScaleRef<()>,
    ) -> &mut Self {
        if self.admit(&[h], &[]) && !self.zooms[along].contains(&h) {
            self.zooms[along].push(h);
        }
        self
    }

    /// Whether every handle in `needed` (the handles an element is drawn
    /// on) belongs to this panel's figure. Every handle of another figure
    /// in `needed` and `optional` is recorded for
    /// [`Figure::check`](crate::Figure::check).
    fn admit(
        &mut self,
        needed: &[ScaleRef<()>],
        optional: &[ScaleRef<()>],
    ) -> bool {
        for h in needed
            .iter()
            .chain(optional)
        {
            if !h.is_of(self.figure)
                && !self
                    .foreign
                    .contains(&h.get_index())
            {
                self.foreign
                    .push(h.get_index());
            }
        }
        needed
            .iter()
            .all(|h| h.is_of(self.figure))
    }
}
