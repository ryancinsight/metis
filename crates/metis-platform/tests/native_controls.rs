//! Observable control behavior through the public retained application driver.
#![cfg(not(target_arch = "wasm32"))]
use metis_platform::native::{
    AccessibilityAction, AccessibilityActionRequest, AccessibilityNode, AccessibilityRole,
    AccessibilityTree, ModifierState, MouseButton, NativeApplication, NativeDriver,
    NativeHostError, WindowEvent,
    controls::{Change, Control, Controls, Panel, Slider, Value},
};
use metis_platform::{Damage, Rect};
use std::cell::RefCell;
use std::io;
use std::rc::Rc;
use tracing::info_span;

#[path = "native_controls/paint.rs"]
mod paint;
#[path = "native_controls/slider.rs"]
mod slider;

type App = Panel<fn(&mut Controls, Change) -> io::Result<()>>;
fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

fn reset(controls: &mut Controls, change: Change) -> io::Result<()> {
    if change.id == 4 {
        controls.set_checked(1, false)?;
        controls.set_level(3, 0)?;
    }
    Ok(())
}

fn panel() -> App {
    Panel::new(
        400,
        420,
        "Playback",
        [
            Control::switch(1, "Enabled", false),
            Control::checkbox(2, "Muted", true).disabled(),
            Control::slider(3, "Balance", Slider::new(-20, 20, 5, 0).expect("range")),
            Control::button(4, "Reset"),
        ],
        reset as fn(&mut Controls, Change) -> io::Result<()>,
    )
    .expect("panel")
}

fn key(code: u32, modifiers: ModifierState, repeated: bool) -> WindowEvent {
    WindowEvent::KeyDown {
        virtual_key: code,
        repeated,
        modifiers,
    }
}
fn down(x: i32, y: i32) -> WindowEvent {
    WindowEvent::PointerDown {
        x,
        y,
        button: MouseButton::Left,
    }
}
fn up(x: i32, y: i32) -> WindowEvent {
    WindowEvent::PointerUp {
        x,
        y,
        button: MouseButton::Left,
    }
}
fn action(target_node: u64, action: AccessibilityAction, delta: Option<i8>) -> WindowEvent {
    WindowEvent::AccessibilityAction {
        request: AccessibilityActionRequest {
            target_node,
            action,
            delta,
            value: None,
        },
    }
}
fn center(rect: Rect) -> (i32, i32) {
    (rect.x + rect.width / 2, rect.y + rect.height / 2)
}

#[test]
fn press_ownership_and_keyboard_traversal() {
    let _trace = trace();
    let _case = info_span!("driver", case = "capture").entered();
    let mut driver = info_span!("arrange").in_scope(|| NativeDriver::new(panel()).expect("driver"));
    let bounds = driver.application().controls().bounds(1).expect("switch");
    let (x, y) = center(bounds);
    let outside = bounds.x + bounds.width;
    info_span!("act").in_scope(|| {
        driver.click(outside, y).expect("exclusive edge");
        assert_eq!(driver.application().controls().focused(), None);
        for cancel in [
            WindowEvent::PointerCaptureLost,
            WindowEvent::FocusLost,
            up(outside, y),
        ] {
            driver
                .dispatch(&[down(x, y), cancel, up(x, y)])
                .expect("cancel");
            assert_eq!(
                driver.application().controls().value(1),
                Some(Value::Checked(false))
            );
        }
        driver.click(x, y).expect("press");
        driver
            .dispatch(&[
                key(32, ModifierState::NONE, true),
                key(9, ModifierState::NONE, false),
            ])
            .expect("tab");
        assert_eq!(driver.application().controls().focused(), Some(3));
        driver
            .dispatch(&[
                key(9, ModifierState::SHIFT, false),
                key(9, ModifierState::SHIFT, false),
            ])
            .expect("back");
        assert_eq!(driver.application().controls().focused(), Some(4));
    });
    let _assert = info_span!("assert").entered();
    assert_eq!(
        driver.application().controls().value(1),
        Some(Value::Checked(true))
    );
    driver
        .dispatch(&[key(13, ModifierState::NONE, false)])
        .expect("reset");
    assert_eq!(
        driver.application().controls().value(1),
        Some(Value::Checked(false))
    );
    driver
        .dispatch(&[
            key(9, ModifierState::NONE, false),
            key(32, ModifierState::NONE, false),
        ])
        .expect("wrap");
    assert_eq!(
        driver.application().controls().value(1),
        Some(Value::Checked(true))
    );
}

#[test]
fn callback_effects_precede_next_event_without_recursion() {
    let _trace = trace();
    let _case = info_span!("driver", case = "actions").entered();
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = seen.clone();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                320,
                300,
                "Audio",
                [
                    Control::checkbox(7, "Mute", false),
                    Control::switch(8, "Monitor", true),
                ],
                move |controls, change| {
                    log.borrow_mut().push(change);
                    if change.id == 7 {
                        controls.set_checked(8, false)?;
                        controls.set_enabled(8, false)?;
                    }
                    Ok(())
                },
            )
            .expect("app"),
        )
        .expect("driver")
    });
    let (x, y) = center(driver.application().controls().bounds(8).expect("bounds"));
    info_span!("act").in_scope(|| {
        driver
            .dispatch(&[
                down(x, y),
                action(7, AccessibilityAction::Activate, None),
                up(x, y),
                action(8, AccessibilityAction::Toggle, None),
                action(8, AccessibilityAction::Focus, None),
                action(7, AccessibilityAction::AdjustValue, Some(1)),
            ])
            .expect("actions");
    });
    let _assert = info_span!("assert").entered();
    assert_eq!(
        *seen.borrow(),
        [Change {
            id: 7,
            value: Value::Checked(true)
        }]
    );
    let mut root =
        AccessibilityNode::new(u64::MAX, AccessibilityRole::Application, "Audio").expect("root");
    root.set_children(vec![7, 8]).expect("children");
    let mut mute = AccessibilityNode::new(7, AccessibilityRole::CheckBox, "Mute").expect("mute");
    mute.set_checked(Some(true));
    mute.set_focusable(true);
    mute.add_action(AccessibilityAction::Toggle);
    let mut monitor =
        AccessibilityNode::new(8, AccessibilityRole::CheckBox, "Monitor").expect("monitor");
    monitor.set_checked(Some(false));
    monitor.set_disabled(true);
    let expected = AccessibilityTree::from_nodes(u64::MAX, 7, vec![root, mute, monitor])
        .expect("expected tree");
    assert_eq!(driver.accessibility_tree(), Some(&expected));
    assert_eq!(driver.application().controls().is_enabled(8), Some(false));
}

#[test]
fn invalid_identities_and_unusable_labels_are_rejected() {
    let _trace = trace();
    let _case = info_span!("driver", case = "admission").entered();
    let cases = info_span!("arrange").in_scope(|| {
        [
            (0, "Zero"),
            (u64::MAX, "Root"),
            (1, "Duplicate"),
            (2, "\n"),
            (3, "  "),
        ]
    });
    for (id, label) in cases {
        let result = info_span!("act").in_scope(|| {
            Panel::new(
                200,
                120,
                "Test",
                [Control::button(1, "Ok"), Control::button(id, label)],
                reset,
            )
        });
        info_span!("assert").in_scope(|| {
            assert!(
                matches!(result, Err(e) if e.kind() == io::ErrorKind::InvalidInput),
                "{id}"
            );
        });
    }
}

#[test]
fn invalid_callback_writes_preserve_values_and_abort_publication_on_error() {
    let _trace = trace();
    let _case = info_span!("driver", case = "model validation").entered();
    let mut driver = info_span!("arrange").in_scope(|| {
        NativeDriver::new(
            Panel::new(
                320,
                300,
                "Settings",
                [
                    Control::button(7, "Run"),
                    Control::slider(8, "Limit", Slider::new(-5, 5, 5, -5).expect("range")),
                ],
                |controls, _| {
                    for result in [
                        controls.set_enabled(9, true),
                        controls.set_checked(8, true),
                        controls.set_level(7, 0),
                        controls.set_level(8, 1),
                    ] {
                        assert_eq!(
                            result.expect_err("invalid write").kind(),
                            io::ErrorKind::InvalidInput
                        );
                    }
                    assert_eq!(controls.value(8), Some(Value::Level(-5)));
                    controls.set_level(8, 10)
                },
            )
            .expect("app"),
        )
        .expect("driver")
    });
    let frame = driver.frame().rgba.to_vec();
    let result = info_span!("act")
        .in_scope(|| driver.dispatch(&[action(7, AccessibilityAction::Activate, None)]));
    let _assert = info_span!("assert").entered();
    assert!(
        matches!(result, Err(NativeHostError::Application(error)) if error.kind() == io::ErrorKind::InvalidInput)
    );
    assert_eq!(driver.frame().rgba, frame);
    assert!(
        matches!(driver.dispatch(&[]), Err(NativeHostError::Surface(error)) if error.kind() == io::ErrorKind::BrokenPipe)
    );
}

#[path = "native_controls/choices.rs"]
mod choices;
#[path = "native_controls/fields.rs"]
mod fields;
#[path = "native_controls/layouts.rs"]
mod layouts;

#[path = "native_controls/japanese.rs"]
mod japanese;
#[path = "native_controls/theme.rs"]
mod theme;
