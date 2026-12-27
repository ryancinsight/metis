//! Physical pixels, independently of palette projection and DOM style values.
#![cfg(not(target_arch = "wasm32"))]
use metis_frontend::{ApplicationCommand, FocusOrigin, FrontendApp};
use metis_ipc::MemoryTransport;
use metis_platform::Color;
use metis_platform::native::{
    ModifierState, NativeApplication, NativeDriver, WindowEvent,
    controls::{Control, ControlTheme, Panel},
};
use tracing::info_span;

fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

// Reconstruct relative luminance from the final 8-bit sRGB samples. The
// product comparison keeps the threshold inclusive without rounding ratios.
fn contrast(first: Color, second: Color, minimum: f64) {
    let luminance = |color: Color| {
        assert_eq!(color.a, 255);
        let linear = |channel| {
            let c = f64::from(channel) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b) + 0.05
    };
    let a = luminance(first);
    let b = luminance(second);
    assert!(
        a.max(b) >= minimum * a.min(b),
        "{first:?} vs {second:?}: {} < {minimum}",
        a.max(b) / a.min(b)
    );
}

fn pixel<A: NativeApplication>(driver: &NativeDriver<A>, x: i32, y: i32) -> Color {
    let frame = driver.frame();
    let index = (usize::try_from(y).expect("row") * usize::try_from(frame.width).expect("width")
        + usize::try_from(x).expect("column"))
        * 4;
    assert_eq!(frame.rgba[index + 3], 255);
    Color::rgb(
        frame.rgba[index],
        frame.rgba[index + 1],
        frame.rgba[index + 2],
    )
}

fn native(theme: ControlTheme) {
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                400,
                400,
                "Actions",
                [
                    Control::button(1, "Apply"),
                    Control::button(2, "Apply").disabled(),
                    Control::section(3, "Settings"),
                    Control::switch(4, "Enabled", true),
                ],
                |_, change| panic!("focus must not dispatch {change:?}"),
            )
            .expect("panel")
            .with_theme(theme)
            .expect("theme"),
        )
        .expect("driver")
    });
    let bounds = |id| driver.application().controls().bounds(id).expect("row");
    let (a, b) = (bounds(1), bounds(2));
    let x = a.x + a.width / 2;
    let palette = theme.palette;
    info_span!("assert", state = "rest").in_scope(|| {
        let gap = b.y - (a.y + a.height);
        assert_eq!(gap, theme.metrics.base_unit);
        assert_eq!(a.height, gap * theme.metrics.button_height_units);
        let toggle = bounds(4);
        let right = toggle.x + toggle.width - 2 * gap;
        let center = toggle.y + 2 * gap + 3 * gap / 2;
        let track = pixel(&driver, right - 4 * gap, center);
        let knob = pixel(&driver, right - 3 * gap / 2, center);
        assert_eq!((track, knob), (palette.accent, palette.surface));
        contrast(track, knob, 3.0);
        for y in a.y + a.height..b.y {
            assert_eq!(pixel(&driver, x, y), palette.paper);
        }
        for (row, fill, text) in [
            (a, palette.button, palette.button_ink),
            (b, palette.button_disabled, palette.button_ink_disabled),
        ] {
            let paint = pixel(&driver, x, row.y + gap);
            assert_eq!(paint, fill);
            let ink = (row.y + gap..row.y + row.height - gap)
                .flat_map(|y| (row.x + gap..row.x + row.width - gap).map(move |x| (x, y)))
                .map(|(x, y)| pixel(&driver, x, y))
                .find(|p| *p == text)
                .expect("opaque text sample");
            contrast(ink, paint, 4.5);
        }
    });
    let tab = || WindowEvent::KeyDown {
        virtual_key: 9,
        repeated: false,
        modifiers: ModifierState::NONE,
    };
    info_span!("act").in_scope(|| driver.dispatch(&[tab()]).expect("Tab"));
    info_span!("assert", state = "focus").in_scope(|| {
        assert_eq!(driver.application().controls().focused(), Some(1));
        let ring = pixel(&driver, x, a.y);
        assert_eq!(ring, palette.button_focus);
        let width = (0..a.height)
            .take_while(|dy| pixel(&driver, x, a.y + dy) == ring)
            .count();
        assert_eq!(width, 2);
        contrast(ring, pixel(&driver, x, a.y - 1), 3.0);
        contrast(
            ring,
            pixel(&driver, x, a.y + i32::try_from(width).expect("width")),
            3.0,
        );
    });
    driver.dispatch(&[tab()]).expect("next");
    assert_eq!(driver.application().controls().focused(), Some(3));
    assert_eq!(pixel(&driver, x, a.y + 2), palette.button);
}

#[test]
fn light_focus_contrasts_with_both_adjacent_pixels() {
    let _trace = trace();
    let light = ControlTheme::light();
    assert_eq!(light.metrics.base_unit, 8);
    assert_eq!(light.palette.button, Color::rgb(29, 84, 203));
    native(light);
}

#[test]
fn closed_session_disables_copy_and_returns_focus_to_menu_anchor() {
    let _trace = trace();
    let (mut app, peer) = info_span!("arrange").in_scope(|| {
        let (client, peer) = MemoryTransport::pair();
        let mut app = FrontendApp::new(client, 800, 600).expect("form");
        app.toggle_command_menu().expect("menu");
        assert!(
            app.focus_control("command-copy-result", FocusOrigin::Keyboard)
                .expect("focus")
        );
        (app, peer)
    });
    info_span!("act").in_scope(|| {
        drop(peer);
        app.init(std::process::id(), [1; 16])
            .expect_err("closed transport");
    });
    info_span!("assert").in_scope(|| {
        let copy = ApplicationCommand::CopyResult;
        assert!(!app.command_enabled(copy));
        let status = app.command_status().to_owned();
        assert!(!app.activate_shortcut(copy.accelerator()).expect("shortcut"));
        app.activate_command(copy).expect("disabled command");
        assert!(app.command_menu_open());
        assert_eq!(app.command_status(), status);
        assert_eq!(app.focused_control(), "command-menu-toggle");
        assert!(
            !app.focus_control("command-copy-result", FocusOrigin::Keyboard)
                .expect("focus")
        );
    });
}

#[test]
fn compact_and_high_contrast_keep_enablement_and_physical_focus() {
    let _trace = trace();
    let dark = ControlTheme::dark_compact();
    let high = ControlTheme::high_contrast();
    assert_eq!(dark.metrics.base_unit, 6);
    assert_eq!(dark.palette.button, Color::rgb(58, 63, 75));
    assert_eq!(high.metrics.base_unit, 8);
    assert_eq!(high.palette.paper, Color::BLACK);
    assert_eq!(high.palette.button, Color::rgb(0, 0, 255));
    assert_eq!(high.palette.button_focus, Color::rgb(255, 255, 0));
    assert_eq!(high.palette.accent, Color::rgb(0, 255, 255));
    assert_eq!(high.palette.button_ink_disabled, Color::rgb(192, 192, 192));
    for theme in [dark, high] {
        let _span = info_span!("panel", ?theme).entered();
        native(theme);
    }
}

#[test]
fn failed_event_receipt_repaints_disabled_copy_before_returning() {
    let _trace = trace();
    let mut app = info_span!("arrange").in_scope(|| {
        let (client, peer) = MemoryTransport::pair();
        let mut app = FrontendApp::new(client, 800, 600).expect("form");
        app.toggle_command_menu().expect("menu");
        assert!(
            app.focus_control("command-copy-result", FocusOrigin::Keyboard)
                .expect("focus")
        );
        drop(peer);
        app
    });
    info_span!("act").in_scope(|| app.recv_event().expect_err("closed peer"));
    info_span!("assert").in_scope(|| {
        assert_eq!(app.focused_control(), "command-menu-toggle");
        assert!(
            !app.focus_order()
                .expect("order")
                .iter()
                .any(|id| id == "command-copy-result")
        );
        let rect = app.painted_rect("command-copy-result").expect("copy");
        assert_eq!(
            app.framebuffer()
                .get_pixel(rect.x + rect.width / 2, rect.y + 4),
            ControlTheme::light().palette.button_disabled
        );
    });
}
