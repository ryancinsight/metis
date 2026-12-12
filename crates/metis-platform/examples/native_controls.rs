//! A settings panel with dependent enablement, a numeric level and a reset action.
use metis_platform::native::{
    ModifierState, MouseButton, NativeDriver, NativeFlow, NativeSession, WindowConfig, WindowEvent,
    controls::{Change, Control, Controls, Panel, Slider, Value},
    run_native_application,
};
use std::{
    io::{self, Write},
    time::Duration,
};

const ENABLE: u64 = 1;
const LOCK: u64 = 2;
const LEVEL: u64 = 3;
const RESET: u64 = 4;
const DEFAULT_LEVEL: i32 = 60;
const WIDTH: u32 = 448;
const HEIGHT: u32 = 400;

fn update(controls: &mut Controls, change: Change) -> io::Result<()> {
    if change.id == RESET {
        controls.set_checked(ENABLE, true)?;
        controls.set_checked(LOCK, false)?;
        controls.set_level(LEVEL, DEFAULT_LEVEL)?;
    }
    let enabled = controls.value(ENABLE) == Some(Value::Checked(true));
    let unlocked = controls.value(LOCK) == Some(Value::Checked(false));
    controls.set_enabled(LOCK, enabled)?;
    controls.set_enabled(LEVEL, enabled && unlocked)
}

fn click(x: i32, y: i32) -> [WindowEvent; 2] {
    let button = MouseButton::Left;
    [
        WindowEvent::PointerDown { x, y, button },
        WindowEvent::PointerUp { x, y, button },
    ]
}

fn key(virtual_key: u32) -> WindowEvent {
    WindowEvent::KeyDown {
        virtual_key,
        repeated: false,
        modifiers: ModifierState::NONE,
    }
}

// Executable boundary combines window, rendering and stream errors.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Panel::new(
        WIDTH,
        HEIGHT,
        "Native controls",
        [
            Control::switch(ENABLE, "Enable adjustments", true),
            Control::checkbox(LOCK, "Lock level", false),
            Control::slider(LEVEL, "Level", Slider::new(0, 100, 5, DEFAULT_LEVEL)?),
            Control::button(RESET, "Restore defaults"),
        ],
        update,
    )?;
    let config = WindowConfig::new("Métis controls", WIDTH, HEIGHT)?;
    let mut args = std::env::args().skip(1);
    match (args.next().as_deref(), args.next()) {
        (None, None) => run_native_application(&config, app, Duration::from_secs(1))?,
        (Some("--rgba"), None) => {
            let driver = NativeDriver::new(app)?;
            io::stdout().lock().write_all(driver.frame().rgba)?;
        }
        (Some("--check-window"), None) => {
            let mut window = NativeSession::open(&config, app)?;
            window.pump(Duration::ZERO)?;
            let track = window
                .application()
                .controls()
                .track(LEVEL)
                .ok_or("missing track")?;
            let y = track.y + track.height / 2;
            let x = track.x + track.width - 1;
            let right = click(x, y);
            let button = MouseButton::Left;
            window.dispatch(&[WindowEvent::PointerDown {
                x: track.x,
                y,
                button,
            }])?;
            assert_eq!(
                window.application().controls().value(LEVEL),
                Some(Value::Level(0))
            );
            window.dispatch(&[
                WindowEvent::PointerMove { x, y },
                WindowEvent::PointerUp { x, y, button },
            ])?;
            assert_eq!(
                window.application().controls().value(LEVEL),
                Some(Value::Level(100))
            );
            window.dispatch(&[key(0x25)])?;
            assert_eq!(
                window.application().controls().value(LEVEL),
                Some(Value::Level(95))
            );
            let lock = window
                .application()
                .controls()
                .bounds(LOCK)
                .ok_or("missing checkbox")?;
            window.dispatch(&click(lock.x + lock.width / 2, lock.y + lock.height / 2))?;
            assert_eq!(
                window.application().controls().is_enabled(LEVEL),
                Some(false)
            );
            window.dispatch(&right)?;
            assert_eq!(
                window.application().controls().value(LEVEL),
                Some(Value::Level(95))
            );
            let switch = window
                .application()
                .controls()
                .bounds(ENABLE)
                .ok_or("missing switch")?;
            window.dispatch(&click(
                switch.x + switch.width / 2,
                switch.y + switch.height / 2,
            ))?;
            assert_eq!(
                window.application().controls().is_enabled(LOCK),
                Some(false)
            );
            window.dispatch(&[key(9), key(13)])?;
            let state = window.application().controls();
            assert_eq!(state.focused(), Some(RESET));
            assert_eq!(state.value(LEVEL), Some(Value::Level(DEFAULT_LEVEL)));
            assert_eq!(state.is_enabled(LEVEL), Some(true));
            assert_eq!(state.value(LOCK), Some(Value::Checked(false)));
            assert_eq!(
                window.dispatch(&[WindowEvent::CloseRequested])?,
                NativeFlow::Exit
            );
        }
        _ => return Err("usage: native_controls [--check-window | --rgba]".into()),
    }
    Ok(())
}
