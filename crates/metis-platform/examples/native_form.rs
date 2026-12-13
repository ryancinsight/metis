//! A browser-free, responsive settings form with persistent tab pages.
use metis_platform::native::{
    ModifierState, MouseButton, NativeDriver, NativeFlow, NativeSession, WindowConfig, WindowEvent,
    controls::{Change, Control, Controls, Layout, Panel, Value},
    run_native_application,
};
use std::{
    io::{self, Write},
    time::Duration,
};

const PAGE: u64 = 1;
const NAME: u64 = 2;
const REGION: u64 = 3;
const START: u64 = 4;
const RESTORE: u64 = 5;
const ALERTS: u64 = 6;
const CHANNEL: u64 = 7;
const RESET: u64 = 8;
const WIDTH: u32 = 640;
const HEIGHT: u32 = 576;
const DEFAULT_NAME: &str = "Field notes";

fn settings() -> Layout {
    let workspace = Layout::column([
        Layout::row([
            Control::text_input(NAME, "Workspace name", DEFAULT_NAME),
            Control::dropdown(REGION, "Region", ["Americas", "Europe", "Asia Pacific"], 0),
        ]),
        Control::radio_group(
            START,
            "On startup",
            [
                "Open the last project",
                "Show recent projects",
                "Start with an empty workspace",
            ],
            1,
        )
        .into(),
        Control::switch(RESTORE, "Restore window positions", true).into(),
    ]);
    let notifications = Layout::column([
        Control::switch(ALERTS, "Enable notifications", true),
        Control::radio_group(
            CHANNEL,
            "Delivery",
            ["In the app", "On the desktop", "Both"],
            0,
        ),
    ]);
    Layout::column([
        Layout::tabs(
            PAGE,
            "Settings",
            [("Workspace", workspace), ("Notifications", notifications)],
            0,
        ),
        Control::button(RESET, "Restore defaults").into(),
    ])
}

fn update(controls: &mut Controls, change: Change) -> io::Result<()> {
    if change.id == RESET {
        controls.set_text(NAME, DEFAULT_NAME)?;
        controls.set_selected(REGION, 0)?;
        controls.set_selected(START, 1)?;
        controls.set_checked(RESTORE, true)?;
        controls.set_checked(ALERTS, true)?;
        controls.set_selected(CHANNEL, 0)?;
    }
    controls.set_enabled(
        CHANNEL,
        controls.value(ALERTS) == Some(Value::Checked(true)),
    )
}

fn key(virtual_key: u32) -> WindowEvent {
    WindowEvent::KeyDown {
        virtual_key,
        repeated: false,
        modifiers: ModifierState::NONE,
    }
}

// Executable boundary combines window, presentation and stream failures.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Panel::with_layout(WIDTH, HEIGHT, "Preferences", settings(), update)?;
    let config = WindowConfig::new("Métis preferences", WIDTH, HEIGHT)?;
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
            window.dispatch(&[
                key(9),
                key(9),
                WindowEvent::TextInput { character: '!' },
                key(9),
                key(13),
                key(40),
            ])?;
            let controls = window.application().controls();
            assert_eq!(controls.text(NAME), Some("Field notes!"));
            assert_eq!(controls.is_expanded(REGION), Some(true));
            assert_eq!(controls.selected_label(REGION), Some("Americas"));
            window.dispatch(&[key(13), key(9), key(40)])?;
            let controls = window.application().controls();
            assert_eq!(controls.selected_label(REGION), Some("Europe"));
            assert_eq!(controls.value(START), Some(Value::Selection(2)));
            let previous = WindowEvent::KeyDown {
                virtual_key: 9,
                repeated: false,
                modifiers: ModifierState::SHIFT,
            };
            window.dispatch(&[previous.clone(), previous.clone(), previous])?;
            let tab = window
                .application()
                .controls()
                .option_bounds(PAGE, 1)
                .ok_or("missing tab")?;
            let (x, y, button) = (
                tab.x + tab.width / 2,
                tab.y + tab.height / 2,
                MouseButton::Left,
            );
            window.dispatch(&[
                WindowEvent::PointerDown { x, y, button },
                WindowEvent::PointerUp { x, y, button },
                key(9),
                key(32),
            ])?;
            let controls = window.application().controls();
            assert_eq!(controls.bounds(NAME), None);
            assert_eq!(controls.text(NAME), Some("Field notes!"));
            assert_eq!(controls.is_enabled(CHANNEL), Some(false));
            window.dispatch(&[key(9), key(13)])?;
            let controls = window.application().controls();
            assert_eq!(controls.focused(), Some(RESET));
            assert_eq!(controls.text(NAME), Some(DEFAULT_NAME));
            assert_eq!(controls.is_enabled(CHANNEL), Some(true));
            assert_eq!(
                window.dispatch(&[WindowEvent::CloseRequested])?,
                NativeFlow::Exit
            );
        }
        _ => return Err("usage: native_form [--check-window | --rgba]".into()),
    }
    Ok(())
}
