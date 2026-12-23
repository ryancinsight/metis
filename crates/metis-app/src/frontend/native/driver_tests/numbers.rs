//! Numerical fields use the same painted, focused form as the desktop host.
use super::{assert_presentation, driver, painted_rect};
use crate::frontend::native::tests::trace_patient_edits;
use metis_platform::native::{CompositionPhase, ModifierState, WindowEvent};
use tracing::info_span;

fn key(code: u32, modifiers: ModifierState) -> WindowEvent {
    WindowEvent::KeyDown {
        virtual_key: code,
        repeated: false,
        modifiers,
    }
}

fn text(character: char) -> WindowEvent {
    WindowEvent::TextInput { character }
}

fn compose(phase: CompositionPhase, value: &str) -> WindowEvent {
    WindowEvent::TextComposition {
        phase,
        text: value.into(),
    }
}

#[test]
fn tab_pointer_and_selection_change_each_operand_without_partial_capture() {
    let _trace = trace_patient_edits();
    let mut form = info_span!("arrange").in_scope(driver);
    let original = form.frame().rgba.to_vec();
    let plain = ModifierState::NONE;
    let tab = key(9, plain);
    info_span!("act").in_scope(|| {
        form.dispatch(&[
            tab.clone(),
            text('7'),
            text('5'),
            tab.clone(),
            key(8, plain),
            tab.clone(),
            text('.'),
            text('5'),
        ])
        .expect("type across fields");
    });
    info_span!("assert").in_scope(|| {
        let app = &form.application().app;
        assert_eq!(app.focused_control(), "label-dose");
        assert_eq!(app.inputs().weight_kg.to_bits(), 75.0_f64.to_bits());
        assert_eq!(
            app.inputs().concentration_mg_ml.to_bits(),
            2.0_f64.to_bits()
        );
        assert_eq!(
            app.inputs().target_dose_mcg_kg_min.to_bits(),
            0.2_f64.to_bits()
        );
        assert_eq!(
            app.document()
                .find_element_by_id("output-status")
                .expect("authored form field")
                .text_content(),
            "Enter a finite number for concentration (mg/mL)"
        );
        assert_ne!(original, form.frame().rgba);
        assert_presentation(&form);
    });
    let field = painted_rect(&form.application().app, "label-conc").expect("concentration");
    info_span!("act").in_scope(|| {
        form.click(field.x + field.width / 2, field.y + field.height / 2)
            .expect("pointer");
        form.dispatch(&[
            text('2'),
            text('5'),
            key(0x25, plain),
            text('.'),
            tab,
            key(0x41, ModifierState::CONTROL),
            text('1'),
            text('e'),
            text('-'),
            text('1'),
            key(0x25, ModifierState::SHIFT),
            text('2'),
        ])
        .expect("selection and insertion");
    });
    info_span!("assert").in_scope(|| {
        let inputs = form.application().app.inputs();
        assert_eq!(inputs.patient_id, "drive");
        assert_eq!(inputs.weight_kg.to_bits(), 75.0_f64.to_bits());
        assert_eq!(inputs.concentration_mg_ml.to_bits(), 2.5_f64.to_bits());
        assert_eq!(inputs.target_dose_mcg_kg_min.to_bits(), 0.01_f64.to_bits());
        assert_presentation(&form);
    });
}

#[test]
fn preedit_stays_with_its_number_until_commit_or_focus_transfer() {
    let _trace = trace_patient_edits();
    let mut form = info_span!("arrange").in_scope(driver);
    let tab = key(9, ModifierState::NONE);
    info_span!("act").in_scope(|| {
        form.dispatch(&[
            tab.clone(),
            compose(CompositionPhase::Updated, "75"),
            key(13, ModifierState::NONE),
        ])
        .expect("preview");
    });
    info_span!("assert").in_scope(|| {
        let app = &form.application().app;
        assert!(
            app.document()
                .find_element_by_id("label-weight")
                .expect("authored form field")
                .text_content()
                .contains("[75]")
        );
        assert_eq!(app.inputs().weight_kg.to_bits(), 60.0_f64.to_bits());
        assert_eq!(app.composition(), Some("75"));
        assert_presentation(&form);
    });
    info_span!("act").in_scope(|| {
        form.dispatch(&[
            tab,
            compose(CompositionPhase::Updated, "2.5"),
            compose(CompositionPhase::Committed, "2.5"),
        ])
        .expect("transfer and commit");
    });
    info_span!("assert").in_scope(|| {
        let app = &form.application().app;
        assert_eq!(app.composition(), None);
        assert_eq!(app.inputs().weight_kg.to_bits(), 60.0_f64.to_bits());
        assert_eq!(
            app.inputs().concentration_mg_ml.to_bits(),
            2.5_f64.to_bits()
        );
        assert_eq!(app.inputs().patient_id, "drive");
        assert_presentation(&form);
    });
}

#[test]
fn decimal_arrows_respect_fraction_floor_precision_and_incomplete_input() {
    let _trace = trace_patient_edits();
    let plain = ModifierState::NONE;
    let mut form = info_span!("arrange").in_scope(driver);
    form.dispatch(&[key(9, plain)]).expect("focus weight");
    for (draft, code, expected) in [
        ("", 0x26, "1"),
        ("", 0x28, "0"),
        ("-3.5", 0x26, "0"),
        ("-3.5", 0x28, "-3.5"),
        ("-0.0", 0x26, "1"),
        ("12e-1", 0x28, "0.2"),
        ("1.0000000000000001", 0x28, "0.0000000000000001"),
        ("10000000000000001e-16", 0x28, "0.0000000000000001"),
        ("5e-324", 0x26, "1"),
        ("5e-324", 0x28, "0"),
        (".25", 0x26, "1.25"),
        ("0.1", 0x28, "0"),
        ("0", 0x28, "0"),
        ("9007199254740991", 0x26, "9007199254740992"),
        ("9007199254740992", 0x26, "9007199254740992"),
        ("9007199254740992", 0x28, "9007199254740991"),
        ("2e", 0x26, "2e"),
        ("1e309", 0x28, "1e309"),
    ] {
        info_span!("act", draft, code).in_scope(|| {
            let mut events = vec![key(0x41, ModifierState::CONTROL)];
            if draft.is_empty() {
                events.push(key(8, plain));
            } else {
                events.extend(draft.chars().map(text));
            }
            events.push(key(code, plain));
            form.dispatch(&events).expect("edit and step");
        });
        info_span!("assert", expected).in_scope(|| {
            let app = &form.application().app;
            let field = app
                .document()
                .find_element_by_id("label-weight")
                .expect("weight");
            assert_eq!(field.attributes["value"], expected);
            if let Ok(value) = expected.parse::<f64>()
                && value.is_finite()
            {
                assert_eq!(app.inputs().weight_kg.to_bits(), value.to_bits());
            } else {
                assert_eq!(
                    app.invalid_number(),
                    Some(metis_frontend::NumberField::Weight)
                );
            }
        });
    }
}
