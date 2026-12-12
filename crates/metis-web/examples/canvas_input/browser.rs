use crate::canvas::{CanvasEvent, CanvasPointerEvent, CanvasSurface};
use crate::frames::{Frame, aspect_frame, iris_heatmap_frame};
use crate::interaction::InteractiveHeatmap;
use moirai_pal::wasm::{WebDocument, WebEventListener};
use std::cell::RefCell;
use std::fmt::Write;
use std::io;

const WIDTH: u32 = 100;
const HEIGHT: u32 = 80;
const PIXELS: usize = 8_000;
const COLOR: [u8; 4] = [17, 34, 51, 255];

thread_local! {
    static APPLICATION: RefCell<Option<Application>> = const { RefCell::new(None) };
}

struct Application {
    surface: Option<CanvasSurface>,
    heatmap: Option<InteractiveHeatmap>,
    controls: [WebEventListener; 4],
}

impl Application {
    fn close(mut self) -> io::Result<()> {
        self.surface = None;
        for control in &mut self.controls {
            control.close()?;
        }
        Ok(())
    }
}

fn status(text: &str) -> io::Result<()> {
    WebDocument::current()?
        .get_element_by_id("canvas-input-status")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "fixture status is missing"))?
        .set_text(text);
    Ok(())
}

fn report(result: io::Result<()>) {
    if let Err(error) = result
        && let Ok(document) = WebDocument::current()
        && let Some(element) = document.get_element_by_id("canvas-input-status")
    {
        element.set_text(&format!("error:{:?}:{error}", error.kind()));
    }
}

fn write_pointer(output: &mut String, event: CanvasPointerEvent) {
    let modifiers = event.modifiers();
    write!(
        output,
        "[\"{:?}\",{},{:.3},{:.3},{},{},{},{},{},{},{}]",
        event.phase(),
        event.pointer_id(),
        event.x(),
        event.y(),
        event.button(),
        event.buttons(),
        modifiers.ctrl(),
        modifiers.shift(),
        modifiers.alt(),
        modifiers.meta(),
        event.is_trusted(),
    )
    .expect("invariant: writing to a String is infallible");
}

fn activate() -> io::Result<()> {
    APPLICATION.with_borrow_mut(|application| {
        let application = application.as_mut().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotConnected,
                "canvas application is not mounted",
            )
        })?;
        let surface = CanvasSurface::from_current_document_with_input("canvas-input")?;
        surface.present(&Frame::new(WIDTH, HEIGHT, &COLOR.repeat(PIXELS)))?;
        application.surface = Some(surface);
        application.heatmap = None;
        status("ready")
    })
}

fn present_aspect(case: &str) -> io::Result<()> {
    if case == "iris-interactive" {
        return activate_heatmap();
    }
    let mut pixels = [0; 16];
    let frame = match case {
        "iris-heatmap" | "iris-heatmap-zoom" => iris_heatmap_frame(case, &mut pixels)?,
        _ => aspect_frame(case)?,
    };
    APPLICATION.with_borrow_mut(|slot| {
        let application = slot.as_mut().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotConnected,
                "canvas application is not mounted",
            )
        })?;
        if application.heatmap.take().is_some() {
            application.surface = None;
        }
        if application.surface.is_none() {
            application.surface = Some(CanvasSurface::from_current_document("canvas-input")?);
        }
        let surface = application
            .surface
            .as_ref()
            .expect("invariant: the raster fixture owns a surface");
        match surface.present(&frame) {
            Ok(()) => status("aspect:presented"),
            Err(error) if error.kind() == io::ErrorKind::InvalidInput => {
                status("aspect:InvalidInput")
            }
            Err(error) => Err(error),
        }
    })
}

fn activate_heatmap() -> io::Result<()> {
    APPLICATION.with_borrow_mut(|slot| {
        let application = slot.as_mut().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotConnected,
                "canvas application is not mounted",
            )
        })?;
        application.surface = None;
        application.heatmap = None;
        let heatmap = InteractiveHeatmap::new()?;
        let surface = CanvasSurface::from_current_document_with_input("canvas-input")?;
        surface.present(&heatmap.frame())?;
        status(&heatmap.status())?;
        application.surface = Some(surface);
        application.heatmap = Some(heatmap);
        Ok(())
    })
}

fn drain() -> io::Result<()> {
    APPLICATION.with_borrow_mut(|slot| {
        let Some(application) = slot.as_mut() else {
            return status("stopped");
        };
        let Some(surface) = application.surface.as_ref() else {
            return status("stopped");
        };
        let events = match surface.take_events() {
            Ok(events) => events,
            Err(error) => {
                if let Some(heatmap) = &mut application.heatmap {
                    heatmap.cancel();
                }
                return Err(io::Error::other(error));
            }
        };
        if let Some(heatmap) = &mut application.heatmap {
            if heatmap.apply(&events)? {
                surface.present(&heatmap.frame())?;
            }
            return status(&heatmap.status());
        }
        let mut output = String::from("{\"events\":[");
        for (index, event) in events.into_iter().enumerate() {
            let CanvasEvent::Pointer(pointer) = event else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "fixture received a non-pointer event",
                ));
            };
            if index != 0 {
                output.push(',');
            }
            write_pointer(&mut output, pointer);
        }
        output.push_str("]}");
        status(&output)
    })
}

fn stop() -> io::Result<()> {
    APPLICATION.with_borrow_mut(|application| {
        let application = application.as_mut().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotConnected,
                "canvas application is not mounted",
            )
        })?;
        application.surface = None;
        application.heatmap = None;
        status("stopped")
    })
}

fn mount() -> io::Result<()> {
    if let Some(application) = APPLICATION.with_borrow_mut(Option::take) {
        application.close()?;
    }
    let document = WebDocument::current()?;
    let start_button = document.get_element_by_id("canvas-start").ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "canvas start control is missing")
    })?;
    let drain_button = document.get_element_by_id("canvas-drain").ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "canvas drain control is missing")
    })?;
    let stop_button = document
        .get_element_by_id("canvas-stop")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "canvas stop control is missing"))?;
    let aspect_button = document
        .get_element_by_id("canvas-present-aspect")
        .ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "canvas aspect control is missing")
        })?;
    let case_control = aspect_button.clone();
    let controls = [
        start_button.add_event_listener("click", |_| report(activate()))?,
        drain_button.add_event_listener("click", |_| report(drain()))?,
        stop_button.add_event_listener("click", |_| report(stop()))?,
        aspect_button.add_event_listener("click", move |_| {
            report(
                case_control
                    .attribute("data-case")
                    .ok_or_else(|| io::Error::other("canvas presentation case is missing"))
                    .and_then(|case| present_aspect(&case)),
            );
        })?,
    ];
    APPLICATION.with_borrow_mut(|application| {
        *application = Some(Application {
            surface: None,
            heatmap: None,
            controls,
        });
    });
    status("loaded")
}

/// Binds the canvas controls while initializing this WebAssembly module instance.
///
/// `wasm-bindgen` calls this hook once for the instance. The retained listeners
/// remain live for that instance and the stop control releases canvas input.
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    report(mount());
}
