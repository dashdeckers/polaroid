//! [`Machine`]: `zink_d3`'s brush along the placed brush's axis.

use zink_d3::interact::{BrushEvent, BrushX, BrushY, Pointer};
use zink_figure::brush::Dim;
use zink_list::kurbo::Rect;

/// `zink_d3`'s `BrushX` or `BrushY`, as the placed brush's axis asks.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Machine {
    X(BrushX),
    Y(BrushY),
}

impl Machine {
    /// A brush along `dim` over `extent` (list px), without a selection.
    pub(crate) fn new(
        dim: Dim,
        extent: Rect,
    ) -> Machine {
        let extent = [
            [extent.x0, extent.y0],
            [extent.x1, extent.y1],
        ];
        match dim {
            Dim::X => Machine::X(BrushX::new(extent)),
            Dim::Y => Machine::Y(BrushY::new(extent)),
        }
    }

    /// Feeds one event, and returns what d3 emits for it.
    pub(crate) fn handle(
        &mut self,
        input: Pointer,
    ) -> Option<BrushEvent> {
        match self {
            Machine::X(brush) => brush.handle(input),
            Machine::Y(brush) => brush.handle(input),
        }
    }

    /// The selected interval along the axis, in list px.
    pub(crate) fn selection(&self) -> Option<[f64; 2]> {
        match self {
            Machine::X(brush) => brush.get_selection(),
            Machine::Y(brush) => brush.get_selection(),
        }
    }

    /// Sets the selection as d3's `brush.move` does, without events.
    pub(crate) fn set_selection(
        &mut self,
        selection: Option<[f64; 2]>,
    ) {
        match self {
            Machine::X(brush) => brush.set_selection(selection),
            Machine::Y(brush) => brush.set_selection(selection),
        }
    }

    /// Whether a gesture is in progress.
    pub(crate) fn is_active(&self) -> bool {
        match self {
            Machine::X(brush) => brush.is_active(),
            Machine::Y(brush) => brush.is_active(),
        }
    }
}
