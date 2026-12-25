//! Bind each button once. Project new text into existing DOM nodes so focus,
//! listeners and command identity survive a locale change.
use super::model::{Command, EM, GAP, Gallery, Row, SPACE, STROKE};
use metis_frontend::component::Component;
use moirai_pal::wasm::{WebDocument, WebElement, WebEventListener};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::prelude::wasm_bindgen;

struct Host {
    root: WebElement,
    buttons: [WebElement; 4],
    status: WebElement,
    gallery: Gallery,
}

fn label(element: &WebElement, row: &Row) {
    assert_eq!(element.id(), row.id, "stable control binding");
    element
        .set_attribute("lang", row.lang.tag())
        .expect("language");
    element
        .set_attribute("dir", row.direction())
        .expect("direction");
    element.set_style_property("color", row.ink).expect("ink");
    element.set_text(&row.name);
}

impl Host {
    fn project(&self) {
        let panel = self.gallery.view();
        let theme = panel.theme;
        for (name, color) in [
            ("--paper", theme.paper),
            ("--edge", theme.border),
            ("--focus", theme.focus),
        ] {
            self.root.set_style_property(name, color).expect("theme");
        }
        for (element, row) in self.buttons.iter().zip(&panel.controls) {
            label(element, row);
            element.set_disabled(!row.enabled).expect("button");
        }
        let name = if let Some(row) = &panel.error {
            label(&self.status, row);
            row.name.as_str()
        } else {
            self.status.set_text("");
            ""
        };
        self.status
            .set_attribute("aria-label", name)
            .expect("status name");
        let (count, last) = self.gallery.delivery;
        for (key, value) in [
            ("data-count", count.to_string().as_str()),
            ("data-last", last.map_or("", Command::id)),
            ("data-missing", panel.missing.unwrap_or_default()),
        ] {
            self.root
                .set_attribute(key, value)
                .expect("gallery diagnostics");
        }
    }

    fn activate(&mut self, command: Command) {
        self.gallery.update(command);
        self.project();
        let focus = command.focus_after();
        self.buttons
            .iter()
            .find(|el| el.id() == focus.id())
            .expect("live target")
            .focus()
            .expect("focus");
    }
}

/// Dropping the instance detaches the four command listeners.
#[wasm_bindgen]
pub struct Session {
    _bindings: [WebEventListener; 4],
}

/// Attach the shared example. The negative journey omits one Hebrew key.
///
/// # Panics
/// The gallery page must supply its mount point and a working DOM.
#[wasm_bindgen]
pub fn mount(incomplete: bool) -> Session {
    let doc = WebDocument::current().expect("window");
    let root = doc.get_element_by_id("gallery").expect("gallery");
    root.set_inner_html("");
    for (key, value) in [
        ("--space", SPACE),
        ("--gap", GAP),
        ("--stroke", STROKE),
        ("--em", i32::try_from(EM).expect("size")),
    ] {
        root.set_style_property(key, &format!("{value}px"))
            .expect("geometry");
    }
    let buttons = Command::ALL.map(|command| {
        let button = doc.create_element("button").expect("button");
        button
            .set_attribute("id", command.id())
            .expect("command id");
        root.append_child(&button).expect("attach button");
        button
    });
    let status = doc.create_element("div").expect("status");
    status.set_attribute("role", "status").expect("live region");
    status.set_attribute("id", "error").expect("status id");
    root.append_child(&status).expect("attach status");
    let host = Rc::new(RefCell::new(Host {
        root,
        buttons,
        status,
        gallery: Gallery::new(incomplete),
    }));
    let panel = host.borrow();
    let bindings = std::array::from_fn(|i| {
        let state = host.clone();
        panel.buttons[i]
            .add_event_listener("click", move |_| {
                state.borrow_mut().activate(Command::ALL[i]);
            })
            .expect("bind")
    });
    panel.project();
    panel.buttons[0].focus().expect("initial focus");
    Session {
        _bindings: bindings,
    }
}
