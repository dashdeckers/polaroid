//! [`Hover`]: the drawn point under the pointer, as `Plot::on_hover`
//! reports it. [`Hits`]: the hit index the widget keeps per resolve, and
//! the hover it last reported.
//!
//! The index holds the points the marks of the last drawing list draw. It
//! is rebuilt only when a refresh builds a list whose cells changed, since
//! a list whose cells all keep their hashes draws the same points. Pointer
//! moves between redraws therefore query it and resolve nothing. It is
//! built only for a widget that reads it (the highlight, `Plot::on_hover`,
//! `Plot::on_readout`), and not while a gesture lasts, whose frames
//! hit-test nothing. The first refresh after the gesture builds it, and
//! until then nothing is hit-tested.

use iced_core::Point;
use zink_figure::hit;
use zink_list::kurbo;

/// Logical px within which the nearest drawn point is hovered.
pub(crate) const RADIUS: f64 = 12.0;

/// The drawn point nearest the pointer, within 12 logical px, in the panel
/// whose plot area the pointer is over, and what its mark says of it.
/// Plain data, like `Pointer`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Hover {
    /// The flat panel index (`hit::Hit::panel`), which
    /// `Resolved::get_panel_cell` maps back.
    pub panel: usize,
    /// The index of the mark in the panel's insertion order.
    pub mark: usize,
    /// The index of the item in the mark's data (for a thinned mark, the
    /// sample index).
    pub index: usize,
    /// The pointer position in widget coordinates.
    pub at: Point,
    /// What the mark says of the item, a name and a value per line
    /// (`Figure::tip`, from the mark's `.tip(words)`); empty when it says
    /// nothing.
    pub tip: Vec<(String, String)>,
}

/// The hit index of the last list, the hover now and the one last
/// reported.
#[derive(Debug, Default)]
pub(crate) struct Hits {
    /// The points the last list's marks draw, in list px.
    index: hit::Index,
    /// The hover under the pointer at the last hit test.
    now: Option<Hover>,
    /// What was last reported: panel, mark and index.
    reported: Option<[usize; 3]>,
    /// The readout at the last hit test.
    reading: Option<hit::Readout>,
    /// The readout last reported.
    read: Option<hit::Readout>,
}

impl Hover {
    /// What identifies the hovered point: panel, mark and index.
    fn key(&self) -> [usize; 3] {
        [
            self.panel, self.mark, self.index,
        ]
    }
}

impl Hits {
    /// Replaces the index with that of a new list.
    pub(crate) fn rebuild(
        &mut self,
        index: hit::Index,
    ) {
        self.index = index;
    }

    /// The point of panel `panel` nearest `at` (list px) within
    /// [`RADIUS`].
    pub(crate) fn nearest(
        &self,
        at: kurbo::Point,
        panel: usize,
    ) -> Option<hit::Hit> {
        self.index
            .nearest(at, RADIUS)
            .filter(|hit| hit.panel == panel)
    }

    /// Records the hover a hit test found. Returns true when its point
    /// differs from the last hit test's, so the widget redraws and the
    /// frame reports it.
    pub(crate) fn set(
        &mut self,
        now: Option<Hover>,
    ) -> bool {
        let changed = now
            .as_ref()
            .map(Hover::key)
            != self
                .now
                .as_ref()
                .map(Hover::key);
        self.now = now;
        changed
    }

    /// What the curves of the panel under `at` (list px) show at its x
    /// ([`hit::Index::read`]).
    pub(crate) fn read(
        &self,
        at: kurbo::Point,
    ) -> Option<hit::Readout> {
        self.index.read(at)
    }

    /// The index of the last list.
    pub(crate) fn index(&self) -> &hit::Index {
        &self.index
    }

    /// Records the readout a hit test found.
    pub(crate) fn set_reading(
        &mut self,
        now: Option<hit::Readout>,
    ) -> bool {
        let changed = now != self.reading;
        self.reading = now;
        changed
    }

    /// The readout to report, once per change, and `Some(None)` once when
    /// the pointer left every plot area.
    pub(crate) fn report_reading(&mut self) -> Option<Option<hit::Readout>> {
        (self.reading != self.read).then(|| {
            self.read
                .clone_from(&self.reading);
            self.reading.clone()
        })
    }

    /// The hover to report, once per change of the hovered point. It is
    /// the current hover when its panel, mark and index differ from the
    /// last reported, and `Some(None)` once when the point was lost.
    pub(crate) fn report(&mut self) -> Option<Option<Hover>> {
        let key = self
            .now
            .as_ref()
            .map(Hover::key);
        (key != self.reported).then(|| {
            self.reported = key;
            self.now.clone()
        })
    }
}

#[cfg(test)]
mod tests {
    use iced_core::Point;

    use super::{Hits, Hover};

    /// A hover of point `index` of mark 0 in panel 0, at `x`.
    fn over(
        index: usize,
        x: f32,
    ) -> Option<Hover> {
        Some(Hover {
            panel: 0,
            mark: 0,
            index,
            at: Point::new(x, 10.0),
            tip: Vec::new(),
        })
    }

    #[test]
    fn a_hovered_point_is_reported_once_and_its_loss_once() {
        let mut hits = Hits::default();
        assert_eq!(hits.report(), None, "nothing hovered, nothing reported");
        assert!(hits.set(over(3, 20.0)));
        assert_eq!(hits.report(), Some(over(3, 20.0)));
        // Moving within the point changes nothing to report.
        assert!(!hits.set(over(3, 21.0)));
        assert_eq!(hits.report(), None);
        assert!(hits.set(over(4, 30.0)));
        assert!(hits.set(None));
        // Only the latest change of a frame is reported.
        assert_eq!(hits.report(), Some(None));
        assert_eq!(hits.report(), None);
    }
}
