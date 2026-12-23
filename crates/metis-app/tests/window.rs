//! Public supervised desktop contract. Run on a desktop or a private display.
use std::process::Command;
use tracing::info_span;

fn trace() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

#[test]
fn visible_native_session() {
    let _trace = trace();
    let _session = info_span!("desktop", os = std::env::consts::OS).entered();
    let plan = info_span!("arrange").in_scope(|| {
        r#"[
            {"op":"focus","id":"label-patient"},
            {"op":"set_value","id":"label-patient","value":"μ界"},
            {"op":"expect_value","id":"label-patient","value":"μ界"},
            {"op":"activate","id":"btn-calc"},
            {"op":"expect_name","id":"output-rate","name":"Rate: 0.480 mL/hr (0.96 mg/hr)"}
        ]"#
    });
    let output = info_span!("act").in_scope(|| {
        Command::new(env!("CARGO_BIN_EXE_metis-app"))
            .args(["--metis-native-window-drive", plan, "80", "2", "0.2"])
            .output()
            .expect("launch")
    });
    let _assert = info_span!("assert").entered();
    let report = String::from_utf8(output.stderr).expect("report");
    assert!(output.status.success(), "{report}");
    assert!(output.stdout.is_empty());
    assert!(report.contains("native_window_presented="), "{report}");
    assert!(report.contains("native_steps=5"), "{report}");
    assert!(report.contains("2 audit records verified"), "{report}");
    assert!(!report.contains("μ界"));
}

#[test]
fn pointer_and_keyboard_use_painted_and_focused_controls() {
    let _trace = trace();
    let _session = info_span!("native_actions", os = std::env::consts::OS).entered();
    let plan = info_span!("arrange").in_scope(|| {
        r#"[
        {"op":"click","id":"command-menu-toggle"},
        {"op":"expect_expanded","id":"command-menu-toggle","expanded":true},
        {"op":"click","id":"command-theme-dark"},
        {"op":"focus","id":"btn-calc"},
        {"op":"press_enter","id":"btn-calc"},
        {"op":"expect_name","id":"output-rate","name":"Rate: 0.360 mL/hr (0.72 mg/hr)"},
        {"op":"click","id":"btn-calc"}
    ]"#
    });
    for role in ["--metis-native-window-drive", "--metis-native-drive"] {
        let output = info_span!("act", role).in_scope(|| {
            Command::new(env!("CARGO_BIN_EXE_metis-app"))
                .args([role, plan, "60", "2", "0.2"])
                .output()
                .expect("launch")
        });
        let _assert = info_span!("assert").entered();
        let report = String::from_utf8(output.stderr).expect("report");
        assert!(output.status.success(), "{report}");
        assert_eq!(
            report.contains("native_window_presented="),
            role == "--metis-native-window-drive"
        );
        assert_eq!(
            report.matches("native_submission=success").count(),
            2,
            "{report}"
        );
        assert!(report.contains("3 audit records verified"), "{report}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn missing_display_fails_only_the_requested_desktop_mode() {
    let _trace = trace();
    let plan = info_span!("arrange").in_scope(|| r#"[{"op":"activate","id":"btn-calc"}]"#);
    for role in ["--metis-native-window-drive", "--metis-native-drive"] {
        let output = info_span!("act", role).in_scope(|| {
            Command::new(env!("CARGO_BIN_EXE_metis-app"))
                .env_remove("DISPLAY")
                .env_remove("WAYLAND_DISPLAY")
                .env_remove("WAYLAND_SOCKET")
                .args([role, plan, "60", "2", "0.2"])
                .output()
                .expect("launch")
        });
        let _assert = info_span!("assert").entered();
        let report = String::from_utf8(output.stderr).expect("report");
        assert_eq!(
            output.status.success(),
            role == "--metis-native-drive",
            "{report}"
        );
        assert!(!report.contains("native_window_presented="));
        assert_eq!(
            report.contains("cannot open native desktop"),
            role == "--metis-native-window-drive",
            "{report}"
        );
        assert_eq!(
            report.contains("2 audit records verified"),
            role == "--metis-native-drive"
        );
    }
}

#[test]
fn edit_three_numbers_then_correct_a_rejected_capture_in_the_same_window() {
    let _trace = trace();
    // The first accepted values give 2.25 mg/hr and 0.9 mL/hr. Halving
    // only the dose must halve both outputs on the next audited submission.
    let plan = info_span!("arrange").in_scope(|| r#"[
        {"op":"click","id":"label-weight"},
        {"op":"set_value","id":"label-weight","value":"75"},
        {"op":"click","id":"label-conc"},
        {"op":"set_value","id":"label-conc","value":"2.5"},
        {"op":"click","id":"label-dose"},
        {"op":"set_value","id":"label-dose","value":"5e-"},
        {"op":"expect_name","id":"output-status","name":"Enter a finite number for target dose (mcg/kg/min)"},
        {"op":"set_value","id":"label-dose","value":"5e-1"},
        {"op":"press_enter","id":"label-dose"},
        {"op":"expect_name","id":"output-rate","name":"Rate: 0.900 mL/hr (2.25 mg/hr)"},
        {"op":"set_value","id":"label-dose","value":"0.25"},
        {"op":"expect_name","id":"output-rate","name":"Rate: Awaiting Backend Calculation..."},
        {"op":"click","id":"btn-calc"},
        {"op":"expect_name","id":"output-rate","name":"Rate: 0.450 mL/hr (1.12 mg/hr)"}
    ]"#);
    for role in ["--metis-native-window-drive", "--metis-native-drive"] {
        let result = info_span!("act", role).in_scope(|| {
            Command::new(env!("CARGO_BIN_EXE_metis-app"))
                .args([role, plan, "60", "2", "0.2"])
                .output()
                .expect("demo")
        });
        let _assert = info_span!("assert").entered();
        let report = String::from_utf8(result.stderr).expect("diagnostics");
        assert!(result.status.success(), "{report}");
        assert_eq!(
            report.contains("native_window_presented="),
            role == "--metis-native-window-drive"
        );
        assert!(
            report.contains("rate_ml_hr=0.9 drug_rate_mg_hr=2.25 audit_sequence=2 "),
            "{report}"
        );
        assert!(
            report.contains("rate_ml_hr=0.45 drug_rate_mg_hr=1.125 audit_sequence=3 "),
            "{report}"
        );
        assert!(report.contains("3 audit records verified"), "{report}");
    }
}

#[test]
fn theme_selection_preserves_number_drafts_and_stepping_recomputes_both_rates() {
    let _trace = trace();
    let plan = info_span!("arrange").in_scope(|| {
        r#"[
        {"op":"expect_value","id":"theme-mode","value":"system"},
        {"op":"set_value","id":"label-conc","value":"2.5e"},
        {"op":"click","id":"theme-mode"},
        {"op":"expect_expanded","id":"theme-mode","expanded":true},
        {"op":"click","id":"theme-high-contrast"},
        {"op":"expect_value","id":"theme-mode","value":"high-contrast"},
        {"op":"expect_value","id":"label-conc","value":"2.5e"},
        {"op":"set_value","id":"label-conc","value":"2.5"},
        {"op":"click","id":"weight-up"},
        {"op":"expect_value","id":"label-weight","value":"75"},
        {"op":"activate","id":"conc-up"},
        {"op":"expect_value","id":"label-conc","value":"3.5"},
        {"op":"click","id":"conc-down"},
        {"op":"click","id":"dose-down"},
        {"op":"expect_value","id":"label-dose","value":"0.5"},
        {"op":"activate","id":"btn-calc"},
        {"op":"activate","id":"theme-mode"},
        {"op":"activate","id":"theme-light"},
        {"op":"expect_value","id":"theme-mode","value":"light"},
        {"op":"expect_name","id":"output-rate","name":"Rate: 0.900 mL/hr (2.25 mg/hr)"},
        {"op":"activate","id":"theme-mode"},
        {"op":"activate","id":"theme-dark"},
        {"op":"expect_value","id":"theme-mode","value":"dark"},
        {"op":"activate","id":"theme-mode"},
        {"op":"activate","id":"theme-system"},
        {"op":"expect_value","id":"theme-mode","value":"system"},
        {"op":"activate","id":"dose-up"},
        {"op":"expect_name","id":"output-rate","name":"Rate: Awaiting Backend Calculation..."},
        {"op":"activate","id":"btn-calc"},
        {"op":"expect_name","id":"output-rate","name":"Rate: 2.700 mL/hr (6.75 mg/hr)"}
    ]"#
    });
    for role in ["--metis-native-drive", "--metis-native-window-drive"] {
        let result = info_span!("act", role).in_scope(|| {
            Command::new(env!("CARGO_BIN_EXE_metis-app"))
                .args([role, plan, "74", "2", "1.5"])
                .output()
                .expect("demo")
        });
        let _assert = info_span!("assert").entered();
        let report = String::from_utf8(result.stderr).expect("diagnostics");
        assert!(result.status.success(), "{report}");
        assert!(
            report.contains("rate_ml_hr=0.9 drug_rate_mg_hr=2.25 audit_sequence=2 "),
            "{report}"
        );
        assert!(
            report.contains("rate_ml_hr=2.7 drug_rate_mg_hr=6.75 audit_sequence=3 "),
            "{report}"
        );
        assert!(report.contains("3 audit records verified"), "{report}");
    }
}
