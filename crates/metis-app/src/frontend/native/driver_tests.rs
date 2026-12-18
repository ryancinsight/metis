//! Compare each presented byte with the real form's packed raster.

use super::{NativeForm, painted_rect};
use metis_core::units::{
    MicrogramsPerKilogramMinute, drug_concentration_mg_per_ml, patient_mass_kg,
};
use metis_frontend::FrontendApp;
use metis_ipc::MemoryTransport;
use metis_platform::Damage;
use metis_platform::native::{
    MAX_WINDOW_EVENTS, NativeApplication, NativeDriver, NativeFlow, NativeHostError, WindowEvent,
};
use tracing::info_span;

fn driver() -> NativeDriver<NativeForm<MemoryTransport>> {
    let (transport, _peer) = MemoryTransport::pair();
    let mut app = FrontendApp::new(transport, 800, 600).expect("form");
    app.set_inputs(
        "drive",
        patient_mass_kg(60.0),
        drug_concentration_mg_per_ml(2.0),
        MicrogramsPerKilogramMinute::new(0.2),
    )
    .expect("initial inputs");
    NativeDriver::new(NativeForm {
        app,
        pid: std::process::id(),
        patient_id: "drive".into(),
        focused: true,
        taken_accessibility: None,
        started: std::time::Instant::now(),
    })
    .expect("first presentation")
}

fn assert_presentation(driver: &NativeDriver<NativeForm<MemoryTransport>>) {
    let frame = driver.frame();
    let form = driver.application();
    let raster = form.framebuffer();
    assert_eq!(
        (frame.width, frame.height),
        (raster.width(), raster.height())
    );
    assert_eq!(frame.rgba.len(), raster.pixels().len() * 4);
    for (pixel, bytes) in raster.pixels().iter().zip(frame.rgba.chunks_exact(4)) {
        let [alpha, red, green, blue] = pixel.to_be_bytes();
        assert_eq!(bytes, [red, green, blue, alpha]);
    }
    assert_eq!(
        driver.accessibility_tree(),
        form.accessibility_tree().expect("projection").as_ref()
    );
}

#[test]
fn driver_retains_painted_frames_and_semantics_across_real_input() {
    let _trace = super::tests::trace_patient_edits();
    let _case = info_span!(
        "native_driver",
        app = std::any::type_name::<NativeForm<MemoryTransport>>()
    )
    .entered();
    let mut driver = info_span!("arrange").in_scope(driver);
    let initial = driver.frame().rgba.to_vec();
    info_span!("assert").in_scope(|| {
        assert_eq!(driver.frame().damage, Damage::Full);
        assert_presentation(&driver);
    });
    let menu = painted_rect(&driver.application().app, "command-menu-toggle").expect("toggle");
    info_span!("act")
        .in_scope(|| driver.click(menu.x, menu.y))
        .expect("press");
    info_span!("assert").in_scope(|| {
        assert!(driver.application().app.command_menu_open());
        assert_ne!(driver.frame().rgba, initial);
        assert_presentation(&driver);
    });
    info_span!("act")
        .in_scope(|| driver.dispatch(&[WindowEvent::FocusLost]))
        .expect("dismiss");
    let patient = painted_rect(&driver.application().app, "label-patient").expect("input");
    info_span!("act")
        .in_scope(|| driver.click(patient.x, patient.y))
        .expect("focus");
    info_span!("act")
        .in_scope(|| driver.type_text("ø界"))
        .expect("type");
    info_span!("assert").in_scope(|| {
        assert_eq!(driver.application().app.inputs().patient_id, "driveø界");
        assert!(matches!(driver.frame().damage, Damage::Region(_)));
        assert_presentation(&driver);
    });
    info_span!("act")
        .in_scope(|| {
            driver.dispatch(&[WindowEvent::Resized {
                width: 600,
                height: 800,
            }])
        })
        .expect("same pixel count, different stride");
    info_span!("assert").in_scope(|| {
        assert_eq!(driver.frame().damage, Damage::Full);
        assert_eq!((driver.frame().width, driver.frame().height), (600, 800));
        assert_presentation(&driver);
    });
}

#[test]
fn admission_is_atomic_and_terminal_batches_do_not_present() {
    let _trace = super::tests::trace_patient_edits();
    let mut driver = info_span!("arrange").in_scope(driver);
    let before = driver.frame().rgba.to_vec();
    let overflow = vec![WindowEvent::TextInput { character: 'x' }; MAX_WINDOW_EVENTS + 1];
    let rejected = info_span!("act").in_scope(|| driver.dispatch(&overflow));
    info_span!("assert").in_scope(|| {
        assert!(matches!(rejected, Err(NativeHostError::Surface(error)) if error.kind() == std::io::ErrorKind::InvalidData));
        assert_eq!(driver.application().patient_id, "drive");
        assert_eq!(driver.frame().rgba, before);
    });
    let mut at_limit = vec![WindowEvent::FocusGained; MAX_WINDOW_EVENTS];
    at_limit[MAX_WINDOW_EVENTS - 1] = WindowEvent::TextInput { character: 'y' };
    info_span!("act")
        .in_scope(|| driver.dispatch(&at_limit))
        .expect("inclusive bound");
    info_span!("act")
        .in_scope(|| driver.dispatch(&[]))
        .expect("idle tick");
    let previous = driver.frame().rgba.to_vec();
    info_span!("assert").in_scope(|| {
        assert_eq!(driver.application().patient_id, "drivey");
        assert_eq!(driver.frame().damage, Damage::Unchanged);
        assert_ne!(previous, before);
    });
    let terminal = info_span!("act").in_scope(|| {
        driver.dispatch(&[
            WindowEvent::TextInput { character: 'z' },
            WindowEvent::CloseRequested,
            WindowEvent::Destroyed,
        ])
    });
    info_span!("assert").in_scope(|| {
        assert!(matches!(terminal, Ok(NativeFlow::Exit)));
        assert_eq!(driver.application().patient_id, "driveyz");
        assert_eq!(driver.frame().rgba, previous);
        assert!(driver.type_text("ignored").is_err());
        assert_eq!(driver.application().patient_id, "driveyz");
    });
}

#[test]
fn application_errors_end_automation_without_publishing_a_frame() {
    let _trace = super::tests::trace_patient_edits();
    let mut driver = info_span!("arrange").in_scope(driver);
    let before = driver.frame().rgba.to_vec();
    let failed = info_span!("act").in_scope(|| {
        driver.dispatch(&[WindowEvent::Resized {
            width: u32::MAX,
            height: 1,
        }])
    });
    let _assert = info_span!("assert").entered();
    assert!(matches!(failed, Err(NativeHostError::Application(_))));
    assert_eq!(driver.frame().rgba, before);
    assert!(driver.dispatch(&[]).is_err());
}

#[test]
fn text_admission_counts_scalars_and_never_sends_a_partial_batch() {
    let _trace = super::tests::trace_patient_edits();
    let mut driver = info_span!("arrange").in_scope(driver);
    let at_limit = "界".repeat(MAX_WINDOW_EVENTS);
    for text in ["", &format!("{at_limit}z")] {
        let rejection = info_span!("act").in_scope(|| driver.type_text(text));
        let _assert = info_span!("assert").entered();
        assert!(
            matches!(rejection, Err(NativeHostError::Surface(error)) if error.kind() == std::io::ErrorKind::InvalidInput)
        );
        assert_eq!(driver.application().patient_id, "drive");
    }
    // The native form independently rejects characters beyond its UTF-8 byte limit.
    info_span!("act")
        .in_scope(|| driver.type_text(&at_limit))
        .expect("inclusive scalar bound");
    let _assert = info_span!("assert").entered();
    assert_eq!(
        driver.application().patient_id,
        format!("drive{}", "界".repeat((128 - 5) / 3))
    );
    assert_presentation(&driver);
}

mod editing;

#[test]
fn distinct_identifiers_render_distinct_pixels() {
    use metis_platform::native::{AccessibilityAction, AccessibilityActionRequest};

    let _trace = super::tests::trace_patient_edits();
    let _case = info_span!(
        "distinct_identifiers_render_distinct_pixels",
        form = std::any::type_name::<NativeForm<MemoryTransport>>()
    )
    .entered();
    let render = |value: &str| {
        let mut form = info_span!("arrange").in_scope(driver);
        info_span!("act", value).in_scope(|| {
            form.dispatch(&[WindowEvent::AccessibilityAction {
                request: AccessibilityActionRequest {
                    target_node: super::native_accessibility::patient_input_identity(),
                    action: AccessibilityAction::SetValue,
                    value: Some(value.to_owned()),
                    delta: None,
                },
            }])
            .expect("set identifier");
        });
        info_span!("assert").in_scope(|| {
            assert_presentation(&form);
            assert_eq!(form.application().app.inputs().patient_id, value);
            let tree = form.application().app.semantic_tree().expect("tree");
            let field = tree
                .root
                .children
                .iter()
                .flat_map(|node| &node.children)
                .flat_map(|node| &node.children)
                .find(|node| node.id.as_deref() == Some("label-patient"))
                .expect("patient field");
            assert_eq!(field.value.as_deref(), Some(value));
            assert_eq!((form.frame().width, form.frame().height), (800, 600));
        });
        form
    };
    let first = render("東京");
    let second = render("大阪");
    let bounds = painted_rect(&first.application().app, "label-patient").expect("field");
    let changed = |a: &[u8], b: &[u8]| {
        assert_eq!(a.len(), b.len());
        a.chunks_exact(4)
            .zip(b.chunks_exact(4))
            .enumerate()
            .filter(|(index, (l, r))| {
                let i = i32::try_from(*index).expect("frame size");
                bounds.contains(i % 800, i / 800) && l != r
            })
            .count()
    };
    let latin = changed(render("AB").frame().rgba, render("CD").frame().rgba);
    let cjk = changed(first.frame().rgba, second.frame().rgba);
    info_span!("assert").in_scope(|| {
        assert_ne!(first.accessibility_tree(), second.accessibility_tree());
        assert!(latin > 0, "Latin controls must change the field");
        assert!(cjk > 0, "Japanese identifiers must change the field");
    });
}
