use super::{
    BrowserState, clipboard, commands, dialog, explorer,
    file_drop::{self, Transfer},
    fragment, gesture, pointer, text, view, wheel,
};
use crate::controls::{self, ControlField};
use crate::epoch::Generation;
use metis_frontend::AsyncFrontendApp;
use metis_ipc::BrowserWebSocketTransport;
use moirai_pal::wasm::{LocalTaskHandle, WebDocument, WebElement, WebEventListener};
use std::{cell::RefCell, io, rc::Rc};

pub(super) struct ListenerContext<'a> {
    pub(super) document: &'a WebDocument,
    pub(super) state: &'a Rc<RefCell<BrowserState>>,
    pub(super) app: &'a Rc<RefCell<Option<AsyncFrontendApp<BrowserWebSocketTransport>>>>,
    pub(super) generation: Generation,
    pub(super) file_transfer: &'a Transfer,
    pub(super) fragment_task: &'a Rc<RefCell<Option<LocalTaskHandle>>>,
    pub(super) clipboard_task: &'a Rc<RefCell<Option<LocalTaskHandle>>>,
}

pub(super) fn control_listeners(
    context: &ListenerContext<'_>,
) -> io::Result<Vec<WebEventListener>> {
    let ListenerContext {
        document,
        state,
        app,
        generation,
        file_transfer,
        fragment_task,
        clipboard_task,
    } = context;
    let root = view::element(document, "metis-app")?;
    let mut listeners = Vec::new();
    listeners.push(input_listener(document, state, &root)?);
    listeners.push(change_listener(document, state, &root)?);
    listeners.extend(commands::listeners(
        document,
        state,
        clipboard_task,
        *generation,
    )?);
    listeners.extend(dialog::listeners(document)?);
    listeners.extend(fragment::listeners(
        document,
        app,
        *generation,
        fragment_task,
    )?);
    listeners.extend(pointer::listeners(document)?);
    listeners.extend(wheel::listeners(document)?);
    listeners.extend(gesture::listeners(document)?);
    listeners.extend(file_drop::listeners(document, state, file_transfer)?);
    listeners.extend(text::listeners(document, state)?);
    listeners.extend(clipboard::listeners(
        document,
        state,
        *generation,
        clipboard_task,
    )?);
    listeners.extend(explorer::listeners(document, state)?);
    Ok(listeners)
}

/// Read a coherent live capture on both input and submit. Browser autofill
/// and programmatic assignment need not deliver a separate input event.
pub(super) fn capture(document: &WebDocument, state: &mut BrowserState) -> io::Result<bool> {
    use controls::InputField;
    let read = |field: InputField| {
        view::element(document, field.id())?
            .value()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, field.id()))
    };
    let snapshot = || -> io::Result<_> {
        Ok(controls::capture(
            read(InputField::Patient)?,
            &read(InputField::Weight)?,
            &read(InputField::Concentration)?,
            &read(InputField::Dose)?,
        ))
    };
    let message = match snapshot() {
        Ok(message) => message,
        Err(error) => {
            state.capture_valid = false;
            state.result_explorer.cancel_loading();
            state
                .form
                .update(metis_frontend::component::FormMessage::Outcome(
                    metis_frontend::FormState::Failed(metis_core::MetisError::protocol(
                        metis_core::ErrorCode::MalformedPayload,
                        "Unable to read the clinical form",
                    )),
                ));
            view::render(document, state)?;
            return Err(error);
        }
    };
    state.capture_valid = matches!(message, metis_frontend::component::FormMessage::Inputs(_));
    state.form.update(message);
    state.result_explorer.cancel_loading();
    Ok(state.capture_valid)
}

pub(super) fn input_listener(
    document: &WebDocument,
    state: &Rc<RefCell<BrowserState>>,
    root: &WebElement,
) -> io::Result<WebEventListener> {
    let listener_document = document.clone();
    let listener_state = Rc::clone(state);
    root.add_event_listener("input", move |event| {
        let Some(target) = event.target() else {
            return;
        };
        let id = target.id();
        if controls::input_field(&id).is_some() {
            let mut state = listener_state.borrow_mut();
            if let Err(error) = capture(&listener_document, &mut state) {
                view::set_mount_error(&listener_document, &error);
                return;
            }
            if let Err(error) = view::render(&listener_document, &mut state) {
                view::set_mount_error(&listener_document, &error);
            }
            return;
        }
        let Some(field) = controls::input_control_field(&id) else {
            return;
        };
        apply_control_event(&listener_document, &listener_state, field, &event);
    })
}

pub(super) fn change_listener(
    document: &WebDocument,
    state: &Rc<RefCell<BrowserState>>,
    root: &WebElement,
) -> io::Result<WebEventListener> {
    let listener_document = document.clone();
    let listener_state = Rc::clone(state);
    root.add_event_listener("change", move |event| {
        let Some(target) = event.target() else {
            return;
        };
        let Some(field) = controls::change_control_field(&target.id()) else {
            return;
        };
        apply_control_event(&listener_document, &listener_state, field, &event);
    })
}

pub(super) fn apply_control_event(
    document: &WebDocument,
    state: &Rc<RefCell<BrowserState>>,
    field: ControlField,
    event: &moirai_pal::wasm::WebEvent,
) {
    let target = event.target();
    let checked = target.as_ref().and_then(WebElement::checked);
    let value = event.value();
    let mut state = state.borrow_mut();
    let BrowserState { controls, form, .. } = &mut *state;
    controls::update_control(controls, form, field, checked, value.as_deref());
    if matches!(form.view().state, metis_frontend::FormState::Failed(_)) {
        state.result_explorer.cancel_loading();
    }
    if let Err(error) = view::render(document, &mut state) {
        view::set_mount_error(document, &error);
    }
}
