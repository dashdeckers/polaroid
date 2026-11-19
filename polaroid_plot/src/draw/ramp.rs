//! The ramp of a colour of numbers: its colours, its kind, and its ends over the whole frame.

use rustd3_core::color::Rgb;
use rustd3_core::scale::transform::{Any, Identity, Log, Pow, Symlog};
use rustd3_core::scale::{self, Sequential};
use rustd3_core::scheme;
use rustd3_figure::Figure;
use rustd3_figure::scale::ScaleRef;

use crate::spec::{Plot, Ramp, Scale};
use crate::value::Value;

/// A colour scale of a figure, from numbers to colours along the ramp.
pub(crate) type Ramped = ScaleRef<Sequential<Rgb, Any>>;

/// Returns a ramp in `figure` over the limits of the colour axis, else over the frame's numbers.
pub(super) fn ramp(
    plot: &Plot,
    all: Option<&Value>,
    figure: &mut Figure<'static>,
) -> Ramped {
    let colours: fn(f64) -> Rgb = match plot.ramp {
        Ramp::Viridis => scheme::viridis,
        Ramp::Magma => scheme::magma,
        Ramp::Inferno => scheme::inferno,
        Ramp::Plasma => scheme::plasma,
    };
    let transform = match plot
        .colour_axis
        .scale
    {
        Scale::Linear => Any::Identity(Identity),
        Scale::Log => Any::Log(Log::new(10.0)),
        Scale::Symlog => Any::Symlog(Symlog::new(1.0)),
        Scale::Sqrt => Any::Pow(Pow::new(0.5)),
    };
    let ramp = scale::sequential([0.0, 1.0], colours).transform(transform);
    let numbers = all
        .into_iter()
        .flat_map(Value::leaves)
        .map(Value::number)
        .filter(|number| ramp.admits(*number));
    let fitted = numbers.fold(None, |ends: Option<[f64; 2]>, number| {
        let [least, most] = ends.unwrap_or([number; 2]);
        Some([
            least.min(number),
            most.max(number),
        ])
    });
    let domain = plot
        .colour_axis
        .limits
        .or(fitted)
        .unwrap_or([0.0, 1.0]);
    figure.scale(
        ramp.domain(domain)
            .clamp(true),
    )
}
