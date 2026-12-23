//! Native form shared by installed and automated hosts.

use metis_core::error::{ErrorCode, MetisError, Result};
use metis_frontend::{ApplicationCommand, FocusOrigin, FormState, FrontendApp, NumberField};
use metis_ipc::IpcTransport;
use metis_platform::native::{
    AccessibilityAction, AccessibilityActionRequest, AccessibilityTree, CompositionPhase,
    ModifierState, MouseButton, NativeApplication, NativeFlow, WindowEvent,
};
use metis_platform::{Damage, DisplayScale, Framebuffer, Rect};
use std::time::{Duration, Instant};

use super::native_accessibility;
use keyboard::{MENU_BUTTON, PATIENT_INPUT, SUBMIT};

mod copy_result;
pub(crate) mod drive;
mod keyboard;
mod patient_field;

use patient_field::{append_patient_character, append_patient_text, set_patient_value};

const INITIAL_WIDTH: u32 = 800;
const INITIAL_HEIGHT: u32 = 600;
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
const EVENT_WAIT: Duration = Duration::from_millis(250);
const RETURN_KEY: u32 = 0x0d;
const ESCAPE_KEY: u32 = 0x1b;
const BACKSPACE_KEY: u32 = 0x08;

fn connect(
    inputs: [String; 3],
) -> Result<NativeForm<impl IpcTransport>, Box<dyn std::error::Error>> {
    // The process entry point reports parsing, IPC and rendering failures together.
    use metis_ipc::StreamTransport;
    use std::io::{stdin, stdout};

    let [weight, concentration, dose] = inputs;
    let transport = StreamTransport::new(stdin(), stdout());
    let mut app = FrontendApp::new(transport, INITIAL_WIDTH, INITIAL_HEIGHT)?;
    let pid = std::process::id();
    let mut principal_id = [0; 16];
    principal_id[..4].copy_from_slice(&pid.to_be_bytes());
    app.init(pid, principal_id)?;
    app.set_inputs(
        "demo",
        weight.parse()?,
        concentration.parse()?,
        dose.parse()?,
    )?;

    let patient_id = app.inputs().patient_id.clone();
    Ok(NativeForm {
        app,
        pid,
        patient_id,
        focused: true,
        taken_accessibility: None,
        started: Instant::now(),
    })
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
fn window_config() -> std::io::Result<metis_platform::native::WindowConfig> {
    metis_platform::native::WindowConfig::new("Metis native form", INITIAL_WIDTH, INITIAL_HEIGHT)
}

#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
/// Runs the visible desktop software-rendered form over the supervised pipe.
pub(crate) fn run(inputs: [String; 3]) -> Result<(), Box<dyn std::error::Error>> {
    // Binary reporter boundary for OS, host and application errors.
    use metis_platform::native::run_native_application;
    let application = connect(inputs)?;
    let pid = application.pid;
    let config = window_config()?;
    eprintln!(
        "native_frontend_pid={pid} window={}x{}",
        application.framebuffer().width(),
        application.framebuffer().height()
    );

    run_native_application(&config, application, EVENT_WAIT)?;
    Ok(())
}

struct NativeForm<T> {
    app: FrontendApp<T>,
    pid: u32,
    patient_id: String,
    focused: bool,
    /// The accessibility revision the host last took, so a batch that changed
    /// no semantic state projects no tree.
    taken_accessibility: Option<(u64, u64)>,
    /// The monotonic origin the application's transition clock counts from.
    started: Instant,
}

impl<T: IpcTransport> NativeApplication for NativeForm<T> {
    type Error = MetisError;

    fn framebuffer(&self) -> &Framebuffer {
        self.app.framebuffer()
    }

    fn take_damage(&mut self) -> Damage {
        self.app.take_damage()
    }

    fn accessibility_tree(&self) -> Result<Option<AccessibilityTree>> {
        native_accessibility::project(&self.app).map(Some)
    }

    fn take_accessibility_damage(&mut self) -> bool {
        let revision = self.app.accessibility_revision();
        if self.taken_accessibility == Some(revision) {
            return false;
        }
        self.taken_accessibility = Some(revision);
        true
    }

    fn next_tick(&self) -> Option<Duration> {
        self.app.next_tick()
    }

    fn handle_events(&mut self, events: &[WindowEvent]) -> Result<NativeFlow> {
        // The host owns the clock: every transition this batch samples counts
        // from here, and a batch that arrives mid-transition samples at the
        // time it actually arrived.
        self.app.set_now(self.started.elapsed());
        let mut repaint = false;
        for (index, event) in events.iter().enumerate() {
            match event {
                WindowEvent::CloseRequested | WindowEvent::Destroyed => {
                    return Ok(NativeFlow::Exit);
                }
                // A focus-loss event invalidates even keys already queued
                // in this batch. Wait for explicit focus before dispatch.
                WindowEvent::KeyDown { .. } if !self.focused => {}
                WindowEvent::KeyDown {
                    virtual_key,
                    repeated,
                    modifiers,
                } => match self.handle_key_down(*virtual_key, *repeated, *modifiers)? {
                    NativeFlow::Continue { repaint: changed } => repaint |= changed,
                    other => return Ok(other),
                },
                WindowEvent::FocusGained => self.focused = true,
                WindowEvent::FocusLost => {
                    self.focused = false;
                    repaint |= self.app.close_command_menu()?;
                }
                WindowEvent::Resized { width, height }
                    if *width > 0
                        && *height > 0
                        && !resize_superseded(&events[index + 1..])
                        && (*width != self.app.framebuffer().width()
                            || *height != self.app.framebuffer().height()) =>
                {
                    self.app.resize(*width, *height)?;
                    repaint = true;
                }
                WindowEvent::DpiChanged { dpi } => {
                    let display_scale = DisplayScale::from_dpi(*dpi)?;
                    self.app.set_display_scale(display_scale)?;
                    eprintln!("native_dpi={dpi} display_scale={display_scale}");
                    repaint = true;
                }
                WindowEvent::PointerUp {
                    x,
                    y,
                    button: MouseButton::Left,
                } => {
                    repaint |= self.handle_pointer_up(*x, *y)?;
                }
                WindowEvent::AccessibilityAction { request } => {
                    repaint |= self.apply_accessibility_action(request)?;
                }
                // Typed text and composition belong to one editing concern.
                _ => {
                    if let Some(changed) = self.handle_text_edit(event)? {
                        repaint |= changed;
                    }
                }
            }
            // Window, keyboard, pointer and accessibility focus changes
            // all end preedit before the next event in this same batch.
            if self.app.composition().is_some() && !self.editor_has_focus() {
                self.app.set_composition(None)?;
                repaint = true;
            }
        }
        // A batch that repainted already sampled at this instant, so a second
        // sample changes no pixel and reports nothing.
        repaint |= self.app.advance_transitions();
        Ok(NativeFlow::Continue { repaint })
    }
}

impl<T: IpcTransport> NativeForm<T> {
    fn editor_has_focus(&self) -> bool {
        self.focused
            && (self.patient_has_focus()
                || NumberField::from_id(self.app.focused_control()).is_some())
    }

    /// Applies events to the focused editor, including transient preedit.
    ///
    /// `None` means the event is not text editing, so the caller's match has
    /// already handled everything it accepts and this one changes nothing.
    fn handle_text_edit(&mut self, event: &WindowEvent) -> Result<Option<bool>> {
        match event {
            WindowEvent::TextInput { character }
                if self.editor_has_focus() && self.app.composition().is_none() =>
            {
                let changed = if self.patient_has_focus() {
                    append_patient_character(&mut self.app, &mut self.patient_id, *character)?
                } else {
                    self.app
                        .insert_number_text(character.encode_utf8(&mut [0; 4]))?
                };
                Ok(Some(changed))
            }
            WindowEvent::TextComposition { phase, text } if self.editor_has_focus() => {
                match phase {
                    CompositionPhase::Started | CompositionPhase::Updated => {
                        // Reject malformed preedit without allocating a copy, clearing
                        // the previous composition or ending the window session.
                        if text.len() > metis_frontend::MAX_COMPOSITION_BYTES
                            || text.chars().any(char::is_control)
                        {
                            return Ok(Some(false));
                        }
                        self.app.set_composition(Some(text.clone()))?;
                    }
                    CompositionPhase::Committed => {
                        let committed = if self.patient_has_focus() {
                            append_patient_text(&mut self.app, &mut self.patient_id, text)?
                        } else {
                            self.app.insert_number_text(text)?
                        };
                        // Rejection also ends this IME transaction.
                        if !committed {
                            self.app.set_composition(None)?;
                        }
                    }
                    CompositionPhase::Canceled => self.app.set_composition(None)?,
                }
                Ok(Some(true))
            }
            _ => Ok(None),
        }
    }

    fn handle_pointer_up(&mut self, x: i32, y: i32) -> Result<bool> {
        self.focused = true;
        let menu_open = self.app.command_menu_open();
        let targets = if menu_open {
            &OPEN_MENU_TARGETS[..]
        } else {
            &CLOSED_MENU_TARGETS[..]
        };
        for target in targets {
            if painted_rect(&self.app, target)?.contains(x, y) {
                // A press focuses what it hits without a ring, then acts.
                let composing = self.app.composition().is_some();
                self.app.focus_control(target, FocusOrigin::Pointer)?;
                if composing && *target == SUBMIT {
                    return Ok(true);
                }
                return self.activate_control(target, FocusOrigin::Pointer);
            }
        }
        if menu_open {
            if painted_rect(&self.app, "command-menu")?.contains(x, y) {
                return Ok(false);
            }
            return self.app.close_command_menu();
        }
        for id in std::iter::once(PATIENT_INPUT).chain(NumberField::ALL.map(NumberField::id)) {
            if painted_rect(&self.app, id)?.contains(x, y) {
                return self.app.focus_control(id, FocusOrigin::Pointer);
            }
        }
        Ok(false)
    }

    fn apply_accessibility_action(&mut self, request: &AccessibilityActionRequest) -> Result<bool> {
        if request.action == AccessibilityAction::Focus {
            // An assistive-technology focus request moves focus as the
            // keyboard does, ring included; a control that cannot take focus
            // now, such as an item of a closed menu, keeps focus where it is.
            let Some(control) = self
                .app
                .focus_order()?
                .into_iter()
                .find(|id| native_accessibility::control_identity(id) == request.target_node)
            else {
                return Ok(false);
            };
            self.focused = true;
            return self.app.focus_control(&control, FocusOrigin::Keyboard);
        }
        if request.action == AccessibilityAction::SetValue
            && let Some(field) = NumberField::ALL.into_iter().find(|field| {
                native_accessibility::control_identity(field.id()) == request.target_node
            })
            && let Some(text) = request.value.as_deref()
        {
            return self.app.set_number_text(field, text);
        }
        match request.target_node {
            target if target == native_accessibility::submit_button_identity() => {
                match request.action {
                    AccessibilityAction::Activate => submit(&mut self.app, self.pid),
                    _ => Ok(false),
                }
            }
            target if target == native_accessibility::command_menu_toggle_identity() => {
                match request.action {
                    AccessibilityAction::Activate => {
                        self.app.toggle_command_menu()?;
                        Ok(true)
                    }
                    _ => Ok(false),
                }
            }
            target if target == native_accessibility::focus_patient_identity() => {
                match request.action {
                    AccessibilityAction::Activate => {
                        self.app
                            .activate_command(ApplicationCommand::FocusPatient)?;
                        self.focused = true;
                        Ok(true)
                    }
                    _ => Ok(false),
                }
            }
            target if target == native_accessibility::theme_dark_identity() => {
                if !self.app.command_menu_open() {
                    return Ok(false);
                }
                match request.action {
                    AccessibilityAction::Activate => {
                        self.app.activate_command(ApplicationCommand::ThemeDark)?;
                        Ok(true)
                    }
                    _ => Ok(false),
                }
            }
            target if target == native_accessibility::theme_system_identity() => {
                if !self.app.command_menu_open() {
                    return Ok(false);
                }
                match request.action {
                    AccessibilityAction::Activate => {
                        self.app.activate_command(ApplicationCommand::ThemeSystem)?;
                        Ok(true)
                    }
                    _ => Ok(false),
                }
            }
            target if target == native_accessibility::copy_result_identity() => {
                copy_result::apply(self, request)
            }
            target if target == native_accessibility::patient_input_identity() => {
                match request.action {
                    AccessibilityAction::SetValue => {
                        let Some(value) = request.value.as_deref() else {
                            return Ok(false);
                        };
                        set_patient_value(&mut self.app, &mut self.patient_id, value)
                    }
                    _ => Ok(false),
                }
            }
            _ => Ok(false),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SubmitShortcut {
    Plain,
    Control,
}

fn submit_shortcut(modifiers: ModifierState) -> Option<SubmitShortcut> {
    let class = if modifiers.shift() || modifiers.alt() || modifiers.meta() {
        SubmitModifierClass::System
    } else if modifiers.ctrl() {
        SubmitModifierClass::Control
    } else {
        SubmitModifierClass::Plain
    };
    classify_submit_modifier_class(class)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SubmitModifierClass {
    Plain,
    Control,
    System,
}

const fn classify_submit_modifier_class(class: SubmitModifierClass) -> Option<SubmitShortcut> {
    match class {
        SubmitModifierClass::Plain => Some(SubmitShortcut::Plain),
        SubmitModifierClass::Control => Some(SubmitShortcut::Control),
        SubmitModifierClass::System => None,
    }
}

fn submit<T: IpcTransport>(app: &mut FrontendApp<T>, pid: u32) -> Result<bool> {
    // A pending candidate is neither final nor part of the backend request.
    // Never submit a prior capture for a partial or malformed draft.
    if app.composition().is_some() || app.invalid_number().is_some() {
        return Ok(false);
    }
    app.submit_calculation()?;
    if let FormState::Success(response) = app.state() {
        eprintln!(
            "native_submission=success frontend_pid={pid} rate_ml_hr={} drug_rate_mg_hr={} audit_sequence={} frame={}x{}",
            response.rate_ml_hr,
            response.drug_rate_mg_hr,
            response.audit_sequence_id,
            app.framebuffer().width(),
            app.framebuffer().height()
        );
    }
    Ok(true)
}

/// Reports whether the event before `following` is skipped because the
/// consecutive `Resized` events at the head of `following` include a usable
/// size, which replaces the surface the earlier event would have allocated.
///
/// Only a directly following run is skipped: any other event between two
/// resizes, a pointer hit test for one, reads the surface the first produced.
/// A skipped size is never allocated, so its allocation failure is not
/// observed: an oversize size followed by a usable one now ends at the usable
/// size instead of returning the error, and an oversize size at the end of a
/// run returns its error without the earlier sizes having been applied.
fn resize_superseded(following: &[WindowEvent]) -> bool {
    following
        .iter()
        .map_while(|event| match event {
            WindowEvent::Resized { width, height } => Some((*width, *height)),
            _ => None,
        })
        .any(|(width, height)| width > 0 && height > 0)
}

/// Controls a press tests while the command menu is open, in hit order.
const OPEN_MENU_TARGETS: [&str; 4] = [
    MENU_BUTTON,
    ApplicationCommand::ThemeDark.id(),
    ApplicationCommand::ThemeSystem.id(),
    ApplicationCommand::CopyResult.id(),
];

/// Controls a press tests while the command menu is closed, in hit order.
const CLOSED_MENU_TARGETS: [&str; 3] = [MENU_BUTTON, ApplicationCommand::FocusPatient.id(), SUBMIT];

/// The rectangle the painted frame gives an authored element, so a press hits
/// what the user saw rather than a layout recomputed from later state.
fn painted_rect<T: IpcTransport>(app: &FrontendApp<T>, id: &str) -> Result<Rect> {
    app.painted_rect(id).ok_or_else(|| {
        MetisError::ui(
            ErrorCode::MalformedMarkup,
            format!("Authored form is missing command surface {id}"),
        )
    })
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod surface_tests;

#[cfg(test)]
mod driver_tests;
