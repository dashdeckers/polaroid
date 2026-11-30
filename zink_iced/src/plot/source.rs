//! [`Source`]: the figure a `Plot` shows, moved in or borrowed.

use zink_figure::Figure;

/// The figure a `Plot` shows: moved in, as `view` builds it, or borrowed
/// from the app's state, so a figure kept between frames shows without
/// being built again. `Plot::new` takes either.
///
/// A borrowed figure is a `Figure<'static>`: its code borrows nothing,
/// as a figure the app keeps in its own state cannot. A figure is
/// invariant in its lifetime (its marks are `dyn Mark<'a>`), so a
/// `&Figure<'a>` lends only for exactly `'a`, which no `view` borrow is.
///
/// ```no_run
/// use zink_figure::Figure;
/// use zink_iced::Plot;
///
/// struct App {
///     /// Built once, when its data came.
///     figure: Figure<'static>,
/// }
///
/// impl App {
///     fn view(&self) -> Plot<'_, ()> {
///         Plot::new(&self.figure)
///     }
/// }
/// # let _ = App { figure: Figure::new() }.view();
/// ```
#[derive(Debug)]
#[expect(
    clippy::large_enum_variant,
    reason = "a figure moved in stays inline in the widget, as before; a box would allocate per view"
)]
pub enum Source<'a> {
    /// A figure the widget owns.
    Owned(Figure<'a>),
    /// A figure the app keeps.
    Borrowed(&'a Figure<'static>),
}

impl Source<'_> {
    /// `f` of the figure, wherever it lives.
    pub(crate) fn with<R>(
        &self,
        f: impl FnOnce(&Figure<'_>) -> R,
    ) -> R {
        match self {
            Source::Owned(figure) => f(figure),
            Source::Borrowed(figure) => f(figure),
        }
    }
}

impl<'a> From<Figure<'a>> for Source<'a> {
    fn from(figure: Figure<'a>) -> Self {
        Source::Owned(figure)
    }
}

impl<'a> From<&'a Figure<'static>> for Source<'a> {
    fn from(figure: &'a Figure<'static>) -> Self {
        Source::Borrowed(figure)
    }
}
