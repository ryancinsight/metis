//! Observe public form operations without handing the diagnostic to the app.
use super::{
    cost::{Cause, Meter},
    tracing_guard,
};
use crate::{FocusDirection, FrontendApp, InfusionInputs};
use metis_ipc::MemoryTransport;
use metis_platform::Damage;
use tracing::info_span;

/// Captured numbers shared by these tests.
const INPUTS: InfusionInputs = InfusionInputs {
    weight_kg: 72.5,
    concentration_mg_ml: 4.0,
    target_dose_mcg_kg_min: 0.5,
};

type Form = FrontendApp<MemoryTransport>;

#[test]
fn public_frames_distinguish_layout_overlay_and_idle_work() {
    let _guard = tracing_guard();
    let (mut app, mut meter) = info_span!("arrange").in_scope(|| {
        let (transport, _peer) = MemoryTransport::pair();
        (
            FrontendApp::new(transport, 800, 600).expect("form"),
            Meter::default(),
        )
    });
    let spine = size_of_val(app.painted_display().expect("display").commands());
    let mut check = |app: &mut Form, cause: Cause, frames, layouts| {
        let read = || {
            meter.measure(
                &app.cache,
                app.accessibility_revision().1,
                app.framebuffer(),
                app.unpresented,
            )
        };
        let reading = read();
        let repeated = read();
        info_span!("assert", ?cause).in_scope(|| {
            assert_eq!(repeated, reading, "measurement is repeatable");
            let cost = reading.cost;
            assert_eq!(reading.cause, cause);
            assert_eq!(
                (cost.builds, cost.layouts, cost.command_bytes),
                (frames, layouts, frames * spine)
            );
            let full = app.framebuffer().rgba8_byte_count();
            assert_eq!(cost.dirty_pixels * 4, cost.copied_bytes);
            match cause {
                Cause::Initial
                | Cause::Focus
                | Cause::Viewport
                | Cause::Paint
                | Cause::Combined => {
                    assert_eq!(cost.copied_bytes, full);
                }
                Cause::Unchanged => assert_eq!(cost.copied_bytes, 0),
                Cause::Document => assert!((1..full).contains(&cost.copied_bytes)),
            }
            assert_eq!(
                app.take_damage(),
                reading.damage,
                "reading did not drain pending damage"
            );
            assert_eq!(app.take_damage(), Damage::Unchanged);
        });
        meter.record(&reading);
    };
    check(&mut app, Cause::Initial, 1, 1);
    info_span!("act", event = "repeat").in_scope(|| {
        app.render().expect("render");
        app.render().expect("render");
    });
    check(&mut app, Cause::Unchanged, 2, 0);
    for (cause, layouts) in [(Cause::Document, 1), (Cause::Unchanged, 0)] {
        info_span!("act", event = "input").in_scope(|| {
            app.set_inputs("PT-9042-ALPHAB", INPUTS).expect("edit");
        });
        check(&mut app, cause, 1, layouts);
    }
    info_span!("act", event = "focus")
        .in_scope(|| app.move_focus(FocusDirection::Forward).expect("focus"));
    check(&mut app, Cause::Focus, 1, 0);
    for (cause, layouts) in [(Cause::Viewport, 1), (Cause::Paint, 0)] {
        // Replacing even a same-sized surface requires full presentation.
        info_span!("act", event = "resize").in_scope(|| app.resize(801, 600).expect("resize"));
        check(&mut app, cause, 1, layouts);
    }
    info_span!("act", event = "idle").in_scope(|| assert!(!app.advance_transitions()));
    check(&mut app, Cause::Unchanged, 0, 0);
    info_span!("act", event = "batch").in_scope(|| {
        app.set_inputs("PT-9042-ALPHA", INPUTS).expect("edit");
        app.resize(800, 600).expect("resize");
    });
    check(&mut app, Cause::Combined, 2, 2);
    info_span!("act", event = "round trip").in_scope(|| {
        app.resize(801, 600).expect("grow");
        app.resize(800, 600).expect("return");
    });
    check(&mut app, Cause::Viewport, 2, 2);
}
