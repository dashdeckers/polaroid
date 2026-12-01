//! The legend of each hue of text and the colour bar of each ramp, and where they are placed.

use zink_d3::format;
use zink_figure::Figure;
use zink_figure::colorbar::colorbar;
use zink_figure::layout::Cell;
use zink_figure::legend::{Guide, Inset, Slot, Swatch, legend};

use super::Row;
use super::colours::Colours;
use super::items::items;
use super::tracks::Tracks;
use crate::columns::{Channel, Columns};
use crate::spec::{Field, Legend, Plot};

impl Colours {
    /// Places a legend of each hue of text and a bar of each ramp, an inset in its first facet.
    pub(super) fn legends(
        &self,
        plot: &Plot,
        columns: &Columns,
        tracks: &Tracks,
        figure: &mut Figure<'static>,
    ) {
        for (name, (hues, listed, count, grid_at)) in &self.scales {
            let shown = (plot.legend != Legend::Auto || *count >= 2) && !listed.is_empty();
            let mut guide = legend(*hues).title(name.to_string());
            if marked(columns, name) {
                guide = guide.glyph(Swatch::Dot);
            }
            placed(
                plot.legend,
                tracks.cell(*grid_at, (0, 0)),
                shown,
                guide,
                figure,
            );
        }
        for (ramp, grid_at, axis, title) in self.ramps.values() {
            let mut bar = colorbar(*ramp).title(title.clone());
            if let Some(Ok(format)) = axis
                .format
                .as_deref()
                .map(format::format)
            {
                bar = bar.format(move |number| format.format(number));
            }
            placed(
                plot.legend,
                tracks.cell(*grid_at, (0, 0)),
                true,
                bar,
                figure,
            );
        }
    }
}

/// Returns whether a layer of the hue `name` takes its markers from another column's `shape`.
fn marked(
    columns: &Columns,
    name: &str,
) -> bool {
    columns
        .layers
        .iter()
        .any(|channels| {
            let column = |channel| {
                channels
                    .fields
                    .get(&channel)
                    .map(|channel: &Channel| {
                        channel
                            .name
                            .as_str()
                    })
            };
            column(Field::Hue) == Some(name)
                && column(Field::Shape).is_some_and(|channel| channel != name)
        })
}

/// Places `guide` where `place` says, an inset in the facet at `cell`, if `shown` and not `none`.
fn placed(
    place: Legend,
    cell: Cell,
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

/// Returns the texts of the hue `name` at the items its layers draw.
pub(super) fn drawn_hues(
    columns: &Columns,
    name: &str,
    row: &Row,
) -> Vec<String> {
    let mut texts = Vec::new();
    for channels in columns
        .layers
        .iter()
        .filter(|channels| {
            channels
                .fields
                .get(&Field::Hue)
                .is_some_and(|hue| hue.name == name)
        })
    {
        let panel = columns
            .grid
            .iter()
            .find(|panel| panel.grid_at == channels.grid_at);
        let Some(Ok(Some(items))) = panel.map(|panel| items(panel, channels, row)) else {
            continue;
        };
        for path in items.paths() {
            if let (true, Some(text)) = (items.placed(path), items.written(Field::Hue, path)) {
                texts.push(text);
            }
        }
    }
    texts
}
