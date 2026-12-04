//! What a board draws on a card over what it holds: its ring, its ports and its grip.

use iced::advanced::{Renderer as _, renderer};
use iced::{Color, Point, Rectangle, Renderer, Size, Transformation, border};

use super::Card;
use crate::theme::board::{PORT, RING, SPECK};
use crate::theme::{Scheme, radius, spacing};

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
    // in the window's own measure: the software renderer scales no border or radius under a zoom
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
