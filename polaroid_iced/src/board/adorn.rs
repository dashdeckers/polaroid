//! What a board draws itself: on a card its ring, ports and grip, around it a halo, and a box.
//!
//! WORKAROUND, to look at whenever iced is updated: at the pinned revision `98bd48f` its software
//! renderer (`draw_quad` in `vello_cpu/src/layer.rs`) scales the bounds of a quad under a
//! transformation but not its border, radius or shadow, which `wgpu` scales. So `adorn` and `halo`
//! draw under `onto.inverse()`, in the window's own measure, and scale by hand. This stays right
//! once iced scales them; it is then needless, and they are drawn under `onto` as the cards are.

use iced::advanced::{Renderer as _, renderer};
use iced::{Color, Point, Rectangle, Renderer, Shadow, Size, Transformation, Vector, border};

use super::Card;
use crate::theme::board::{HALO, MARK, PORT, RING, SPECK};
use crate::theme::{Scheme, opacity, radius, spacing, stroke};

/// Draws on `card`, which lies at `place` among the cards, its ring, its ports and its grip.
pub(super) fn adorn<Key>(
    renderer: &mut Renderer,
    scheme: &Scheme,
    card: &Card<Key>,
    place: Rectangle,
    onto: Transformation,
) {
    let zoom = onto.scale_factor();
    let dot = |at: Point, radius: f32| renderer::Quad {
        bounds: Rectangle::new(at * onto, Size::ZERO).expand(radius * zoom),
        border: border::rounded(radius * zoom),
        ..renderer::Quad::default()
    };
    renderer.with_transformation(onto.inverse(), |renderer| {
        if let Some(color) = card.ring {
            // as wide as it is zoomed, and on the screen no thinner however far out
            let width = (RING.0 * zoom).max(RING.1);
            let ring = renderer::Quad {
                bounds: place * onto,
                border: border::rounded(radius::M * zoom)
                    .color(color)
                    .width(width),
                ..renderer::Quad::default()
            };
            renderer.fill_quad(ring, Color::TRANSPARENT);
        }
        for (nth, color) in card
            .marks
            .iter()
            .enumerate()
        {
            // each a little further out than the last, and on the screen no nearer to it
            // however far out, so that none lies over the edge of the card
            let width = (stroke::THICK * zoom).max(stroke::MEDIUM);
            let out = (nth + 1) as f32 * (MARK * zoom).max(width + stroke::THIN);
            let mark = renderer::Quad {
                bounds: (place * onto).expand(out),
                border: border::rounded(radius::M * zoom + out)
                    .color(*color)
                    .width(width),
                ..renderer::Quad::default()
            };
            renderer.fill_quad(mark, Color::TRANSPARENT);
        }
        for (_, at) in card.ports(place) {
            renderer.fill_quad(dot(at, PORT), scheme.outline);
        }
        if card.least.is_some() {
            // three dots along the corner
            let (near, far) = (spacing::S, spacing::S + PORT);
            for (x, y) in [
                (near, near),
                (far, near),
                (near, far),
            ] {
                let at = Point::new(place.x + place.width - x, place.y + place.height - y);
                renderer.fill_quad(dot(at, SPECK), scheme.outline);
            }
        }
    });
}

/// Draws around a card at `place` the halo that singles it out, for what it holds to cover.
pub(super) fn halo(
    renderer: &mut Renderer,
    scheme: &Scheme,
    place: Rectangle,
    onto: Transformation,
) {
    let zoom = onto.scale_factor();
    // as far as it is zoomed, and on the screen no less however far out
    let reach = (HALO.0 * zoom).max(HALO.1);
    let color = scheme
        .primary
        .color
        .scale_alpha(opacity::FAINT);
    let glow = renderer::Quad {
        bounds: (place * onto).expand(reach / 2.0),
        border: border::rounded(radius::M * zoom + reach / 2.0),
        shadow: Shadow {
            color,
            offset: Vector::ZERO,
            blur_radius: reach,
        },
        ..renderer::Quad::default()
    };
    renderer.with_transformation(onto.inverse(), |renderer| renderer.fill_quad(glow, color));
}

/// Draws the box that selects what it touches, which lies at `swept` in the window.
pub(super) fn sweep(
    renderer: &mut Renderer,
    scheme: &Scheme,
    swept: Rectangle,
) {
    let color = scheme.primary.color;
    let edged = renderer::Quad {
        bounds: swept,
        border: border::color(color).width(stroke::THIN),
        ..renderer::Quad::default()
    };
    renderer.fill_quad(edged, color.scale_alpha(opacity::TINT));
}
