use super::result::update_result_explorer;
use super::{BridgeStatus, BrowserState, events, generation_is_current, view};
use crate::epoch::Generation;
use metis_core::error::{ErrorCode, MetisError};
use metis_frontend::{AsyncFrontendApp, FormState, component::FormMessage};
use metis_ipc::BrowserWebSocketTransport;
use moirai_pal::wasm::{LocalTaskHandle, WebDocument, spawn_local_with_handle};
use std::{cell::RefCell, rc::Rc};

#[expect(
    clippy::too_many_lines,
    reason = "one browser submission owns the bounded request, event and render transition"
)]
pub(super) fn submit(
    document: &WebDocument,
    state: &Rc<RefCell<BrowserState>>,
    app_slot: &Rc<RefCell<Option<AsyncFrontendApp<BrowserWebSocketTransport>>>>,
    task_slot: &Rc<RefCell<Option<LocalTaskHandle>>>,
    fragment_task_slot: &Rc<RefCell<Option<LocalTaskHandle>>>,
    generation: Generation,
) {
    if !generation_is_current(generation) {
        return;
    }
    if !matches!(state.borrow().bridge, BridgeStatus::Ready) {
        return;
    }
    if task_slot.borrow().is_some() {
        return;
    }
    // Fragment dispatch temporarily owns the same frontend slot. Ignore a
    // concurrent submit while that task holds it instead of translating the
    // temporary absence into a false disconnected bridge state.
    if fragment_task_slot.borrow().is_some() {
        return;
    }
    {
        let mut state = state.borrow_mut();
        match super::listeners::capture(document, &mut state) {
            Ok(true) => {}
            Ok(false) => {
                if let Err(error) = view::render(document, &mut state) {
                    view::set_mount_error(document, &error);
                }
                return;
            }
            Err(error) => {
                view::set_mount_error(document, &error);
                return;
            }
        }
    }
    let Some(mut app) = app_slot.borrow_mut().take() else {
        let mut state = state.borrow_mut();
        state
            .form
            .update(FormMessage::Outcome(FormState::Disconnected(
                MetisError::transport(
                    ErrorCode::ConnectionClosed,
                    "No authorized browser backend bridge is configured",
                ),
            )));
        if let Err(error) = view::render(document, &mut state) {
            view::set_mount_error(document, &error);
        }
        return;
    };
    let inputs = state.borrow().form.view().inputs.clone();
    app.set_inputs(
        &inputs.patient_id,
        inputs.weight_kg,
        inputs.concentration_mg_ml,
        inputs.target_dose_mcg_kg_min,
    );
    let ticket = {
        let mut state = state.borrow_mut();
        state.bridge = BridgeStatus::Submitting;
        state.form.update(FormMessage::Outcome(FormState::Pending));
        state.result_explorer.begin_loading();
        if let Err(error) = view::render(document, &mut state) {
            view::set_mount_error(document, &error);
        }
        state.form.track()
    };
    let task_cleanup = Rc::clone(task_slot);
    let result_state = Rc::clone(state);
    let result_app = Rc::clone(app_slot);
    let result_document = document.clone();
    let task = spawn_local_with_handle(async move {
        let result = app.submit_calculation().await;
        let expected = match app.state() {
            FormState::Success(response) => Some(response.clone()),
            _ => None,
        };
        let event = match expected {
            Some(expected) if result.is_ok() => {
                events::receive_result_event(&mut app, expected).await
            }
            _ => Ok(None),
        };
        let event_error = event.as_ref().err().cloned();
        let outcome = event_error
            .clone()
            .map_or_else(|| app.state().clone(), FormState::Disconnected);
        if !generation_is_current(generation) {
            let _ = task_cleanup.borrow_mut().take();
            return;
        }
        // A local preparation failure never put a request on the wire.
        // Only a correlated exchange or that local refusal retains the client.
        let usable = event_error.is_none()
            && (result.is_ok() || matches!(app.state(), FormState::Failed(_)));
        *result_app.borrow_mut() = Some(app);
        {
            let mut state = result_state.borrow_mut();
            state.bridge = if usable {
                BridgeStatus::Ready
            } else {
                BridgeStatus::Disabled
            };
            if !usable {
                "Host capabilities: unavailable".clone_into(&mut state.capabilities);
            }
            // The page must drain its exclusive exchange even when an edit
            // revoked the right to publish the reply and event (ADR 0065).
            if state.form.complete(ticket, FormMessage::Outcome(outcome)) {
                match (&event, state.form.view().state) {
                    (Ok(Some(summary)), _) => summary.clone_into(&mut state.event_status),
                    (Ok(None), FormState::Rejected(_)) => {
                        "Remote events: none (request rejected)"
                            .clone_into(&mut state.event_status);
                    }
                    (Err(error), _) => {
                        state.event_status =
                            format!("Remote event unavailable [{}]", error.code.as_str());
                    }
                    _ => {}
                }
                update_result_explorer(
                    &mut state,
                    &inputs.patient_id,
                    &result,
                    event_error.as_ref(),
                );
            }
            if let Err(error) = view::render(&result_document, &mut state) {
                view::set_mount_error(&result_document, &error);
            }
        }
        let _ = task_cleanup.borrow_mut().take();
    });
    *task_slot.borrow_mut() = Some(task);
}
