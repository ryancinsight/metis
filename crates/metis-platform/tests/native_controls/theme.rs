use super::*;
use metis_platform::{
    Color,
    native::controls::{ControlMetrics, ControlPalette, ControlTheme, Layout},
};

fn pixel<A: NativeApplication>(driver: &NativeDriver<A>, x: i32, y: i32) -> Color {
    let width = usize::try_from(driver.frame().width).expect("frame width");
    let ux = usize::try_from(x).expect("nonnegative x");
    let uy = usize::try_from(y).expect("nonnegative y");
    let idx = (uy * width + ux) * 4;
    let rgba = &driver.frame().rgba[idx..idx + 4];
    Color::rgb(rgba[0], rgba[1], rgba[2])
}

fn sample_controls() -> [Control; 5] {
    [
        Control::button(1, "Apply"),
        Control::section(2, "Transform"),
        Control::checkbox(3, "Snap", false),
        Control::button(4, "Locked").disabled(),
        Control::checkbox(5, "Frozen", false).disabled(),
    ]
}

#[test]
fn default_light_geometry_and_pixels() {
    let _trace = trace();
    let _case = info_span!("driver", case = "theme_light_preset").entered();
    assert_eq!(ControlTheme::default(), ControlTheme::light());

    let light = NativeDriver::new(
        Panel::new(400, 500, "Panel", sample_controls(), reset).expect("light panel"),
    )
    .expect("light driver");

    // Light preset: unit = 8, margin = 24, button/section/checkbox height = 56, vertically centered.
    let light_btn = light
        .application()
        .controls()
        .bounds(1)
        .expect("light button");
    let light_sec = light
        .application()
        .controls()
        .bounds(2)
        .expect("light section");
    let light_chk = light
        .application()
        .controls()
        .bounds(3)
        .expect("light checkbox");
    assert_eq!(light_btn.x, 24);
    assert_eq!(light_btn.width, 400 - 48);
    assert_eq!(light_btn.height, 56);
    assert_eq!(light_sec.height, 56);
    assert_eq!(light_chk.height, 56);
    // Total content height: 9*8 + 5*(56+8) + 2*8 = 72 + 320 + 16 = 408; centered shift = (500 - 408)/2 = 46.
    assert_eq!(light_btn.y, 72 + 46);
    assert_eq!(pixel(&light, 0, 0), Color::rgb(240, 244, 249));
    assert_eq!(
        pixel(&light, light_btn.x + 12, light_btn.y + 4),
        Color::rgb(29, 84, 203)
    );
    assert_eq!(
        pixel(&light, light_sec.x + 12, light_sec.y + 4),
        Color::WHITE
    );
}

#[test]
fn dark_compact_geometry_and_pixels() {
    let _trace = trace();
    let _case = info_span!("driver", case = "theme_dark_compact_preset").entered();

    let dark = NativeDriver::new(
        Panel::with_layout_and_theme(
            400,
            500,
            "Panel",
            Layout::column(sample_controls()),
            ControlTheme::dark_compact(),
            reset,
        )
        .expect("dark panel"),
    )
    .expect("dark driver");

    // Dark compact preset: unit = 6, max column width 60*u = 360 centered at x = 20, content_top = 60.
    let dark_btn = dark
        .application()
        .controls()
        .bounds(1)
        .expect("dark button");
    let dark_sec = dark
        .application()
        .controls()
        .bounds(2)
        .expect("dark section");
    let dark_chk = dark
        .application()
        .controls()
        .bounds(3)
        .expect("dark checkbox");
    let dark_dis_btn = dark
        .application()
        .controls()
        .bounds(4)
        .expect("dark disabled button");
    let dark_dis_chk = dark
        .application()
        .controls()
        .bounds(5)
        .expect("dark disabled checkbox");
    assert_eq!(dark_btn, Rect::new(20, 60, 360, 30));
    assert_eq!(dark_sec, Rect::new(20, 96, 360, 30));
    assert_eq!(dark_chk, Rect::new(20, 132, 360, 42));
    assert_eq!(pixel(&dark, 0, 0), Color::rgb(30, 30, 32));
    assert_eq!(
        pixel(&dark, dark_btn.x + 10, dark_btn.y + 4),
        Color::rgb(58, 63, 75)
    );
    assert_eq!(
        pixel(&dark, dark_sec.x + 10, dark_sec.y + 4),
        Color::rgb(34, 39, 50)
    );
    assert_eq!(
        pixel(&dark, dark_chk.x + 10, dark_chk.y + 4),
        Color::rgb(36, 39, 46)
    );
    assert_eq!(
        pixel(&dark, dark_dis_btn.x + 10, dark_dis_btn.y + 4),
        Color::rgb(40, 43, 50)
    );
    assert_eq!(
        pixel(&dark, dark_dis_chk.x + 10, dark_dis_chk.y + 4),
        Color::rgb(34, 34, 34)
    );
}

#[test]
fn dark_compact_choice_preview_and_field_selection_colors() {
    let _trace = trace();
    let _case = info_span!("driver", case = "theme_subcontrols").entered();
    let mut driver = NativeDriver::new(
        Panel::new(
            400,
            400,
            "Inputs",
            [
                Control::text_input(1, "Name", "OpenSDT"),
                Control::dropdown(2, "Mode", ["Wireframe", "Solid", "Shaded"], 0),
            ],
            reset,
        )
        .expect("panel")
        .with_theme(ControlTheme::dark_compact())
        .expect("dark compact"),
    )
    .expect("driver");

    // Focus text input and select all (Ctrl+A) to verify selection highlight color.
    driver
        .dispatch(&[
            key(9, ModifierState::NONE, false),
            key(b'A'.into(), ModifierState::CONTROL, false),
        ])
        .expect("select all");
    let field = driver.application().controls().bounds(1).expect("field");
    let sel_color = Color::rgb(36, 100, 168);
    let mut found_selection = false;
    // Unit = 6; text inset is at (x + 12, y + 24, w - 24, 30); selection bar spans y + 30..y + 48.
    for y in (field.y + 30)..(field.y + 48) {
        for x in (field.x + 12)..(field.x + field.width - 12) {
            if pixel(&driver, x, y) == sel_color {
                found_selection = true;
                break;
            }
        }
        if found_selection {
            break;
        }
    }
    assert!(found_selection, "expected dark selection color");

    // Open dropdown and move preview to option 1.
    driver
        .dispatch(&[
            key(9, ModifierState::NONE, false),
            key(32, ModifierState::NONE, false),
            key(40, ModifierState::NONE, false),
        ])
        .expect("preview dropdown");
    let opt = driver
        .application()
        .controls()
        .option_bounds(2, 1)
        .expect("option 1");
    assert_eq!(pixel(&driver, opt.x + 8, opt.y + 4), Color::rgb(46, 69, 95));
}

#[test]
fn runtime_theme_switch_and_dpi_scaling() {
    let _trace = trace();
    let _case = info_span!("driver", case = "theme_switch_dpi").entered();
    let mut driver = NativeDriver::new(
        Panel::new(
            400,
            420,
            "Playback",
            [
                Control::switch(1, "Enabled", false),
                Control::button(4, "Toggle Theme"),
            ],
            |controls, change| {
                if change.id == 4 {
                    controls.set_theme(ControlTheme::dark_compact())?;
                }
                Ok(())
            },
        )
        .expect("panel"),
    )
    .expect("driver");
    let light_btn = driver.application().controls().bounds(4).expect("button");
    assert_eq!(light_btn.height, 56);
    assert_eq!(
        driver.application().controls().theme(),
        &ControlTheme::light()
    );

    let (x, y) = center(light_btn);
    driver.click(x, y).expect("click toggle theme");
    assert_eq!(driver.frame().damage, Damage::Full);
    assert_eq!(
        driver.application().controls().theme(),
        &ControlTheme::dark_compact()
    );
    let compact_btn = driver.application().controls().bounds(4).expect("button");
    assert_eq!(compact_btn.x, 20);
    assert_eq!(compact_btn.width, 360);
    assert_eq!(compact_btn.height, 30);
    assert_eq!(pixel(&driver, 0, 0), Color::rgb(30, 30, 32));

    // At 192 DPI (2x), base_unit = 6 becomes 12, doubling bounds.
    driver
        .dispatch(&[
            WindowEvent::DpiChanged { dpi: 192 },
            WindowEvent::Resized {
                width: 800,
                height: 840,
            },
        ])
        .expect("scale");
    let scaled_btn = driver
        .application()
        .controls()
        .bounds(4)
        .expect("scaled button");
    assert_eq!(scaled_btn.x, 40);
    assert_eq!(scaled_btn.height, 60);
    assert_eq!(scaled_btn.width, 720);

    // Panel::set_theme also switches cleanly and reports full damage.
    let mut standalone = panel();
    assert_eq!(standalone.take_damage(), Damage::Full);
    standalone
        .set_theme(ControlTheme::dark_compact())
        .expect("panel set_theme");
    assert_eq!(standalone.take_damage(), Damage::Full);
    assert_eq!(standalone.controls().theme(), &ControlTheme::dark_compact());
    let [alpha, red, green, blue] = standalone.framebuffer().pixels()[0].to_be_bytes();
    assert_eq!((alpha, red, green, blue), (255, 30, 30, 32));
}

#[test]
fn invalid_theme_metrics_are_rejected_atomically() {
    let _trace = trace();
    let _case = info_span!("driver", case = "theme_validation").entered();
    let mut app = panel();
    let original_bounds = app.controls().bounds(4).expect("button");
    let cases = [
        ControlMetrics {
            base_unit: 0,
            ..ControlMetrics::standard()
        },
        ControlMetrics {
            base_unit: 65,
            ..ControlMetrics::standard()
        },
        ControlMetrics {
            margin_units: -1,
            ..ControlMetrics::standard()
        },
        ControlMetrics {
            button_height_units: 0,
            ..ControlMetrics::standard()
        },
        ControlMetrics {
            corner_radius_denominator: 0,
            ..ControlMetrics::standard()
        },
        ControlMetrics {
            corner_radius_numerator: -1,
            ..ControlMetrics::standard()
        },
    ];
    for metrics in cases {
        let theme = ControlTheme {
            palette: ControlPalette::dark(),
            metrics,
        };
        let err = app.set_theme(theme).expect_err("invalid theme");
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(app.controls().theme(), &ControlTheme::light());
        assert_eq!(app.controls().bounds(4), Some(original_bounds));
    }
}

#[test]
fn dark_compact_scroll_insets_and_custom_square_corners() {
    let _trace = trace();
    let _case = info_span!("driver", case = "theme_scroll_custom").entered();
    let custom = ControlTheme {
        palette: ControlPalette {
            paper: Color::rgb(12, 14, 18),
            ..ControlPalette::dark()
        },
        metrics: ControlMetrics {
            corner_radius_numerator: 0,
            corner_radius_denominator: 1,
            ..ControlMetrics::compact()
        },
    };
    let mut driver = NativeDriver::new(
        Panel::with_layout_and_theme(
            260,
            180,
            "Scroll",
            Layout::column([
                Control::button(1, "One"),
                Control::button(2, "Two"),
                Control::button(3, "Three"),
                Control::button(4, "Four"),
                Control::button(5, "Five"),
            ]),
            custom,
            reset,
        )
        .expect("custom panel"),
    )
    .expect("driver");

    // Narrow viewport exercises margin_units = 2 (12px at unit = 6).
    let btn1 = driver.application().controls().bounds(1).expect("button 1");
    assert_eq!(btn1.x, 12);
    assert_eq!(btn1.width, 260 - 24);
    assert_eq!(pixel(&driver, 0, 0), Color::rgb(12, 14, 18));
    assert_eq!(pixel(&driver, btn1.x, btn1.y), Color::rgb(62, 78, 111));

    // Shift+Tab wraps to button 5; bottom inset of 4 * 6 = 24 keeps it at y + h <= 156.
    driver
        .dispatch(&[key(9, ModifierState::SHIFT, false)])
        .expect("focus last");
    let last = driver.application().controls().bounds(5).expect("button 5");
    assert_eq!(driver.application().controls().focused(), Some(5));
    assert_eq!(last.y + last.height, 180 - 24);

    // Tab wraps back to button 1; top inset of 10 * 6 = 60 keeps it at y == 60.
    driver
        .dispatch(&[key(9, ModifierState::NONE, false)])
        .expect("focus first");
    let first = driver.application().controls().bounds(1).expect("button 1");
    assert_eq!(driver.application().controls().focused(), Some(1));
    assert_eq!(first.y, 60);
}
