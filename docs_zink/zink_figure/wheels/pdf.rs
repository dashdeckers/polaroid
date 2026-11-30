//! The wheel figure as PDF: its text and its outlines against poppler's render.

use zink_list::{Command, List};
use zink_raster::{Image, Settings, Simd};
use zink_testkit::pixels::{self, Diff};

use super::{drawn, wheel_figure};
use crate::gallery::wheels;
use crate::poppler;

/// `list` at 2× on one thread at the baseline SIMD level: the pinned
/// reference a PDF's poppler render is compared with.
fn pinned(list: &List) -> Image {
    let bounds = zink_list::Bounds::of(list, &mut zink_list::Outlines::default());
    let area = zink_list::kurbo::Rect::from_origin_size((0.0, 0.0), list.size);
    zink_raster::Renderer::new(Settings::default().simd(Simd::Baseline))
        .render(list, &bounds, area, 2.0)
        .expect("the list renders")
}

/// `pdf` rendered by `pdftoppm -r 192` against `reference`.
fn round_trip(
    pdf: &[u8],
    reference: &Image,
) -> Diff {
    let back = poppler::render(pdf, 192.0);
    let a = pixels::Image::new(back.width, back.height, &back.rgba).expect("whole pixels");
    let b = pixels::Image::new(reference.width, reference.height, &reference.rgba)
        .expect("whole pixels");
    Diff::between(&a, &b, 16).expect("one size")
}

/// Whitespace runs as one space, ends trimmed.
fn words(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn wheels_pdf() {
    // Tile scores measured with text and with outlined glyphs; the text's
    // are bound by poppler's glyph placement.
    for (name, fig, [text_score, outlined_score]) in [
        ("wheels", wheel_figure(false), [0.0756, 0.0204]),
        (
            "hatched",
            wheels::hatched(&wheels::simulate(), false),
            [0.0756, 0.0224],
        ),
    ] {
        let (_, list) = drawn(&fig);
        let reference = pinned(&list);
        let text =
            zink_pdf::write(&list, &zink_pdf::Options::default()).expect("the figure writes");
        let outlined = zink_pdf::write(&list, &zink_pdf::Options::default().outlined(true))
            .expect("the figure writes");
        let (t, o) = (
            round_trip(&text, &reference),
            round_trip(&outlined, &reference),
        );
        eprintln!(
            "{name} PDF: {} bytes (outlined {}); tile scores {:.4} at {:?}, outlined {:.4} at {:?}",
            text.len(),
            outlined.len(),
            t.tile_score(),
            t.worst_tile(),
            o.tile_score(),
            o.worst_tile()
        );
        assert!(t.tile_score() <= 1.25 * text_score, "{name}: text");
        assert!(o.tile_score() <= 1.25 * outlined_score, "{name}: outlines");
        assert!(outlined_score <= 0.05);

        let extracted = words(&poppler::text(&text));
        for label in [
            "Hub vibration and bearing temperature",
            "Wheel: RL",
            "speed [km/h]",
            "min. count",
        ] {
            assert!(extracted.contains(label), "{name}: {label:?}");
        }
        for command in &list.commands {
            if let Command::Glyphs(run) = command {
                assert!(
                    extracted.contains(&words(&run.text)),
                    "{name}: {:?}",
                    run.text
                );
            }
        }
        // One font: the 64 runs are all DejaVu Sans.
        let fonts = poppler::fonts(&text);
        assert_eq!(fonts.len(), 1, "{name}: {fonts:?}");
        assert!(
            fonts[0]
                .name
                .ends_with("+DejaVuSans")
                && fonts[0].embedded
                && fonts[0].subset,
            "{name}: {fonts:?}"
        );
        assert_eq!(words(&poppler::text(&outlined)), "");
        assert_eq!(poppler::fonts(&outlined), []);
    }
}
