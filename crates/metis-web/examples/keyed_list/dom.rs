//! Public list adapter exercised by the browser matrix.
use super::scenario::Scenario;
use metis_frontend::list::Viewport;
use metis_web::list::{DomList, MAX_CSS_EXTENT};
use moirai_pal::wasm::{WebDocument, WebElement, WebEventListener};
use std::{cell::RefCell, io, num::NonZeroU32, rc::Rc};
use wasm_bindgen::prelude::*;

struct Host {
    document: WebDocument,
    root: WebElement,
    sample: Scenario<Rc<WebElement>>,
    view: DomList,
}

impl Host {
    fn render(&mut self) -> io::Result<()> {
        let frame = self.sample.frame(|key| {
            let node = self.document.create_element("div")?;
            node.set_attribute("id", &format!("result-{key}"))?;
            let content = self.document.create_element("div")?;
            content.set_text(&format!("Row {key}"));
            node.append_child(&content)?;
            node.set_attribute("data-key", &key.to_string())?;
            Ok(Rc::new(node))
        })?;
        for row in frame.rows() {
            row.binding.node.set_attribute(
                "data-last",
                if row.index + 1 == frame.row_count() {
                    "true"
                } else {
                    "false"
                },
            )?;
        }
        self.view.render(&frame, |binding| &binding.node)?;
        for (name, value) in [
            ("offset", frame.offset().to_string()),
            ("scans", self.sample.scans.to_string()),
            ("builds", self.sample.builds.to_string()),
            (
                "subscriptions",
                self.sample.revision.subscriber_count().to_string(),
            ),
            ("listeners", format!("{:?}", self.sample.listeners.borrow())),
        ] {
            self.root.set_attribute(&format!("data-{name}"), &value)?;
        }
        Ok(())
    }
}

#[wasm_bindgen]
pub struct Example {
    host: Rc<RefCell<Host>>,
    _listeners: Vec<WebEventListener>,
}

fn message(error: &io::Error) -> JsValue {
    JsValue::from_str(&error.to_string())
}

fn mount(count: usize) -> io::Result<Example> {
    let document = WebDocument::current()?;
    let root = document
        .get_element_by_id("results")
        .ok_or_else(|| io::Error::other("missing results list"))?;
    root.set_inner_html("");
    let view = DomList::new(
        &document,
        root.clone(),
        "Results",
        NonZeroU32::new(24).expect("positive line"),
    )?;
    let host = Rc::new(RefCell::new(Host {
        document,
        root: root.clone(),
        view,
        sample: Scenario::new(count),
    }));
    host.borrow_mut().render()?;
    let mut handles = Vec::new();
    for name in ["wheel", "keydown"] {
        let controller = Rc::clone(&host);
        handles.push(root.add_event_listener(name, move |event| {
            let mut state = controller.borrow_mut();
            let Host { view, sample, .. } = &mut *state;
            if view.input(&mut sample.list, &event).expect("list event") {
                state.render().expect("present scrolled frame");
            }
        })?);
    }
    Ok(Example {
        host,
        _listeners: handles,
    })
}

#[wasm_bindgen]
impl Example {
    #[wasm_bindgen(constructor)]
    pub fn new(count: usize) -> Result<Example, JsValue> {
        if !matches!(count, 10_000 | 20_000) {
            return Err(JsValue::from_str("expected a list fixture size"));
        }
        mount(count).map_err(|error| message(&error))
    }

    pub fn edit(&self, action: &str) -> Result<(), JsValue> {
        let mut state = self.host.borrow_mut();
        state.sample.edit(action);
        state.render().map_err(|error| message(&error))
    }

    /// Attempt a bounded geometry change on the live list. Both inputs
    /// independently choose between the maximum and one pixel beyond it.
    pub fn boundary(&self, extra_row: bool, height: u32) -> Result<bool, JsValue> {
        let mut list = Viewport::new(height);
        let rows = MAX_CSS_EXTENT / 65_536;
        list.replace(
            (0..rows)
                .map(|i| (i, 65_536))
                .chain(extra_row.then_some((rows, 1))),
        )
        .expect("valid index");
        list.scroll_to(u64::MAX);
        let mut state = self.host.borrow_mut();
        let frame = list
            .frame(|key| {
                let option = state.document.create_element("div")?;
                option.set_attribute("id", &format!("limit-{key}"))?;
                Ok::<_, io::Error>(Rc::new(option))
            })
            .map_err(|error| message(&error))?;
        match state.view.render(&frame, |node| node) {
            Ok(()) => Ok(true),
            Err(error) if error.kind() == io::ErrorKind::InvalidInput => Ok(false),
            Err(error) => Err(message(&error)),
        }
    }
}
