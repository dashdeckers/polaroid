//! The legend of each key of a hue and the colour bar of each ramp, and where they are placed.

use zink_d3::format;
use zink_figure::Figure;
use zink_figure::colorbar::colorbar;
use zink_figure::layout::Cell as Drawn;
use zink_figure::legend::{Guide, Inset, Slot, Swatch, legend};

use super::Row;
use super::colours::Colours;
use super::items::items;
use super::tracks::Tracks;
use crate::shapes::{Shape, Shapes};
use crate::spec::{Field, Legend, Plot};

impl Colours {
    /// Places a legend of each key and a colour bar of each ramp, an inset in its first facet.
    pub(super) fn legends(
        &self,
        plot: &Plot,
        shapes: &Shapes,
        tracks: &Tracks,
        figure: &mut Figure<'static>,
    ) {
        for (name, (keys, listed, count, cell)) in &self.scales {
            let shown = (plot.legend != Legend::Auto || *count >= 2) && !listed.is_empty();
            let mut guide = legend(*keys).title(name.to_string());
            if marked(shapes, name) {
                guide = guide.glyph(Swatch::Dot);
            }
            placed(
                plot.legend,
                tracks.cell(*cell, (0, 0)),
                shown,
                guide,
                figure,
            );
        }
        for (ramp, cell, axis, title) in self.ramps.values() {
            let mut bar = colorbar(*ramp).title(title.clone());
            if let Some(Ok(written)) = axis
                .format
                .as_deref()
                .map(format::format)
            {
                bar = bar.format(move |number| written.format(number));
            }
            placed(plot.legend, tracks.cell(*cell, (0, 0)), true, bar, figure);
        }
    }
}

/// Returns whether a layer of the hue `name` takes its markers from another column's `shape`.
fn marked(
    shapes: &Shapes,
    name: &str,
) -> bool {
    shapes
        .layers
        .iter()
        .any(|channels| {
            let column = |channel| {
                channels
                    .named
                    .get(&channel)
                    .map(|shape: &Shape| shape.name.as_str())
            };
            column(Field::Hue) == Some(name)
                && column(Field::Shape).is_some_and(|shape| shape != name)
        })
}

/// Places `guide` where `place` says, an inset in the facet at `cell`, if `shown` and not `none`.
fn placed(
    place: Legend,
    cell: Drawn,
    shown: bool,
    guide: impl Guide<'static>,
    figure: &mut Figure<'static>,
) {
    if !shown || place == Legend::None {
        return;
    }
    match corner(place) {
        Some(inset) => {
            figure
                .panel_at(cell)
                .legend(inset, guide);
        }
        None if place == Legend::Below => {
            figure.legend(Slot::Bottom, guide);
        }
        None => {
            figure.legend(Slot::Right, guide);
        }
    }
}

/// Returns the corner of the plot area a legend at `place` sits in, if it sits in one.
fn corner(place: Legend) -> Option<Inset> {
    match place {
        Legend::TopLeft => Some(Inset::TopLeft),
        Legend::TopRight => Some(Inset::TopRight),
        Legend::BottomLeft => Some(Inset::BottomLeft),
        Legend::BottomRight => Some(Inset::BottomRight),
        Legend::Auto | Legend::Right | Legend::Below | Legend::None => None,
    }
}

/// Returns the values of the hue `name` at the items its layers draw, at numbers or names.
pub(super) fn drawn(
    shapes: &Shapes,
    name: &str,
    row: &Row,
) -> Vec<String> {
    let mut drawn = Vec::new();
    for channels in shapes
        .layers
        .iter()
        .filter(|channels| {
            channels
                .named
                .get(&Field::Hue)
                .is_some_and(|hue| hue.name == name)
        })
    {
        let panel = shapes
            .grid
            .iter()
            .find(|panel| panel.cell == channels.cell);
        let Some(Ok(Some(items))) = panel.map(|panel| items(panel, channels, row)) else {
            continue;
        };
        for path in items.paths() {
            if let (true, Some(text)) = (items.placed(path), items.text(Field::Hue, path)) {
                drawn.push(text);
            }
        }
    }
    drawn
}
