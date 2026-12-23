//! Native keyboard focus navigation, activation and text routing.

use super::super::{NativeForm, native_accessibility, painted_rect};
use super::{PATIENT_INPUT, SPACE_KEY, TAB_KEY};
use metis_frontend::{ApplicationCommand, ApplicationTheme, FrontendApp};
use metis_ipc::MemoryTransport;
use metis_platform::native::{
    AccessibilityAction, AccessibilityActionRequest, ModifierState, MouseButton, NativeApplication,
    WindowEvent,
};

fn form() -> NativeForm<MemoryTransport> {
    let (transport, _peer) = MemoryTransport::pair();
    let app = FrontendApp::new(transport, 800, 600).expect("form");
    let patient_id = app.inputs().patient_id.clone();
    NativeForm {
        app,
        pid: 1,
        patient_id,
        focused: true,
        system_dark: None,
        taken_accessibility: None,
        started: std::time::Instant::now(),
    }
}

fn key(form: &mut NativeForm<MemoryTransport>, virtual_key: u32, modifiers: ModifierState) {
    form.handle_events(&[WindowEvent::KeyDown {
        virtual_key,
        repeated: false,
        modifiers,
    }])
    .expect("key event");
}

#[test]
fn tab_and_shift_tab_move_focus_with_a_ring() {
    let mut form = form();
    assert_eq!(form.app.focused_control(), PATIENT_INPUT);
    key(&mut form, TAB_KEY, ModifierState::NONE);
    assert_eq!(form.app.focused_control(), "label-weight");
    assert!(form.app.focus_visible());
    key(&mut form, TAB_KEY, ModifierState::SHIFT);
    assert_eq!(form.app.focused_control(), PATIENT_INPUT);
    // Control+Tab and Alt+Tab belong to the host, not to focus navigation.
    key(&mut form, TAB_KEY, ModifierState::CONTROL);
    key(
        &mut form,
        TAB_KEY,
        ModifierState::ALT | ModifierState::SHIFT,
    );
    assert_eq!(form.app.focused_control(), PATIENT_INPUT);
}

#[test]
fn space_on_the_menu_button_opens_the_menu_on_its_first_item() {
    let mut form = form();
    key(&mut form, TAB_KEY, ModifierState::SHIFT);
    assert_eq!(form.app.focused_control(), "theme-mode");
    key(&mut form, TAB_KEY, ModifierState::SHIFT);
    key(&mut form, TAB_KEY, ModifierState::SHIFT);
    assert_eq!(form.app.focused_control(), "command-menu-toggle");
    key(&mut form, SPACE_KEY, ModifierState::NONE);
    assert!(form.app.command_menu_open());
    assert_eq!(
        form.app.focused_control(),
        ApplicationCommand::ThemeDark.id()
    );
    // Tab walks the open menu's items; Enter on one applies it, closes the
    // menu and returns focus to the button.
    key(&mut form, TAB_KEY, ModifierState::NONE);
    assert_eq!(
        form.app.focused_control(),
        ApplicationCommand::ThemeSystem.id()
    );
    key(&mut form, TAB_KEY, ModifierState::SHIFT);
    key(&mut form, super::RETURN_KEY, ModifierState::NONE);
    assert_eq!(form.app.theme(), ApplicationTheme::Dark);
    assert!(!form.app.command_menu_open());
    assert_eq!(form.app.focused_control(), "command-menu-toggle");
    assert!(form.app.focus_visible());
}

#[test]
fn typing_reaches_the_patient_reference_only_while_it_has_focus() {
    let mut form = form();
    let before = form.app.inputs().patient_id.clone();
    key(&mut form, TAB_KEY, ModifierState::SHIFT);
    assert_eq!(form.app.focused_control(), "theme-mode");
    key(&mut form, TAB_KEY, ModifierState::SHIFT);
    assert_eq!(form.app.focused_control(), "command-focus-patient");
    form.handle_events(&[WindowEvent::TextInput { character: 'x' }])
        .expect("text on a button");
    assert_eq!(form.app.inputs().patient_id, before);

    let patient = painted_rect(&form.app, PATIENT_INPUT).expect("patient surface");
    form.handle_events(&[WindowEvent::PointerUp {
        x: patient.x,
        y: patient.y,
        button: MouseButton::Left,
    }])
    .expect("press the patient reference");
    assert_eq!(form.app.focused_control(), PATIENT_INPUT);
    assert!(!form.app.focus_visible());
    form.handle_events(&[WindowEvent::TextInput { character: 'x' }])
        .expect("text on the patient reference");
    assert_eq!(form.app.inputs().patient_id, format!("{before}x"));
}

#[test]
fn a_pointer_press_focuses_its_control_without_a_ring() {
    let mut form = form();
    let toggle = painted_rect(&form.app, "command-menu-toggle").expect("toggle surface");
    form.handle_events(&[WindowEvent::PointerUp {
        x: toggle.x,
        y: toggle.y,
        button: MouseButton::Left,
    }])
    .expect("press the menu button");
    assert!(form.app.command_menu_open());
    assert_eq!(form.app.focused_control(), "command-menu-toggle");
    assert!(!form.app.focus_visible());
}

#[test]
fn an_accessibility_focus_request_moves_focus_with_a_ring() {
    let mut form = form();
    let request = |target_node| WindowEvent::AccessibilityAction {
        request: AccessibilityActionRequest {
            target_node,
            action: AccessibilityAction::Focus,
            value: None,
            delta: None,
        },
    };
    form.handle_events(&[request(native_accessibility::control_identity("btn-calc"))])
        .expect("focus request");
    assert_eq!(form.app.focused_control(), "btn-calc");
    assert!(form.app.focus_visible());
    // A closed menu's item cannot take focus; focus stays put.
    form.handle_events(&[request(native_accessibility::control_identity(
        ApplicationCommand::ThemeDark.id(),
    ))])
    .expect("focus request for a hidden item");
    assert_eq!(form.app.focused_control(), "btn-calc");
}

#[test]
fn command_accelerators_apply_once_and_leave_other_chords_alone() {
    let mut form = form();
    let alt_shift = ModifierState::ALT | ModifierState::SHIFT;
    key(&mut form, u32::from(b'D'), alt_shift);
    assert_eq!(form.app.theme(), ApplicationTheme::Dark);
    assert_eq!(form.app.command_status(), "Theme: dark");

    // An auto-repeated chord is ignored, so holding it applies it once.
    form.handle_events(&[WindowEvent::KeyDown {
        virtual_key: u32::from(b'S'),
        repeated: true,
        modifiers: alt_shift,
    }])
    .expect("repeated chord");
    assert_eq!(form.app.theme(), ApplicationTheme::Dark);

    key(&mut form, u32::from(b'S'), alt_shift);
    assert_eq!(form.app.theme(), ApplicationTheme::System);

    // The same letter with Control alone is not a command accelerator.
    key(&mut form, u32::from(b'D'), ModifierState::CONTROL);
    assert_eq!(form.app.theme(), ApplicationTheme::System);

    key(&mut form, TAB_KEY, ModifierState::NONE);
    key(&mut form, u32::from(b'P'), alt_shift);
    assert_eq!(form.app.focused_control(), PATIENT_INPUT);
    assert_eq!(
        form.app.command_status(),
        ApplicationCommand::FocusPatient.status()
    );
}

#[test]
fn copy_result_command_reports_typed_outcomes_without_a_session() {
    let mut form = form();
    // The copy-result command is a command: Alt+Shift+C activates it from
    // anywhere, unlike the menu items that need a visible menu.
    key(
        &mut form,
        u32::from(b'C'),
        ModifierState::ALT | ModifierState::SHIFT,
    );
    assert_eq!(form.app.command_status(), "No result to copy");
}

#[test]
fn copy_result_accessibility_activation_respects_the_menu_contract() {
    let mut form = form();
    let activate = |target_node| AccessibilityActionRequest {
        target_node,
        action: AccessibilityAction::Activate,
        value: None,
        delta: None,
    };
    // A closed menu's menu-item activation is refused.
    assert!(
        !form
            .apply_accessibility_action(&activate(native_accessibility::copy_result_identity()))
            .expect("closed-menu copy request")
    );
    form.app.toggle_command_menu().expect("open menu");
    assert!(
        form.apply_accessibility_action(&activate(native_accessibility::copy_result_identity()))
            .expect("open-menu copy request")
    );
    assert_eq!(form.app.command_status(), "No result to copy");
    assert!(!form.app.command_menu_open());
}

#[test]
fn theme_keyboard_cancellation_and_explicit_overrides_follow_host_changes() {
    use crate::frontend::native::tests::trace_patient_edits;
    use tracing::info_span;
    let _trace = trace_patient_edits();
    let mut form = info_span!("arrange").in_scope(form);
    let plain = ModifierState::NONE;
    info_span!("act").in_scope(|| {
        form.app.set_system_dark(true).expect("dark host");
        key(&mut form, TAB_KEY, ModifierState::SHIFT);
        key(&mut form, SPACE_KEY, plain);
        key(&mut form, 0x23, plain);
    });
    info_span!("assert").in_scope(|| {
        assert_eq!(form.app.focused_control(), "theme-high-contrast");
        assert_eq!(form.app.effective_theme(), ApplicationTheme::Dark);
    });
    info_span!("act").in_scope(|| {
        key(&mut form, super::ESCAPE_KEY, plain);
        assert_eq!(form.app.focused_control(), "theme-mode");
        assert_eq!(form.app.theme(), ApplicationTheme::System);
        key(&mut form, 0x28, plain);
    });
    info_span!("assert").in_scope(|| {
        assert_eq!(form.app.effective_theme(), ApplicationTheme::Light);
        assert!(!form.app.set_system_dark(false).expect("explicit light"));
        assert!(!form.app.set_system_dark(true).expect("explicit light"));
        key(&mut form, 0x24, plain);
        assert_eq!(form.app.effective_theme(), ApplicationTheme::Dark);
        assert!(form.app.set_system_dark(false).expect("return to light"));
        assert_eq!(form.app.effective_theme(), ApplicationTheme::Light);
    });
}
