//! The ramp of a hue of numbers: its colours, its kind, and its ends over the whole frame.

use zink_d3::color::Rgb;
use zink_d3::scale::transform::{Any, Identity, Log, Pow, Symlog};
use zink_d3::scale::{self, Sequential};
use zink_figure::Figure;
use zink_figure::scale::ScaleRef;

use crate::spec::{ColourAxis, Ramp, Scale};
use crate::value::Value;

/// A colour scale of a figure, from numbers to colours along the ramp.
pub(crate) type RampScale = ScaleRef<Sequential<Rgb, Any>>;

/// Returns a ramp of `colours` in `figure` over the limits of `axis`, else the frame's `ends`.
pub(super) fn ramp(
    colours: Ramp,
    axis: &ColourAxis,
    ends: Option<&Value>,
    figure: &mut Figure<'static>,
) -> RampScale {
    let colours: fn(f64) -> Rgb = match colours {
        Ramp::Viridis => zink_palette::viridis,
        Ramp::Magma => zink_palette::magma,
        Ramp::Inferno => zink_palette::inferno,
        Ramp::Plasma => zink_palette::plasma,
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
