use super::*;

#[test]
fn rejected_patient_edits_leave_the_next_event_live() {
    let _trace = trace_patient_edits();
    for event in [
        WindowEvent::TextInput { character: '界' },
        WindowEvent::TextComposition {
            phase: CompositionPhase::Committed,
            text: "界".into(),
        },
        WindowEvent::TextComposition {
            phase: CompositionPhase::Updated,
            text: "界".repeat(43),
        },
        WindowEvent::TextComposition {
            phase: CompositionPhase::Started,
            text: "a\nb".into(),
        },
    ] {
        let (transport, _peer) = MemoryTransport::pair();
        let initial = "x".repeat(MAX_PATIENT_ID_BYTES - 1);
        let mut form = tracing::info_span!("arrange").in_scope(|| {
            let mut app = FrontendApp::new(transport, 800, 600).expect("form");
            app.set_inputs(
                &initial,
                patient_mass_kg(70.0),
                drug_concentration_mg_per_ml(4.0),
                MicrogramsPerKilogramMinute::new(0.5),
            )
            .expect("initial inputs");
            NativeForm {
                app,
                pid: 1,
                patient_id: initial.clone(),
                focused: true,
                taken_accessibility: None,
                started: std::time::Instant::now(),
            }
        });
        if matches!(
            event,
            WindowEvent::TextComposition {
                phase: CompositionPhase::Committed,
                ..
            }
        ) {
            form.handle_events(&[WindowEvent::TextComposition {
                phase: CompositionPhase::Updated,
                text: "界".into(),
            }])
            .expect("valid preedit");
            assert_eq!(form.app.composition(), Some("界"));
        }
        let flow = tracing::info_span!("act", ?event).in_scope(|| form.handle_events(&[event]));
        let _assert = tracing::info_span!("assert").entered();
        assert!(matches!(flow, Ok(NativeFlow::Continue { .. })), "{flow:?}");
        assert_eq!(form.app.inputs().patient_id, initial);
        assert_eq!(form.patient_id, initial);
        assert_eq!(form.app.composition(), None);
        form.handle_events(&[WindowEvent::TextInput { character: 'z' }])
            .expect("next edit");
        assert_eq!(form.patient_id, format!("{initial}z"));
        form.handle_events(&[WindowEvent::TextInput { character: 'a' }])
            .expect("at bound");
        assert_eq!(form.app.inputs().patient_id, format!("{initial}z"));
    }
}
