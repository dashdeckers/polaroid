//! How a switch is drawn: its track, the stop under the cursor, its buttons, and its thumb.

use iced::advanced::{Renderer as _, renderer};
use iced::{Color, Rectangle, Renderer, border};

use super::{State, Switch};
use crate::theme::{self, Scheme, opacity, over, radius, stroke};

impl<Message> Switch<'_, Message> {
    /// Returns the thumb at a stop: its fill, what is written on it, its rim and its glow.
    fn thumb(
        &self,
        scheme: &Scheme,
        stop: usize,
        layer: f32,
    ) -> [Color; 4] {
        let Some(stop) = self.stops.get(stop) else {
            return [Color::TRANSPARENT; 4];
        };
        let role = (stop.role)(scheme);
        // one that is a button is laid over as a button is, hovered or pressed
        let layer = match stop.on_press {
            Some(_) => layer,
            None => 0.0,
        };
        [
            over(role.color, role.on, layer),
            role.on,
            role.container,
            scheme.glow(role),
        ]
    }

    /// Returns the colour of what the stop `stop` shows, as much the thumb's as it is under it.
    pub(super) fn written(
        &self,
        scheme: &Scheme,
        stop: usize,
        at: f32,
        is_under: bool,
    ) -> Color {
        let quiet = match is_under {
            true => scheme.on_surface,
            false => scheme.on_surface_variant,
        };
        let [_, on_thumb, ..] = self.thumb(scheme, stop, 0.0);
        let covered = (1.0 - (at - stop as f32).abs()).max(0.0);
        over(quiet, on_thumb, covered)
    }

    /// Draws all of the switch but what its stops show, with the cursor over the stop `under`.
    pub(super) fn paint(
        &self,
        state: &State,
        renderer: &mut Renderer,
        scheme: &Scheme,
        bounds: Rectangle,
        under: Option<usize>,
    ) {
        let pill = |bounds| renderer::Quad {
            bounds,
            border: border::rounded(radius::FULL),
            ..renderer::Quad::default()
        };
        // how much a press or the cursor lies over what it is on
        let layer = |stop| match (under == Some(stop), state.pressed) {
            (true, Some((pressed, _))) if pressed == stop => opacity::PRESSED,
            (true, _) => opacity::HOVERED,
            (false, _) => 0.0,
        };
        let track = scheme.surface_container_highest;
        renderer.fill_quad(pill(bounds), track);
        // a stop that the thumb is not at is lit under the cursor, as a button would be
        let is_still = state
            .dragged
            .is_none();
        if let Some(stop) = under.filter(|stop| *stop != self.chosen && is_still) {
            let lit = over(track, scheme.on_surface, layer(stop));
            renderer.fill_quad(pill(self.cell(bounds, stop as f32)), lit);
        }
        // a stop that is a button is outlined as one while the thumb is elsewhere
        let buttons = self
            .stops
            .iter()
            .enumerate()
            .filter(|(index, stop)| {
                *index != self.chosen
                    && stop
                        .on_press
                        .is_some()
            });
        for (index, stop) in buttons {
            let line = (stop.role)(scheme)
                .color
                .scale_alpha(opacity::DISABLED);
            let outline = renderer::Quad {
                border: border::rounded(radius::FULL)
                    .color(line)
                    .width(stroke::THIN),
                ..pill(self.cell(bounds, index as f32))
            };
            renderer.fill_quad(outline, Color::TRANSPARENT);
        }
        // between two stops the thumb is of both their colours, as far as it is from each
        let at = self.at(state, bounds);
        let (from, to) = (at.floor() as usize, at.ceil() as usize);
        let [fill, _, rim, glow] = self.thumb(scheme, from, layer(from));
        let [fill_to, _, rim_to, glow_to] = self.thumb(scheme, to, layer(to));
        let toward = at.fract();
        let thumb = renderer::Quad {
            border: border::rounded(radius::FULL)
                .color(over(rim, rim_to, toward))
                .width(stroke::MEDIUM),
            shadow: theme::halo(over(glow, glow_to, toward)),
            ..pill(self.cell(bounds, at))
        };
        renderer.fill_quad(thumb, over(fill, fill_to, toward));
    }
}
