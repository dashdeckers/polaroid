//! The ramp of a colour of numbers: its colours, its kind, and its ends over the whole frame.

use rustd3_core::color::Rgb;
use rustd3_core::scale::transform::{Any, Identity, Log, Pow, Symlog};
use rustd3_core::scale::{self, Sequential};
use rustd3_core::scheme;
use rustd3_figure::Figure;
use rustd3_figure::scale::ScaleRef;

use crate::spec::{ColourAxis, Ramp, Scale};
use crate::value::Value;

/// A colour scale of a figure, from numbers to colours along the ramp.
pub(crate) type Ramped = ScaleRef<Sequential<Rgb, Any>>;

/// Returns a ramp of `colours` in `figure` over the limits of `axis`, else the frame's `ends`.
pub(super) fn ramp(
    colours: Ramp,
    axis: &ColourAxis,
    ends: Option<&Value>,
    figure: &mut Figure<'static>,
) -> Ramped {
    let colours: fn(f64) -> Rgb = match colours {
        Ramp::Viridis => scheme::viridis,
        Ramp::Magma => scheme::magma,
        Ramp::Inferno => scheme::inferno,
        Ramp::Plasma => scheme::plasma,
    };
    let transform = match axis.scale {
        Scale::Linear => Any::Identity(Identity),
        Scale::Log => Any::Log(Log::new(10.0)),
        Scale::Symlog => Any::Symlog(Symlog::new(1.0)),
        Scale::Sqrt => Any::Pow(Pow::new(0.5)),
    };
    let ramp = scale::sequential([0.0, 1.0], colours).transform(transform);
    let ends: Vec<f64> = ends
        .into_iter()
        .flat_map(Value::leaves)
        .map(Value::number)
        .collect();
    let least = match axis.scale {
        Scale::Log => 1,
        _ => 0,
    };
    let fitted = match (ends.get(least), ends.get(2)) {
        (Some(&least), Some(&most)) if least.is_finite() && most.is_finite() => Some([least, most]),
        _ => None,
    };
    let domain = axis
        .limits
        .or(fitted)
        .unwrap_or([0.0, 1.0]);
    figure.scale(
        ramp.domain(domain)
            .clamp(true),
    )
}
