use super::{
    MAX_TITLE_UNITS, WindowConfig,
    input::{Input, dpi},
    pixels::Pixels,
};
use crate::{Color, Framebuffer, Rect, native::WindowEvent};
use tracing::info_span;
use winit::{
    dpi::PhysicalPosition,
    event::{ElementState, Ime, MouseButton as Button, WindowEvent as Event},
    keyboard::{Key, NamedKey},
};

fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

#[test]
fn presentation_preserves_rgb_and_clips_exactly() {
    let _trace = trace();
    let (mut image, mut frame) = info_span!("arrange").in_scope(|| {
        let mut frame = Framebuffer::new(3, 2).expect("fixture");
        frame.clear(Color::rgba(12, 34, 56, 78));
        (Pixels::default(), frame)
    });
    info_span!("act").in_scope(|| {
        image.update(&frame, None).expect("initial");
        frame.clear(Color::rgba(90, 87, 65, 43));
        image
            .update(&frame, Some(Rect::new(-1, 1, 3, i32::MAX)))
            .expect("clipped");
    });
    info_span!("assert").in_scope(|| {
        assert_eq!(
            image.rgb,
            [
                0x000c_2238,
                0x000c_2238,
                0x000c_2238,
                0x005a_5741,
                0x005a_5741,
                0x000c_2238
            ]
        );
    });
    let resized = Framebuffer::new(2, 3).expect("same area");
    image
        .update(&resized, Some(Rect::new(0, 0, 1, 1)))
        .expect("replace");
    assert_eq!(image.rgb, [0; 6]);
    assert_eq!((image.width, image.height), (2, 3));
}

#[test]
fn bounds_and_integer_scale() {
    let _trace = trace();
    let title = info_span!("arrange").in_scope(|| "😀".repeat(MAX_TITLE_UNITS / 2));
    let config = info_span!("act")
        .in_scope(|| WindowConfig::new(&title, 4096, 4096))
        .expect("max area");
    let _assert = info_span!("assert").entered();
    assert_eq!(
        (config.width(), config.height(), config.title()),
        (4096, 4096, title.clone())
    );
    for bad in ["", "a\0b", &format!("{title}x")] {
        assert!(WindowConfig::new(bad, 1, 1).is_err());
    }
    for (width, height) in [(1, 0), (0, 1), (4097, 4096), (u32::MAX, 1)] {
        assert!(WindowConfig::new("test", width, height).is_err());
    }
    for (factor, expected) in [(1.0, 96), (1.25, 120), (1.5, 144), (2.0, 192)] {
        assert_eq!(dpi(factor).expect("valid"), expected);
    }
    for factor in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
        assert!(dpi(factor).is_err());
    }
}

#[test]
fn ordered_device_input_and_bounds() {
    use super::super::{
        CompositionPhase, MAX_COMPOSITION_UNITS, MAX_WINDOW_EVENTS, ModifierState, MouseButton,
    };
    let _trace = trace();
    let mut input = info_span!("arrange").in_scope(Input::default);
    info_span!("act").in_scope(|| {
        input
            .cursor(PhysicalPosition::new(-1.6, 100.4))
            .expect("coordinates");
        input
            .button(ElementState::Released, Button::Left)
            .expect("click");
        input
            .key(
                &Key::Named(NamedKey::Tab),
                ElementState::Pressed,
                false,
                Some("\t"),
            )
            .expect("key");
        input
            .key(
                &Key::Character("x".into()),
                ElementState::Pressed,
                true,
                Some("X"),
            )
            .expect("repeat");
        input
            .event(Event::Ime(Ime::Preedit("拼".into(), None)))
            .expect("preedit");
        input
            .event(Event::Ime(Ime::Commit("拼音".into())))
            .expect("commit");
    });
    let _assert = info_span!("assert").entered();
    assert_eq!(
        input.events,
        [
            WindowEvent::PointerMove { x: -2, y: 100 },
            WindowEvent::PointerUp {
                x: -2,
                y: 100,
                button: MouseButton::Left
            },
            WindowEvent::KeyDown {
                virtual_key: 9,
                repeated: false,
                modifiers: ModifierState::NONE
            },
            WindowEvent::KeyDown {
                virtual_key: 88,
                repeated: true,
                modifiers: ModifierState::NONE
            },
            WindowEvent::TextInput { character: 'X' },
            WindowEvent::TextComposition {
                phase: CompositionPhase::Started,
                text: String::new()
            },
            WindowEvent::TextComposition {
                phase: CompositionPhase::Updated,
                text: "拼".into()
            },
            WindowEvent::TextComposition {
                phase: CompositionPhase::Committed,
                text: "拼音".into()
            },
        ]
    );
    assert!(
        input
            .event(Event::Ime(Ime::Commit(
                "😀".repeat(MAX_COMPOSITION_UNITS / 2 + 1)
            )))
            .is_err()
    );
    input.events.clear();
    for _ in 0..MAX_WINDOW_EVENTS {
        input.push(WindowEvent::FocusGained).expect("fits");
    }
    assert!(input.push(WindowEvent::FocusLost).is_err());
    assert_eq!(input.events.len(), MAX_WINDOW_EVENTS);
}

#[test]
fn startup_and_monitor_transition_use_physical_dimensions() {
    let _trace = trace();
    let mut input = info_span!("arrange").in_scope(Input::default);
    info_span!("act").in_scope(|| {
        for scale in [1.0, 1.0, 1.5, 1.5] {
            input.scale(scale).expect("monitor");
        }
        input
            .event(Event::Resized(winit::dpi::PhysicalSize::new(1200, 900)))
            .expect("resize");
        input
            .event(Event::Resized(winit::dpi::PhysicalSize::new(0, 0)))
            .expect("minimize");
        input.event(Event::CloseRequested).expect("close request");
    });
    let _assert = info_span!("assert").entered();
    assert_eq!(
        input.events,
        [
            WindowEvent::DpiChanged { dpi: 96 },
            WindowEvent::DpiChanged { dpi: 144 },
            WindowEvent::Resized {
                width: 1200,
                height: 900
            },
            WindowEvent::Resized {
                width: 0,
                height: 0
            },
            WindowEvent::CloseRequested,
        ]
    );
}

#[test]
fn appkit_startup_preserves_real_loss_and_ignores_only_stale_initial_blur() {
    let _trace = trace();
    let _test = info_span!("appkit_initial_focus").entered();
    for (observations, expected) in [
        // Actual cold-launch order when the delegate becomes key synchronously.
        (
            vec![(true, true), (false, true)],
            vec![WindowEvent::FocusGained],
        ),
        (
            vec![(false, false), (true, true)],
            vec![WindowEvent::FocusLost, WindowEvent::FocusGained],
        ),
        (vec![(false, false)], vec![WindowEvent::FocusLost]),
        (
            vec![(true, true), (false, false)],
            vec![WindowEvent::FocusGained, WindowEvent::FocusLost],
        ),
        // Once initialized, a queued blur must cancel input even if the
        // window regained key status before its callback ran.
        (
            vec![(true, true), (false, true), (false, true), (true, true)],
            vec![
                WindowEvent::FocusGained,
                WindowEvent::FocusLost,
                WindowEvent::FocusGained,
            ],
        ),
    ] {
        let mut input = info_span!("arrange").in_scope(Input::default);
        info_span!("act", ?observations).in_scope(|| {
            for &(focused, is_key) in &observations {
                input.appkit_focus(focused, || is_key).expect("focus");
            }
            input
                .key(
                    &Key::Named(NamedKey::Enter),
                    ElementState::Pressed,
                    false,
                    None,
                )
                .expect("Return");
        });
        let _assert = info_span!("assert").entered();
        assert!(matches!(
            input.events.pop(),
            Some(WindowEvent::KeyDown {
                virtual_key: 13,
                ..
            })
        ));
        assert_eq!(input.events, expected);
    }
}
