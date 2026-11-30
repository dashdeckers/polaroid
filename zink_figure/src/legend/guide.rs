//! [`Guide`]: what a figure slot or a panel corner holds.

use crate::colorbar;
use crate::figure::Remap;
use crate::legend::Draw;
use crate::scale::ScaleRef;

/// What a figure slot ([`Figure::legend`](crate::Figure::legend)) or a
/// panel corner ([`Panel::legend`](crate::Panel::legend)) holds: a
/// [`Legend`](crate::legend::Legend) of an ordinal palette's keys or a
/// [`Colorbar`](crate::colorbar::Colorbar) of a continuous or binned color
/// scale. Implemented by those two only.
pub trait Guide<'a> {
    /// The guide as the figure keeps it. Its type cannot be named outside
    /// this crate, so no other crate implements `Guide`.
    #[doc(hidden)]
    fn erase(self) -> Erased<'a>;
}

/// A guide as the figure keeps it, its type erased.
pub struct Erased<'a>(pub(crate) Stored<'a>);

impl<'a> std::fmt::Debug for Erased<'a> {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        f.debug_struct("Erased")
            .finish_non_exhaustive()
    }
}

/// A guide with its type erased: a legend's keys or a colorbar.
pub(crate) enum Stored<'a> {
    /// A legend of an ordinal palette's keys.
    Keys(Box<dyn Draw>),
    /// A colorbar.
    Bar(Box<dyn colorbar::Draw<'a> + 'a>),
}

impl Stored<'_> {
    /// The handle the guide is drawn from.
    pub(crate) fn handles(&self) -> [ScaleRef<()>; 1] {
        match self {
            Stored::Keys(keys) => [keys.scale()],
            Stored::Bar(bar) => [bar.scale()],
        }
    }

    /// Moves the guide's handle to the table of the figure taking it in.
    pub(crate) fn remap(
        &mut self,
        to: &Remap<'_>,
    ) {
        match self {
            Stored::Keys(keys) => keys.remap(to),
            Stored::Bar(bar) => bar.remap(to),
        }
    }

    /// Adds the keys of `other`, the same guide of another facet, after its
    /// own; a colorbar stays its first facet's.
    pub(crate) fn join(
        &mut self,
        other: &Stored<'_>,
    ) {
        if let (Stored::Keys(keys), Stored::Keys(other)) = (self, other) {
            keys.join(&**other);
        }
    }
}
