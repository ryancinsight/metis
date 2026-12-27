//! Contrast of white labels over the themed fills.

use super::super::{BADGE_CLOSED, BADGE_READY};
use super::FormTokens;
use crate::commands::ApplicationTheme;
use metis_ui_lang::Color;

/// WCAG 2.2 relative luminance of an opaque sRGB color.
fn luminance(color: Color) -> f64 {
    let linear = |channel: u8| {
        let value = f64::from(channel) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126f64.mul_add(
        linear(color.r),
        0.7152f64.mul_add(linear(color.g), 0.0722 * linear(color.b)),
    )
}

/// WCAG 2.2 contrast ratio between two opaque colors.
fn contrast(first: Color, second: Color) -> f64 {
    let (first, second) = (luminance(first), luminance(second));
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

fn white_contrast(background: Color) -> f64 {
    contrast(Color::WHITE, background)
}

/// Fractions sampled along each fill; the extremes are the stops and the
/// interior points guard the premultiplied interpolation between them.
const SAMPLES: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

#[test]
fn white_labels_keep_minimum_contrast_across_every_themed_fill() {
    // Criterion 1.4.3: 4.5:1 for text below 18.66 px bold. Control labels
    // are 14 px bold; the header's 22 px bold title would need only 3:1.
    for theme in [
        ApplicationTheme::System,
        ApplicationTheme::Dark,
        ApplicationTheme::HighContrast,
    ] {
        let palette = FormTokens::for_theme(theme);
        for (name, fill) in [
            ("control", &palette.control()),
            ("header", &palette.header()),
        ] {
            for fraction in SAMPLES {
                let color = fill.color_at_fraction(fraction);
                let ratio = white_contrast(color);
                assert!(
                    ratio >= 4.5,
                    "{theme:?} {name} at {fraction}: {color:?} gives {ratio:.2}:1"
                );
            }
        }
    }
}

#[test]
fn status_badge_colors_stay_legible_over_each_header() {
    // 13 px regular text needs 4.5:1 across the whole header gradient.
    for theme in [
        ApplicationTheme::System,
        ApplicationTheme::Dark,
        ApplicationTheme::HighContrast,
    ] {
        let header = FormTokens::for_theme(theme).header();
        for badge in [BADGE_READY, BADGE_CLOSED] {
            for fraction in SAMPLES {
                let background = header.color_at_fraction(fraction);
                let ratio = contrast(badge, background);
                assert!(
                    ratio >= 4.5,
                    "{theme:?} {badge:?} over {background:?}: {ratio:.2}:1"
                );
            }
        }
    }
}

#[test]
fn themed_text_meets_its_size_threshold_on_its_panel() {
    // Every themed run is below the large-text bounds (24 px regular,
    // 18.66 px bold): headings are 16 px bold and the rate readout 18 px
    // bold, so each pair needs 4.5:1.
    for theme in [
        ApplicationTheme::System,
        ApplicationTheme::Dark,
        ApplicationTheme::HighContrast,
    ] {
        let palette = FormTokens::for_theme(theme);
        let pairs = [
            (
                "command status on the command bar",
                palette.muted,
                palette.panel,
            ),
            (
                "labels and output lines on a card",
                palette.muted,
                palette.surface,
            ),
            ("headings on a card", palette.text, palette.surface),
            ("rate readout on a card", palette.readout, palette.surface),
        ];
        for (name, text, background) in pairs {
            let ratio = contrast(text, background);
            assert!(
                ratio >= 4.5,
                "{theme:?} {name}: {text:?} on {background:?} gives {ratio:.2}:1"
            );
        }
    }
}

#[test]
fn the_focus_ring_stands_out_from_every_fill_it_borders() {
    // Criterion 1.4.11: a focus indicator needs 3:1 against adjacent colors.
    // The ring sits in a gap over the page, the command bar or a card.
    for theme in [
        ApplicationTheme::System,
        ApplicationTheme::Dark,
        ApplicationTheme::HighContrast,
    ] {
        let palette = FormTokens::for_theme(theme);
        for (name, fill) in [
            ("page", palette.page),
            ("command bar", palette.panel),
            ("card", palette.surface),
        ] {
            let ratio = contrast(FormTokens::for_theme(theme).focus, fill);
            assert!(ratio >= 3.0, "{theme:?} ring on {name}: {ratio:.2}:1");
        }
    }
}

#[test]
fn contrast_matches_the_published_reference_points() {
    // WCAG's end points: white on black is 21:1 and white on white 1:1.
    assert!((white_contrast(Color::BLACK) - 21.0).abs() < 1e-12);
    assert!((white_contrast(Color::WHITE) - 1.0).abs() < 1e-12);
}

// The stops are opaque, so interpolation reduces to a rational weighted
// sum of bytes at (2y + 1)/(2h). Round once with integer arithmetic,
// independently of the gradient constructor, direction and rasterizer.
fn expected_fill(palette: &FormTokens, y: i32, height: i32) -> Color {
    let (first, last) = (palette.control_start, palette.control_end);
    let mix = |left: u8, right: u8| {
        let end = 2 * y + 1;
        let total = 2 * height;
        let sum = i32::from(left) * (total - end) + i32::from(right) * end;
        u8::try_from((sum + height) / total).expect("convex combination")
    };
    Color::rgb(
        mix(first.r, last.r),
        mix(first.g, last.g),
        mix(first.b, last.b),
    )
}

#[test]
fn toolbar_spacing_focus_and_disabled_paint_follow_live_theme_changes() {
    use crate::{FocusOrigin, FrontendApp};
    use metis_ipc::MemoryTransport;
    use tracing::info_span;
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let (mut app, peer) = info_span!("arrange").in_scope(|| {
        let (client, peer) = MemoryTransport::pair();
        (FrontendApp::new(client, 800, 600).expect("form"), peer)
    });
    // Light -> dark -> contrast -> light on one retained document. The
    // return trip catches stale palette caches and uncleared outlines.
    let modes = [
        (ApplicationTheme::System, &super::tokens::LIGHT),
        (ApplicationTheme::Dark, &super::tokens::DARK),
        (
            ApplicationTheme::HighContrast,
            &super::tokens::HIGH_CONTRAST,
        ),
        (ApplicationTheme::System, &super::tokens::LIGHT),
    ];
    for (mode, palette) in modes {
        let _case = info_span!("toolbar", ?mode).entered();
        let button = "command-menu-toggle";
        let (a, b) = info_span!("act").in_scope(|| {
            app.set_theme(mode).expect("theme");
            assert!(
                app.focus_control(button, FocusOrigin::Pointer)
                    .expect("focus")
            );
            (
                app.painted_rect(button).expect("menu"),
                app.painted_rect("command-focus-patient").expect("patient"),
            )
        });
        let x = a.x + a.width / 2;
        // The authored button shadow extends into the gap. Preserve the
        // actual samples there, including their compositing over the panel.
        let rest = [5, 4, 3, 2, 1].map(|dy| app.framebuffer().get_pixel(x, a.y - dy));
        info_span!("assert", state = "normal").in_scope(|| {
            assert_eq!(rest[0], palette.panel);
            assert_eq!(b.x - a.x - a.width, super::tokens::GAP);
            assert_eq!(a.height, 44);
            let frame = app.framebuffer();
            let label = app.painted_rect("commands-label").expect("label");
            let has_ink = (label.y..label.y + label.height).any(|y| {
                (label.x..label.x + label.width)
                    .any(|x| frame.get_pixel(x, y) == palette.action_text)
            });
            assert!(has_ink, "missing button label ink");
            // CSS 180 degrees runs from top to bottom. Sample the clear
            // center column at the first and last pixel centers.
            for y in [0, a.height - 1] {
                let fill = frame.get_pixel(x, a.y + y);
                assert_eq!(fill, expected_fill(palette, y, a.height));
                assert!(contrast(fill, palette.action_text) >= 4.5);
            }
        });
        assert!(
            app.focus_control(button, FocusOrigin::Keyboard)
                .expect("keyboard")
        );
        info_span!("assert", state = "focus").in_scope(|| {
            let pixel = |offset| app.framebuffer().get_pixel(x, a.y - offset);
            assert_eq!(app.painted_rect(button), Some(a));
            assert_eq!(
                [pixel(5), pixel(4), pixel(3), pixel(2), pixel(1)],
                [rest[0], palette.focus, palette.focus, rest[3], rest[4]]
            );
            for background in [pixel(5), pixel(2), rest[1], rest[2]] {
                assert!(contrast(pixel(4), background) >= 3.0);
            }
        });
    }
    drop(peer);
    app.init(std::process::id(), [1; 16])
        .expect_err("closed peer");
    app.toggle_command_menu().expect("menu");
    for (mode, palette) in modes {
        let _case = info_span!("disabled", ?mode).entered();
        info_span!("act").in_scope(|| app.set_theme(mode).expect("theme"));
        info_span!("assert").in_scope(|| {
            let rect = app.painted_rect("command-copy-result").expect("copy");
            let frame = app.framebuffer();
            let fill = frame.get_pixel(rect.x + rect.width / 2, rect.y + 4);
            assert_eq!(fill, palette.disabled);
            assert!(
                !app.focus_order()
                    .expect("order")
                    .iter()
                    .any(|id| id == "command-copy-result")
            );
            let ink = (rect.y + 4..rect.y + rect.height - 4)
                .flat_map(|y| {
                    (rect.x + 4..rect.x + rect.width - 4).map(move |x| frame.get_pixel(x, y))
                })
                .find(|p| *p == palette.disabled_text)
                .expect("disabled ink");
            assert!(contrast(ink, fill) >= 4.5);
        });
    }
}
