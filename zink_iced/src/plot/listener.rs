//! [`Listener`]: an `on_change` closure, its scale type erased, keyed by
//! the handle it listens to.

use zink_figure::scale::{Kind, Scale, ScaleRef};

use crate::plot::domains::Key;

/// A function from a scale, its type erased, to the app's message.
type Publish<'a, Message> = Box<dyn Fn(&dyn Scale) -> Option<Message> + 'a>;

/// Turns changes to one handle into the app's messages. The widget keeps
/// the handle's domain only while a gesture publishes it.
pub(crate) struct Listener<'a, Message> {
    key: Key,
    publish: Publish<'a, Message>,
}

impl<'a, Message> Listener<'a, Message> {
    /// A listener to `handle`. A scale of its type becomes `f` of its
    /// domain's end stops, in the scale's own type.
    pub(crate) fn new<S>(
        handle: ScaleRef<S>,
        f: impl Fn([S::Domain; 2]) -> Message + 'a,
    ) -> Self
    where
        S: Kind,
    {
        Listener {
            key: Key::of::<S>(handle.get_index()),
            publish: Box::new(move |scale: &dyn Scale| {
                let scale = scale
                    .as_any()
                    .downcast_ref::<S>()?;
                Kind::ends(scale).map(&f)
            }),
        }
    }

    /// The handle listened to.
    pub(crate) fn key(&self) -> Key {
        self.key
    }

    /// The message for `scale`. `None` when it is not of the handle's type
    /// or has no continuous domain.
    pub(crate) fn publish(
        &self,
        scale: &dyn Scale,
    ) -> Option<Message> {
        (self.publish)(scale)
    }
}

#[cfg(test)]
mod tests {
    use zink_d3::scale;
    use zink_figure::Figure;

    use super::Listener;
    use crate::plot::domains::Key;

    #[test]
    fn a_listener_publishes_its_handles_domain_and_ignores_other_types() {
        let mut fig = Figure::new();
        let _ = fig.scale(scale::linear().domain([0.0, 1.0]));
        let x = fig.scale(scale::linear().domain([0.0, 1.0]));
        let listener = Listener::new(x, |d: [f64; 2]| d);
        assert_eq!(listener.key(), Key::of::<scale::Linear>(1));
        let zoomed = scale::linear().domain([2.0, 3.0]);
        assert_eq!(listener.publish(&zoomed), Some([2.0, 3.0]));
        assert_eq!(listener.publish(&scale::log().domain([1.0, 10.0])), None);
    }
}
