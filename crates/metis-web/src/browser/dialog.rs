use super::view;
use moirai_pal::wasm::{WebAnimationFrame, WebDocument, WebEventListener, spawn_local_with_handle};
use std::{cell::Cell, io, rc::Rc};

// All status roles outside the session dialog are implicitly polite. Keep
// the primary validation region live. It shares the dialog's ancestor and
// must still accept the first correction after dismissal.
fn background(document: &WebDocument, value: &str) -> io::Result<()> {
    let mut result = Ok(());
    for id in [
        "metis-events",
        "metis-lifecycle",
        "command-status",
        "options-state",
        "pointer-status",
        "wheel-status",
        "gesture-status",
        "drop-status",
        "drop-byte-status",
        "text-status",
        "clipboard-status",
        "text-preview",
        "composition-status",
        "selection-status",
        "explorer-status",
        "explorer-window-status",
    ] {
        // On rollback a missing node must not strand the remaining regions.
        result = result.and(
            view::element(document, id).and_then(|node| node.set_attribute("aria-live", value)),
        );
    }
    result
}

/// The close event can precede the first paint of the non-inert page.
/// Two consecutive frame callbacks bracket one rendering opportunity.
/// Re-enabling live regions in the close handler lets Chromium present
/// unchanged background text as a new insertion to Orca.
async fn paint_after_close() -> io::Result<()> {
    WebAnimationFrame::new()?.await?;
    WebAnimationFrame::new()?.await?;
    Ok(())
}

async fn restore(document: WebDocument) {
    let paint = paint_after_close().await;
    // Restore even if the browser refused a frame request.
    if let Err(error) = background(&document, "polite").and(paint) {
        view::set_mount_error(&document, &error);
    }
}

pub(super) fn listeners(document: &WebDocument) -> io::Result<Vec<WebEventListener>> {
    let opener = view::element(document, "open-session-dialog")?;
    let dialog = view::element(document, "session-dialog")?;
    let close_button = view::element(document, "session-dialog-close")?;
    let mut listeners = Vec::with_capacity(3 + 2 * TABS.len());

    let listener_document = document.clone();
    let listener_dialog = dialog.clone();
    // The listeners own the cancellation handle. Remount or another open
    // drops it before an old close can change a new modal's background.
    let pending = Rc::new(Cell::new(None));
    let on_open = Rc::clone(&pending);
    listeners.push(opener.add_event_listener("click", move |event| {
        event.prevent_default();
        if listener_dialog.dialog_open() == Some(true) {
            return;
        }
        on_open.take();
        if let Err(error) =
            background(&listener_document, "off").and_then(|()| listener_dialog.show_modal())
        {
            view::set_mount_error(&listener_document, &error);
            if let Err(rollback) = background(&listener_document, "polite") {
                view::set_mount_error(&listener_document, &rollback);
            }
        }
    })?);

    let listener_document = document.clone();
    let listener_dialog = dialog.clone();
    listeners.push(close_button.add_event_listener("click", move |event| {
        event.prevent_default();
        if let Err(error) = listener_dialog.close_dialog() {
            view::set_mount_error(&listener_document, &error);
        }
    })?);

    let listener_document = document.clone();
    let listener_dialog = dialog.clone();
    listeners.push(dialog.add_event_listener("close", move |_event| {
        if listener_dialog.dialog_open() == Some(true) {
            return;
        }
        pending.set(Some(spawn_local_with_handle(restore(
            listener_document.clone(),
        ))));
        if let Err(error) = opener.focus() {
            view::set_mount_error(&listener_document, &error);
        }
    })?);

    for (index, (id, _)) in TABS.iter().enumerate() {
        let tab = view::element(document, id)?;
        let doc = document.clone();
        listeners.push(tab.add_event_listener("click", move |_| {
            if let Err(error) = select(&doc, index) {
                view::set_mount_error(&doc, &error);
            }
        })?);
        let doc = document.clone();
        listeners.push(tab.add_event_listener("keydown", move |event| {
            let key = match event.keyboard_metadata() {
                Ok(Some(key)) => key,
                Ok(None) => return,
                Err(error) => return view::set_mount_error(&doc, &error),
            };
            let held = key.modifiers();
            if held.alt() || held.ctrl() || held.meta() || held.shift() {
                return;
            }
            let next = match key.key() {
                "Home" => 0,
                "End" => TABS.len() - 1,
                "ArrowRight" => (index + 1) % TABS.len(),
                "ArrowLeft" => (index + TABS.len() - 1) % TABS.len(),
                _ => return,
            };
            event.prevent_default();
            if let Err(error) = select(&doc, next) {
                view::set_mount_error(&doc, &error);
            }
        })?);
    }
    Ok(listeners)
}

const TABS: [(&str, &str); 2] = [
    ("session-status-tab", "session-status-panel"),
    ("session-capabilities-tab", "session-capabilities-panel"),
];

/// Project the same index into selection, tab order and panel visibility
/// before focus fires. The reader then observes the new selection on entry.
fn select(document: &WebDocument, selected: usize) -> io::Result<()> {
    for (index, (id, panel)) in TABS.iter().enumerate() {
        let active = index == selected;
        let tab = view::element(document, id)?;
        tab.set_attribute("aria-selected", if active { "true" } else { "false" })?;
        tab.set_attribute("tabindex", if active { "0" } else { "-1" })?;
        view::element(document, panel)?
            .set_attribute("aria-hidden", if active { "false" } else { "true" })?;
    }
    view::element(document, TABS[selected].0)?.focus()
}
