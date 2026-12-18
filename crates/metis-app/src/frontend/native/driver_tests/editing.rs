//! Editing and preedit ownership through the native event queue.

use super::{assert_presentation, driver};
use crate::frontend::native::{native_accessibility, tests::trace_patient_edits};
use metis_platform::native::{
    AccessibilityAction, AccessibilityActionRequest, CompositionPhase, ModifierState, NativeFlow,
    WindowEvent,
};
use tracing::info_span;

fn key(virtual_key: u32, modifiers: ModifierState, repeated: bool) -> WindowEvent {
    WindowEvent::KeyDown {
        virtual_key,
        modifiers,
        repeated,
    }
}

fn ime(phase: CompositionPhase, text: &str) -> WindowEvent {
    WindowEvent::TextComposition {
        phase,
        text: text.into(),
    }
}

fn assist(target_node: u64, action: AccessibilityAction) -> WindowEvent {
    WindowEvent::AccessibilityAction {
        request: AccessibilityActionRequest {
            target_node,
            action,
            value: None,
            delta: None,
        },
    }
}

#[test]
fn preedit_reserves_editing_and_submit_until_one_commit() {
    use CompositionPhase::{Committed, Started, Updated};
    let _trace = trace_patient_edits();
    let mut form = info_span!("arrange").in_scope(driver);
    let original = form.frame().rgba.to_vec();
    for (phase, text) in [(Started, ""), (Updated, "京都")] {
        form.dispatch(&[ime(phase, text)]).expect("preedit");
        let before = form.frame().rgba.to_vec();
        for event in [
            key(8, ModifierState::NONE, true),
            key(13, ModifierState::NONE, false),
            key(13, ModifierState::CONTROL, false),
            WindowEvent::TextInput { character: 'x' },
            ime(Updated, "bad\n"),
            assist(
                native_accessibility::submit_button_identity(),
                AccessibilityAction::Activate,
            ),
        ] {
            let _span = info_span!("preedit", ?event, ?phase).entered();
            let result = info_span!("act").in_scope(|| form.dispatch(&[event]));
            info_span!("assert").in_scope(|| {
                assert!(
                    matches!(result, Ok(NativeFlow::Continue { .. })),
                    "{result:?}"
                );
                assert_eq!(form.application().app.composition(), Some(text));
                assert_eq!(form.application().app.inputs().patient_id, "drive");
                assert_eq!(form.frame().rgba, before);
                assert_presentation(&form);
            });
        }
    }
    info_span!("act").in_scope(|| {
        form.dispatch(&[ime(Committed, "京都"), ime(CompositionPhase::Canceled, "")])
            .expect("one commit");
    });
    info_span!("assert").in_scope(|| {
        assert_eq!(form.application().app.composition(), None);
        assert_eq!(form.application().app.inputs().patient_id, "drive京都");
        assert_eq!(form.application().patient_id, "drive京都");
        assert_ne!(form.frame().rgba, original);
        assert_presentation(&form);
    });
}

#[test]
fn cancel_or_focus_transfer_removes_preview_without_deleting_text() {
    use CompositionPhase::{Canceled, Updated};
    let _trace = trace_patient_edits();
    for event in [
        ime(Canceled, ""),
        key(27, ModifierState::NONE, false),
        key(9, ModifierState::NONE, false),
        assist(
            native_accessibility::submit_button_identity(),
            AccessibilityAction::Focus,
        ),
        WindowEvent::FocusLost,
    ] {
        let _span = info_span!("cancel", ?event).entered();
        let mut form = info_span!("arrange").in_scope(driver);
        let initial = form.frame().rgba.to_vec();
        form.dispatch(&[ime(Updated, "ABC")])
            .expect("active preview");
        let preview = form.frame().rgba.to_vec();
        assert_ne!(preview, initial);
        let result = info_span!("act").in_scope(|| form.dispatch(&[event]));
        info_span!("assert").in_scope(|| {
            assert!(
                matches!(result, Ok(NativeFlow::Continue { .. })),
                "{result:?}"
            );
            assert_eq!(form.application().app.composition(), None);
            assert_eq!(form.application().app.inputs().patient_id, "drive");
            assert_ne!(form.frame().rgba, preview);
            assert_presentation(&form);
        });
    }
}

#[test]
fn paired_backspace_contract() {
    use crate::frontend::native::NativeForm;
    use metis_ipc::MemoryTransport;
    use metis_platform::native::{
        NativeDriver,
        controls::{Control, Panel, Value},
    };

    let _trace = trace_patient_edits();
    let _case = info_span!(
        "paired_backspace_contract",
        form = std::any::type_name::<NativeForm<MemoryTransport>>()
    )
    .entered();
    let mut differences = Vec::new();
    // Each suffix is one editing unit in the panel. During preedit the
    // IME owns Backspace, so no committed text should change.
    for suffix in ["x", "界", "e\u{301}", "👩‍🔬", "🇯🇵", "👋🏽", ""] {
        let _fixture = info_span!("fixture", suffix).entered();
        let mut edits = Vec::new();
        let (mut form, mut panel) = info_span!("arrange").in_scope(|| {
            let panel = Panel::new(
                420,
                260,
                "Editor",
                [Control::text_input(1, "Reference", "drive")],
                |rows, change| {
                    assert_eq!(change.value, Value::Text);
                    edits.push(rows.text(change.id).expect("edited field").to_owned());
                    Ok(())
                },
            )
            .expect("panel");
            let mut panel = NativeDriver::new(panel).expect("panel driver");
            panel
                .dispatch(&[key(9, ModifierState::NONE, false)])
                .expect("focus panel field");
            let form = driver();
            assert!(form.application().patient_has_focus());
            (form, panel)
        });
        info_span!("act").in_scope(|| {
            if suffix.is_empty() {
                let ime = [
                    WindowEvent::TextComposition {
                        phase: CompositionPhase::Started,
                        text: String::new(),
                    },
                    WindowEvent::TextComposition {
                        phase: CompositionPhase::Updated,
                        text: "東京".into(),
                    },
                ];
                form.dispatch(&ime).expect("form preview");
                panel.dispatch(&ime).expect("panel preview");
                assert_eq!(form.application().app.composition(), Some("東京"));
            } else {
                form.type_text(suffix).expect("form input");
                panel.type_text(suffix).expect("panel input");
            }
            let before = format!("drive{suffix}");
            assert_eq!(form.application().app.inputs().patient_id, before);
            assert_eq!(
                panel.application().controls().text(1),
                Some(before.as_str())
            );
            form.dispatch(&[key(8, ModifierState::NONE, false)])
                .expect("form backspace");
            panel
                .dispatch(&[key(8, ModifierState::NONE, false)])
                .expect("panel backspace");
        });
        info_span!("assert").in_scope(|| {
            assert_presentation(&form);
            let actual = &form.application().app.inputs().patient_id;
            assert_eq!(actual, &form.application().patient_id);
            assert_eq!(panel.application().controls().text(1), Some("drive"));
            assert_eq!(panel.application().controls().text_selection(1), Some(5..5));
        });
        drop(panel);
        info_span!("assert").in_scope(|| {
            let actual = &form.application().app.inputs().patient_id;
            let preview = form.application().app.composition();
            if suffix.is_empty() {
                assert!(edits.is_empty());
            } else {
                assert_eq!(edits.last().map(String::as_str), Some("drive"));
            }
            if actual != "drive" || preview != suffix.is_empty().then_some("東京") {
                differences.push((suffix, actual.clone(), preview.map(str::to_owned)));
            }
        });
    }
    assert_eq!(
        differences,
        vec![],
        "(suffix, committed form text, preedit)"
    );
}

#[test]
fn focus_loss_fences_the_remaining_input_in_the_same_batch() {
    use CompositionPhase::{Canceled, Committed, Updated};
    let _trace = trace_patient_edits();
    let mut form = info_span!("arrange").in_scope(driver);
    let before = form.frame().rgba.to_vec();
    let result = info_span!("act").in_scope(|| {
        form.dispatch(&[
            ime(Updated, "AB"),
            WindowEvent::FocusLost,
            key(13, ModifierState::NONE, false),
            key(13, ModifierState::CONTROL, false),
            key(9, ModifierState::NONE, false),
            key(8, ModifierState::NONE, false),
            ime(Committed, "AB"),
            WindowEvent::TextInput { character: 'x' },
        ])
    });
    info_span!("assert").in_scope(|| {
        assert!(
            matches!(result, Ok(NativeFlow::Continue { .. })),
            "{result:?}"
        );
        assert_eq!(form.application().app.composition(), None);
        assert_eq!(form.application().app.inputs().patient_id, "drive");
        assert_eq!(form.frame().rgba, before);
        assert_presentation(&form);
    });
    // Desktop adapters can send an empty preedit (cancellation) just before commit.
    info_span!("act")
        .in_scope(|| {
            form.dispatch(&[
                WindowEvent::FocusGained,
                ime(Updated, "東京"),
                ime(Canceled, ""),
                ime(Committed, "東京"),
            ])
        })
        .expect("focus regained");
    info_span!("assert").in_scope(|| {
        assert!(form.application().patient_has_focus());
        assert_eq!(form.application().app.inputs().patient_id, "drive東京");
        assert_eq!(form.application().app.composition(), None);
        assert_presentation(&form);
    });
}

#[test]
fn modified_backspace_and_click_during_preedit_preserve_the_identifier() {
    let _trace = trace_patient_edits();
    let mut form = info_span!("arrange").in_scope(driver);
    let before = form.frame().rgba.to_vec();
    for modifiers in [
        ModifierState::CONTROL,
        ModifierState::ALT,
        ModifierState::META,
    ] {
        info_span!("act", ?modifiers)
            .in_scope(|| form.dispatch(&[key(8, modifiers, false)]))
            .expect("modified backspace");
        info_span!("assert").in_scope(|| {
            assert_eq!(form.application().patient_id, "drive");
            assert_eq!(form.frame().rgba, before);
        });
    }
    form.dispatch(&[ime(CompositionPhase::Updated, "ABC")])
        .expect("preview");
    let button = super::painted_rect(&form.application().app, "btn-calc").expect("submit button");
    let result = info_span!("act").in_scope(|| form.click(button.x, button.y));
    info_span!("assert").in_scope(|| {
        assert!(
            matches!(result, Ok(NativeFlow::Continue { .. })),
            "{result:?}"
        );
        assert_eq!(form.application().app.focused_control(), "btn-calc");
        assert_eq!(form.application().app.composition(), None);
        assert_eq!(form.application().app.inputs().patient_id, "drive");
        assert_presentation(&form);
    });
}
