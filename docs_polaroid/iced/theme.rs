//! The theme by itself: what reads on what, how colours mix, and the faces of its text.

use iced::Color;
use iced::font::Family;
use iced::widget::button::Status;
use iced::widget::{column, text};
use polaroid_iced::theme::{self, DARK, LIGHT, Scheme, contrast, font, over, size};

use super::{Result, simulator};

/// What WCAG asks of text on its ground.
const TEXT: f32 = 4.5;

#[test]
fn a_theme_gives_its_scheme_back() {
    assert_eq!(Scheme::of(&theme::light()), &LIGHT);
    assert_eq!(Scheme::of(&theme::dark()), &DARK);
}

#[test]
fn every_role_reads_on_its_colour_and_on_its_container() {
    for scheme in [&LIGHT, &DARK] {
        for role in [
            scheme.primary,
            scheme.secondary,
            scheme.tertiary,
            scheme.error,
            scheme.success,
            scheme.warning,
        ] {
            assert!(contrast(role.on, role.color) >= TEXT, "{role:?}");
            assert!(
                contrast(role.on_container, role.container) >= TEXT,
                "{role:?}"
            );
        }
    }
}

#[test]
fn text_reads_on_every_surface_plain_quiet_warning_and_in_error() {
    for scheme in [&LIGHT, &DARK] {
        for ground in [
            scheme.surface,
            scheme.surface_container_lowest,
            scheme.surface_container_low,
            scheme.surface_container,
            scheme.surface_container_high,
            scheme.surface_container_highest,
        ] {
            for ink in [
                scheme.on_surface,
                scheme.on_surface_variant,
                scheme.warning.color,
                scheme.error.color,
            ] {
                assert!(contrast(ink, ground) >= TEXT, "{ink:?} on {ground:?}");
            }
        }
        assert!(contrast(scheme.inverse_on_surface, scheme.inverse_surface) >= TEXT);
        // a placeholder, and a value that is the default, in the well of a field
        assert!(contrast(scheme.outline, scheme.surface_container_lowest) >= TEXT);
    }
}

#[test]
fn a_button_that_takes_no_press_is_quiet_whatever_its_role_and_its_word_reads() {
    for theme in [theme::light(), theme::dark()] {
        let scheme = Scheme::of(&theme);
        let ground = scheme.surface_container_high;
        let tonal = theme::button::tonal(&theme, Status::Disabled);
        assert_eq!(tonal.background, Some(ground.into()));
        assert_eq!(theme::button::filled(&theme, Status::Disabled), tonal);
        // no less than WCAG asks of a part of a control, and less than one that takes a press
        let pressed = contrast(
            scheme
                .secondary
                .on_container,
            scheme
                .secondary
                .container,
        );
        assert!((3.0..pressed).contains(&contrast(tonal.text_color, ground)));
        let sign = theme::button::icon(&theme, Status::Disabled);
        assert_eq!(
            sign.background,
            Some(
                ground
                    .scale_alpha(0.0)
                    .into()
            )
        );
    }
}

#[test]
fn a_layer_over_a_colour_mixes_them_by_its_opacity() {
    let (base, layer) = (Color::BLACK, Color::WHITE);
    assert_eq!(over(base, layer, 0.0), base);
    assert_eq!(over(base, layer, 1.0), layer);
    assert_eq!(over(base, layer, 0.5), Color::from_rgb(0.5, 0.5, 0.5));
    // over nothing it is the layer alone, as see-through as it is laid
    assert_eq!(
        over(Color::TRANSPARENT, layer, 0.08),
        layer.scale_alpha(0.08)
    );
    assert_eq!(over(Color::TRANSPARENT, layer, 0.0), Color::TRANSPARENT);
}

#[test]
fn text_is_set_in_the_faces_of_the_plots_on_lines_of_whole_pixels() -> Result {
    let settings = theme::settings();
    assert_eq!(settings.fonts.len(), zink_fonts::ALL.len());
    assert_eq!(settings.font, font::SANS);
    assert_eq!(font::SANS.family, Family::Name(zink_fonts::SANS));
    assert_eq!(font::MONO.family, Family::Name(zink_fonts::MONO));
    assert_eq!(settings.text_size.0, size::TEXT);
    assert_eq!(settings.line_height, theme::LINE_HEIGHT);
    // rows of whole pixels are drawn crisp
    for size in [
        size::FINE,
        size::NOTE,
        size::TEXT,
        size::TITLE,
        size::HEADING,
    ] {
        let mut simulator = simulator::<()>(column![text("set").size(size)]);
        let tall = simulator
            .find("set")?
            .bounds()
            .height;
        assert_eq!(tall, tall.round());
        assert_eq!(tall, theme::line(size));
    }
    Ok(())
}

#[test]
fn a_card_is_filled_a_step_above_the_window_and_outlined_quietly() {
    for theme in [theme::light(), theme::dark()] {
        let scheme = Scheme::of(&theme);
        let card = theme::container::card(&theme);
        assert_eq!(
            card.background,
            Some(
                scheme
                    .surface_container_low
                    .into()
            )
        );
        assert_eq!(card.border.color, scheme.outline_variant);
        assert_eq!(card.border.width, theme::stroke::THIN);
    }
}
