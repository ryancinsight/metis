use super::{FrontendApp, MAX_COMPOSITION_BYTES};
use crate::commands::ApplicationCommand;
use metis_core::ErrorCode;
use metis_ipc::MemoryTransport;
use metis_platform::DisplayScale;
use metis_ui_lang::{DisplayCommand, TransitionProperty};
use std::time::Duration;

/// The color the shown frame paints for the badge.
fn painted_badge(app: &FrontendApp<MemoryTransport>) -> metis_ui_lang::Color {
    let display = app.painted_display().expect("the form has painted a frame");
    let badge = display
        .element_index("status-badge")
        .expect("the badge declares a transition");
    display
        .element_color(badge, TransitionProperty::Color)
        .expect("the badge paints a text color")
}

#[test]
fn the_authored_badge_declares_the_transition_it_is_sampled_with() {
    let (transport, _peer) = MemoryTransport::pair();
    let app = FrontendApp::new(transport, 800, 600).expect("initial form");
    let display = app.painted_display().expect("initial frame");
    let badge = display
        .element_index("status-badge")
        .expect("the badge is the authored animated element");
    let transition = display
        .element_transition(badge)
        .expect("the badge declares a transition");
    assert_eq!(transition.property(), TransitionProperty::Color);
    assert_eq!(transition.duration(), Duration::from_millis(150));
    // No clock was supplied, so the declared target paints in one frame.
    assert_eq!(painted_badge(&app), super::super::BADGE_READY);
    assert_eq!(app.next_tick(), None);
}

#[test]
fn a_palette_change_settles_instead_of_interpolating() {
    let (transport, _peer) = MemoryTransport::pair();
    let mut app = FrontendApp::new(transport, 800, 600).expect("initial form");
    app.set_now(Duration::ZERO);
    app.activate_command(ApplicationCommand::ThemeDark)
        .expect("dark theme");

    // A palette change recolors every command, so it paints the new palette
    // rather than interpolating towards it, and schedules no frame.
    assert_eq!(app.next_tick(), None);
}

#[test]
fn resize_replaces_surface_and_preserves_it_on_invalid_dimensions() {
    let (transport, _peer) = MemoryTransport::pair();
    let mut app = FrontendApp::new(transport, 800, 600).expect("initial form");
    app.resize(640, 480).expect("valid resize");
    assert_eq!(app.framebuffer().width(), 640);
    assert_eq!(app.framebuffer().height(), 480);

    let error = app.resize(0, 480).expect_err("zero width");
    assert_eq!(error.code, ErrorCode::SurfaceAllocationError);
    assert_eq!(app.framebuffer().width(), 640);
    assert_eq!(app.framebuffer().height(), 480);
}

#[test]
fn composition_is_transient_and_bounded() {
    let (transport, _peer) = MemoryTransport::pair();
    let mut app = FrontendApp::new(transport, 800, 600).expect("initial form");
    app.set_composition(Some("東京".to_owned()))
        .expect("bounded composition");
    assert_eq!(app.composition(), Some("東京"));
    assert_eq!(
        app.document()
            .find_element_by_id("label-patient")
            .expect("patient label")
            .text_content(),
        "Patient ID: PT-9042-ALPHA [東京]"
    );

    let error = app
        .set_composition(Some("x".repeat(MAX_COMPOSITION_BYTES + 1)))
        .expect_err("oversized composition");
    assert_eq!(error.code, ErrorCode::PayloadTooLarge);
    assert_eq!(app.composition(), Some("東京"));

    app.set_inputs("PT-2", 70.0, 4.0, 0.5)
        .expect("committed input edit");
    assert_eq!(app.composition(), None);
}

#[test]
fn display_scale_repaints_text_and_preserves_the_new_capability() {
    let (transport, _peer) = MemoryTransport::pair();
    let mut app = FrontendApp::new(transport, 800, 600).expect("initial form");
    let scale = DisplayScale::from_milli(1_500).expect("150 percent");
    app.set_display_scale(scale).expect("scaled form");
    assert_eq!(app.display_scale(), scale);
    let command = app.document().clone();
    let display = metis_ui_lang::compute_layout(
        &command,
        metis_ui_lang::LayoutViewport::with_scale(800, 600, scale),
    )
    .expect("scaled layout");
    assert!(display.commands().iter().any(|command| matches!(
        command,
        // The default 14-pixel size at 150 percent is 21 device
        // pixels per em, exact in binary.
        DisplayCommand::DrawText { style, .. }
            if (style.size.pixels() - 21.0).abs() < f64::EPSILON
    )));
}

#[test]
fn authored_form_exposes_host_neutral_semantics() {
    let (transport, _peer) = MemoryTransport::pair();
    let mut app = FrontendApp::new(transport, 800, 600).expect("initial form");
    let tree = app.semantic_tree().expect("semantic tree");
    assert_eq!(tree.root.id.as_deref(), Some("main-screen"));
    assert_eq!(tree.root.role, metis_ui_lang::SemanticRole::Application);
    assert_eq!(tree.root.name, "");
    let check_status = |tree: &metis_ui_lang::SemanticTree, expected: &str| {
        let status = tree
            .root
            .children
            .iter()
            .flat_map(|node| &node.children)
            .find(|node| node.id.as_deref() == Some("command-status"))
            .expect("command status");
        assert_eq!(status.name, expected);
    };
    check_status(&tree, "Commands ready");
    app.activate_command(ApplicationCommand::ThemeDark)
        .expect("change theme");
    check_status(&app.semantic_tree().expect("updated tree"), "Theme: dark");
    let button = tree
        .root
        .children
        .iter()
        .flat_map(|node| node.children.iter())
        .flat_map(|node| node.children.iter())
        .find(|node| node.id.as_deref() == Some("btn-calc"))
        .expect("submit action");
    assert_eq!(button.role, metis_ui_lang::SemanticRole::Button);
    assert!(button.focusable);
    assert_eq!(
        button.actions,
        vec![metis_ui_lang::SemanticAction::Activate]
    );
    for (id, name, value) in [
        ("label-patient", "Patient ID", "PT-9042-ALPHA"),
        ("label-weight", "Weight (kg)", "72.50"),
        ("label-conc", "Concentration (mg/mL)", "4.00"),
        ("label-dose", "Target dose (mcg/kg/min)", "0.500"),
    ] {
        let field = tree
            .root
            .children
            .iter()
            .flat_map(|node| &node.children)
            .flat_map(|node| &node.children)
            .find(|node| node.id.as_deref() == Some(id))
            .expect("authored field");
        assert_eq!(field.role, metis_ui_lang::SemanticRole::TextBox);
        assert_eq!(field.name, name);
        assert_eq!(field.value.as_deref(), Some(value));
        assert!(field.focusable && !field.disabled && !field.hidden);
        assert_eq!(field.actions, [metis_ui_lang::SemanticAction::SetValue]);
    }
}

#[test]
fn numerical_drafts_round_trip_binary64_and_recover_from_partial_text() {
    use crate::{FormState, NumberField};
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let (transport, _peer) = MemoryTransport::pair();
    let mut app = tracing::info_span!("arrange")
        .in_scope(|| FrontendApp::new(transport, 800, 600).expect("form"));
    for weight in [
        0.25_f64.next_down(),
        0.25,
        0.25_f64.next_up(),
        500.0_f64.next_up(),
        1e22,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        -f64::MAX,
        -0.0,
    ] {
        let _case = tracing::info_span!("capture", weight).entered();
        tracing::info_span!("act").in_scope(|| {
            app.set_inputs("sample", weight, 4.0, 0.5).expect("capture");
            app.set_number_text(NumberField::Concentration, "1e-")
                .expect("partial");
            app.set_patient_id("updated").expect("patient");
        });
        tracing::info_span!("assert").in_scope(|| {
            assert_eq!(app.invalid_number(), Some(NumberField::Concentration));
            assert_eq!(
                app.submit_calculation().expect_err("local block").code,
                ErrorCode::NumericInstability
            );
            assert_eq!(app.state(), &FormState::Idle);
            assert!(
                app.set_number_text(NumberField::Concentration, "1e-3")
                    .expect("repair")
            );
            assert_eq!(app.invalid_number(), None);
            assert_eq!(app.inputs().patient_id, "updated");
            assert_eq!(app.inputs().weight_kg.to_bits(), weight.to_bits());
            assert_eq!(
                app.inputs().concentration_mg_ml.to_bits(),
                0.001_f64.to_bits()
            );
            let exact = "-1.7976931348623157e-308";
            assert!(
                app.set_number_text(NumberField::Dose, exact)
                    .expect("full line")
            );
            let before = app.accessibility_revision();
            assert!(
                !app.set_number_text(NumberField::Dose, &format!("{exact}1"))
                    .expect("overflow")
            );
            assert_eq!(app.accessibility_revision(), before);
            assert_eq!(
                app.inputs().target_dose_mcg_kg_min.to_bits(),
                (-1.797_693_134_862_315_7e-308_f64).to_bits()
            );
        });
    }
}
