//! Resolve current form semantics and deliver real native accessibility events.

use super::{
    NativeForm, RETURN_KEY, connect,
    keyboard::{MENU_BUTTON, PATIENT_INPUT, SUBMIT},
    native_accessibility, painted_rect,
};
use crate::invocation::drive::{Step, Target};
use metis_frontend::{ApplicationCommand, ApplicationTheme, FormState, FrontendApp, NumberField};
use metis_ipc::IpcTransport;
use metis_platform::native::NativeApplication;
use metis_platform::native::{
    AccessibilityAction, AccessibilityActionRequest, ModifierState, MouseButton, NativeDriver,
    NativeFlow, WindowEvent,
};
use metis_ui_lang::{SemanticAction, SemanticNode};
use std::io;

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
use metis_platform::native::{NativeSession, NativeSurface};

enum FormDriver<T> {
    Offscreen(Box<NativeDriver<NativeForm<T>>>),
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    Window(Box<NativeSession<NativeForm<T>, NativeSurface>>),
}

impl<T: IpcTransport> FormDriver<T> {
    fn application(&self) -> &NativeForm<T> {
        match self {
            Self::Offscreen(driver) => driver.application(),
            #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
            Self::Window(driver) => driver.application(),
        }
    }

    fn dispatch(&mut self, events: &[WindowEvent]) -> io::Result<NativeFlow> {
        match self {
            Self::Offscreen(driver) => driver.dispatch(events),
            #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
            Self::Window(driver) => driver.dispatch(events),
        }
        .map_err(io::Error::other)
    }

    fn poll(&mut self) -> io::Result<()> {
        #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
        if let Self::Window(driver) = self {
            let flow = driver
                .pump(std::time::Duration::ZERO)
                .map_err(io::Error::other)?;
            check(
                flow != NativeFlow::Exit,
                "window closed before plan completed",
            )?;
        }
        Ok(())
    }
}

pub(crate) fn run(
    target: Target,
    steps: &[Step],
    inputs: [String; 3],
) -> Result<(), Box<dyn std::error::Error>> {
    // Process reporter erases setup, host and assertion errors at the command boundary.
    let form = connect(inputs)?;
    let mut driver = match target {
        Target::Offscreen => FormDriver::Offscreen(Box::new(NativeDriver::new(form)?)),
        #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
        Target::Window => FormDriver::Window(Box::new(NativeSession::open(
            &super::window_config()?,
            form,
        )?)),
        #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
        Target::Window => return Err("native windows require Windows, macOS or Linux".into()),
    };
    driver.poll()?;
    if target == Target::Window {
        let frame = driver.application().framebuffer();
        eprintln!(
            "native_window_presented={}x{}",
            frame.width(),
            frame.height()
        );
    }
    for (index, step) in steps.iter().enumerate() {
        apply(&mut driver, step).map_err(|error| format!("native step {}: {error}", index + 1))?;
        driver.poll()?;
    }
    if driver.dispatch(&[WindowEvent::CloseRequested])? != NativeFlow::Exit {
        return Err("native session did not close".into());
    }
    eprintln!(
        "frontend_pid={} native_steps={}",
        driver.application().pid,
        steps.len()
    );
    Ok(())
}

fn apply<T: IpcTransport>(driver: &mut FormDriver<T>, step: &Step) -> io::Result<()> {
    let id = step.id();
    let tree = driver
        .application()
        .app
        .semantic_tree()
        .map_err(io::Error::other)?;
    let node = visible(&tree.root, id)?;
    let editor = node.focusable && node.actions.contains(&SemanticAction::SetValue);
    let action = match step {
        Step::ExpectName { name, .. } => return check(node.name == *name, "name mismatch"),
        Step::ExpectExpanded { expanded, .. } => {
            return check(node.expanded == Some(*expanded), "expanded state mismatch");
        }
        Step::ExpectValue { value, .. } => return check_value(node, value),
        Step::Focus { .. } if node.focusable => AccessibilityAction::Focus,
        Step::Click { .. } if editor => AccessibilityAction::Focus,
        Step::PressEnter { .. } if editor => AccessibilityAction::Activate,
        Step::SetValue { .. } if node.actions.contains(&SemanticAction::SetValue) => {
            AccessibilityAction::SetValue
        }
        Step::Activate { .. } | Step::Click { .. } | Step::PressEnter { .. }
            if node.actions.contains(&SemanticAction::Activate)
                && id != ApplicationCommand::CopyResult.id() =>
        {
            AccessibilityAction::Activate
        }
        Step::Activate { .. } | Step::Click { .. } | Step::PressEnter { .. }
            if node.actions.contains(&SemanticAction::Open) =>
        {
            AccessibilityAction::Open
        }
        _ => return Err(io::Error::other("control does not admit this action")),
    };
    let previous_audit = audit_sequence(driver.application().app.state());
    let flow = match step {
        Step::Click { .. } => {
            let rect = painted_rect(&driver.application().app, id).map_err(io::Error::other)?;
            let frame = driver.application().framebuffer();
            let x = center(rect.x, rect.width, frame.width())?;
            let y = center(rect.y, rect.height, frame.height())?;
            let button = MouseButton::Left;
            driver.dispatch(&[
                WindowEvent::PointerDown { x, y, button },
                WindowEvent::PointerUp { x, y, button },
            ])?
        }
        Step::PressEnter { .. } => {
            check(
                driver.application().app.focused_control() == id,
                "target does not have focus",
            )?;
            let modifiers = ModifierState::NONE;
            driver.dispatch(&[
                WindowEvent::KeyDown {
                    virtual_key: RETURN_KEY,
                    repeated: false,
                    modifiers,
                },
                WindowEvent::KeyUp {
                    virtual_key: RETURN_KEY,
                    modifiers,
                },
            ])?
        }
        _ => {
            let request = AccessibilityActionRequest {
                target_node: native_accessibility::control_identity(id),
                action,
                value: match step {
                    Step::SetValue { value, .. } => Some(value.clone()),
                    _ => None,
                },
                delta: None,
            };
            driver.dispatch(&[WindowEvent::AccessibilityAction { request }])?
        }
    };
    check(flow != NativeFlow::Exit, "application exited during action")?;
    let app = &driver.application().app;
    match step {
        Step::Click { .. } if editor => check(app.focused_control() == id, "editor focus rejected"),
        Step::Focus { .. } => check(app.focused_control() == id, "focus rejected"),
        Step::PressEnter { .. } if editor => check_activation(app, SUBMIT, None, previous_audit),
        Step::SetValue { value, .. } => {
            let updated = app.semantic_tree().map_err(io::Error::other)?;
            check_value(visible(&updated.root, id)?, value)
        }
        _ if let Some((field, _)) = NumberField::from_step(id) => {
            let updated = app.semantic_tree().map_err(io::Error::other)?;
            check(
                visible(&updated.root, field.id())?.value != visible(&tree.root, field.id())?.value,
                "step did not change number",
            )
        }
        _ => check_activation(app, id, node.expanded, previous_audit),
    }
}

// A positive half-open span always contains its lower or upper middle
// pixel. Refuse clipped centers instead of hitting an unrelated control.
fn center(start: i32, extent: i32, limit: u32) -> io::Result<i32> {
    start
        .checked_add(extent / 2)
        .filter(|&p| extent > 0 && u32::try_from(p).is_ok_and(|pixel| pixel < limit))
        .ok_or_else(|| io::Error::other("control center is outside the client area"))
}

fn audit_sequence(state: &FormState) -> Option<u64> {
    match state {
        FormState::Success(response) => Some(response.audit_sequence_id),
        _ => None,
    }
}

// Paint can change during an unrelated transition. Confirm the command's
// actual postcondition, including a fresh response on repeated submissions.
fn check_activation<T: IpcTransport>(
    app: &FrontendApp<T>,
    id: &str,
    expanded: Option<bool>,
    previous_audit: Option<u64>,
) -> io::Result<()> {
    match id {
        SUBMIT => check(
            audit_sequence(app.state())
                .is_some_and(|next| previous_audit.is_none_or(|last| next > last)),
            "submission did not produce a fresh result",
        ),
        "theme-mode" => check(
            expanded == Some(!app.theme_open()),
            "theme choices did not toggle",
        ),
        _ if ApplicationTheme::ALL
            .iter()
            .any(|choice| choice.option() == id) =>
        {
            check(
                !app.theme_open() && app.theme().option() == id,
                "theme not selected",
            )
        }
        MENU_BUTTON => check(
            expanded == Some(!app.command_menu_open()),
            "menu did not toggle",
        ),
        _ => {
            let command = ApplicationCommand::from_id(id)
                .ok_or_else(|| io::Error::other("unknown command"))?;
            check(
                !app.command_menu_open()
                    && app.command_status() == command.status()
                    && command.theme().is_none_or(|theme| app.theme() == theme)
                    && (command != ApplicationCommand::FocusPatient
                        || app.focused_control() == PATIENT_INPUT),
                "command state mismatch",
            )
        }
    }
}

fn check_value(node: &SemanticNode, expected: &str) -> io::Result<()> {
    check(node.value.as_deref() == Some(expected), "value mismatch")
}

fn check(condition: bool, failure: &'static str) -> io::Result<()> {
    condition
        .then_some(())
        .ok_or_else(|| io::Error::other(failure))
}

// Semantic projection guarantees unique IDs, inherited visibility and bounded depth.
fn visible<'a>(root: &'a SemanticNode, id: &str) -> io::Result<&'a SemanticNode> {
    fn find<'a>(node: &'a SemanticNode, id: &str) -> Option<&'a SemanticNode> {
        if node.id.as_deref() == Some(id) {
            return Some(node);
        }
        node.children.iter().find_map(|child| find(child, id))
    }
    find(root, id)
        .filter(|node| !node.hidden)
        .ok_or_else(|| io::Error::other("no visible control with that id"))
}
