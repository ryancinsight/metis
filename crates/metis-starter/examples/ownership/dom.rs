//! Step the same keyed scenarios from a browser and retain the real controls.
use crate::scenario::Scenario;
use metis_frontend::component::ClinicalForm;
use metis_starter::Greeting;
use moirai_pal::wasm::{WebDocument, WebElement, WebEventListener};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::prelude::wasm_bindgen;

pub(super) type Listener = (WebEventListener, WebEventListener);
pub(super) struct Host {
    root: WebElement,
    active: Rc<Cell<Option<u8>>>,
    baseline: usize,
}

impl Host {
    pub(super) fn new() -> Self {
        let document = WebDocument::current().expect("window");
        let root = document.get_element_by_id("owners").expect("mount point");
        Self {
            root,
            active: Rc::default(),
            baseline: WebEventListener::active_count(),
        }
    }

    pub(super) fn focused(&self) -> Option<u8> {
        self.active.get()
    }

    pub(super) fn listen(&self, key: u8) -> Result<Listener, &'static str> {
        let doc = WebDocument::current().map_err(|_| "window")?;
        let button = doc.create_element("button").map_err(|_| "button")?;
        button
            .set_attribute("id", &format!("row{key}"))
            .map_err(|_| "id")?;
        let active = self.active.clone();
        let enter = button
            .add_event_listener("focus", move |_| active.set(Some(key)))
            .map_err(|_| "focus binding")?;
        let active = self.active.clone();
        let leave = button
            .add_event_listener("blur", move |_| active.set(None))
            .map_err(|_| "blur binding")?;
        self.root.append_child(&button).map_err(|_| "attach")?;
        Ok((enter, leave))
    }

    pub(super) fn project(&self, step: usize, rows: &[(u8, String)], focus: Option<u8>) {
        assert_eq!(
            WebEventListener::active_count(),
            self.baseline + rows.len() * 2
        );
        let doc = WebDocument::current().expect("window");
        let previous = self.active.get();
        let nodes: Vec<_> = rows
            .iter()
            .map(|(key, label)| {
                let node = doc
                    .get_element_by_id(&format!("row{key}"))
                    .expect("live node");
                node.set_text(label);
                (*key, node)
            })
            .collect();
        // Keep the same elements and bindings. Reparenting can blur a control.
        self.root.set_inner_html("");
        self.active.set(None);
        for (_, node) in &nodes {
            self.root
                .append_child(node)
                .expect("attach in display order");
        }
        if let Some(key) = focus
            && (step == 0 || previous == focus)
        {
            let (_, node) = nodes
                .iter()
                .find(|(id, _)| *id == key)
                .expect("focused node");
            node.focus().expect("restore focused child");
            assert_eq!(self.active.get(), Some(key));
        }
    }
}

thread_local! {
    static FORM: RefCell<Scenario<ClinicalForm>> = RefCell::new(Scenario::new());
    static STARTER: RefCell<Scenario<Greeting>> = RefCell::new(Scenario::new());
}

/// Execute one transition. The driver inspects live node identity and focus
/// between calls instead of relying on the Rust model for those assertions.
#[wasm_bindgen]
pub fn advance(starter: bool, step: usize) {
    if starter {
        STARTER.with_borrow_mut(|trace| trace.advance(step));
    } else {
        FORM.with_borrow_mut(|trace| trace.advance(step));
    }
}
