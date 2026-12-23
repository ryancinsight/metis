//! Pointer hit testing and accessibility requests for the same authored controls.
use super::{
    AccessibilityAction, AccessibilityActionRequest, ApplicationCommand, CLOSED_MENU_TARGETS,
    FocusOrigin, IpcTransport, NativeForm, NumberField, OPEN_MENU_TARGETS, PATIENT_INPUT, Result,
    SUBMIT, copy_result, native_accessibility, painted_rect, set_patient_value, submit,
};
use metis_frontend::ApplicationTheme;

impl<T: IpcTransport> NativeForm<T> {
    pub(super) fn handle_pointer_up(&mut self, x: i32, y: i32) -> Result<bool> {
        self.focused = true;
        if self.app.theme_open() {
            for choice in ApplicationTheme::ALL {
                if painted_rect(&self.app, choice.option())?.contains(x, y) {
                    return self.activate_control(choice.option(), FocusOrigin::Pointer);
                }
            }
            return self.app.show_themes(false);
        }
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
        if painted_rect(&self.app, "theme-mode")?.contains(x, y) {
            self.app.focus_control("theme-mode", FocusOrigin::Pointer)?;
            return self.activate_control("theme-mode", FocusOrigin::Pointer);
        }
        for (id, field, up) in NumberField::STEPS {
            if painted_rect(&self.app, id)?.contains(x, y) {
                if self.app.composition().is_some() {
                    return Ok(false);
                }
                self.app.focus_control(field.id(), FocusOrigin::Pointer)?;
                self.app.step_number(field, up)?;
                return Ok(true);
            }
        }
        for id in std::iter::once(PATIENT_INPUT).chain(NumberField::ALL.map(NumberField::id)) {
            if painted_rect(&self.app, id)?.contains(x, y) {
                return self.app.focus_control(id, FocusOrigin::Pointer);
            }
        }
        Ok(false)
    }

    pub(super) fn apply_accessibility_action(
        &mut self,
        request: &AccessibilityActionRequest,
    ) -> Result<bool> {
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
        let matches_id = |id| native_accessibility::control_identity(id) == request.target_node;
        if matches_id("theme-mode") {
            return match request.action {
                AccessibilityAction::Open if !self.app.theme_open() => {
                    self.activate_control("theme-mode", FocusOrigin::Keyboard)
                }
                AccessibilityAction::Activate => {
                    self.activate_control("theme-mode", FocusOrigin::Keyboard)
                }
                _ => Ok(false),
            };
        }
        if request.action == AccessibilityAction::Activate {
            if let Some(choice) = ApplicationTheme::ALL
                .into_iter()
                .find(|choice| matches_id(choice.option()))
            {
                return self.activate_control(choice.option(), FocusOrigin::Keyboard);
            }
            if let Some((_, field, up)) = NumberField::STEPS
                .into_iter()
                .find(|(id, _, _)| matches_id(id))
            {
                return self.app.step_number(field, up);
            }
        }
        self.apply_command_action(request)
    }

    fn apply_command_action(&mut self, request: &AccessibilityActionRequest) -> Result<bool> {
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
