//! Exercise the public automation command and both real process roles.

use super::{assert_session, execute};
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
fn native_plan_changes_the_form_and_checks_the_rendered_result() {
    let _trace = trace();
    for (weight, rate, displayed) in [
        ("60", 0.36, "Rate: 0.360 mL/hr (0.72 mg/hr)"),
        ("80", 0.48, "Rate: 0.480 mL/hr (0.96 mg/hr)"),
    ] {
        let _case = info_span!("native_session", weight).entered();
        let plan = info_span!("arrange").in_scope(|| {
            format!(
                r#"[
            {{"op":"activate","id":"command-menu-toggle"}},
            {{"op":"expect_expanded","id":"command-menu-toggle","expanded":true}},
            {{"op":"activate","id":"command-theme-dark"}},
            {{"op":"expect_expanded","id":"command-menu-toggle","expanded":false}},
            {{"op":"focus","id":"label-patient"}},
            {{"op":"set_value","id":"label-patient","value":"sample-界"}},
            {{"op":"expect_value","id":"label-patient","value":"sample-界"}},
            {{"op":"activate","id":"btn-calc"}},
            {{"op":"expect_name","id":"output-rate","name":"{displayed}"}}
        ]"#
            )
        });
        let (status, report) = info_span!("act")
            .in_scope(|| execute(&["--metis-native-drive", &plan, weight, "2", "0.2"]));
        let _assert = info_span!("assert").entered();
        assert!(status.success(), "{report}");
        assert_session(&report, rate);
        assert!(report.contains("native_steps=9"), "{report}");
        assert!(!report.contains("sample-界"), "{report}");
    }
}

#[test]
fn native_plan_fails_at_the_first_unmet_condition_before_submit() {
    let _trace = trace();
    let too_long = "界".repeat(43);
    for step in [
        r#"{"op":"activate","id":"command-theme-dark"}"#,
        r#"{"op":"activate","id":"not-a-control"}"#,
        r#"{"op":"click","id":"command-theme-dark"}"#,
        r#"{"op":"press_enter","id":"command-menu-toggle"}"#,
        r#"{"op":"activate","id":"label-patient"}"#,
        r#"{"op":"expect_value","id":"label-patient","value":"different"}"#,
        r#"{"op":"expect_expanded","id":"command-menu-toggle","expanded":true}"#,
        r#"{"op":"expect_name","id":"output-rate","name":"not displayed"}"#,
        &format!(r#"{{"op":"set_value","id":"label-patient","value":"{too_long}"}}"#),
    ] {
        let plan = info_span!("arrange").in_scope(|| {
            format!(
                r#"[{{"op":"focus","id":"btn-calc"}},{step},{{"op":"activate","id":"btn-calc"}}]"#
            )
        });
        let (status, report) = info_span!("act")
            .in_scope(|| execute(&["--metis-native-drive", &plan, "60", "2", "0.2"]));
        let _assert = info_span!("assert").entered();
        assert!(!status.success(), "{report}");
        assert!(report.contains("native step 2"), "{report}");
        assert!(
            !report.contains("native_steps=") && !report.contains("rate_ml_hr="),
            "{report}"
        );
        assert!(!report.contains(&too_long));
    }
}

#[test]
fn invalid_plans_cannot_launch_a_session() {
    let _trace = trace();
    let plans = info_span!("arrange").in_scope(|| {
        [
            "[]".to_owned(),
            r#"[{"op":"activate","id":"btn-calc","typo":1}]"#.into(),
            r#"[{"op":"focus","id":"label-patient"},{"op":"unknown"}]"#.into(),
            format!(
                r#"[{{"op":"expect_name","id":"header","name":"{}"}}]"#,
                "a".repeat(4096)
            ),
        ]
    });
    for plan in plans {
        for role in ["--metis-native-drive", "--metis-native-window-drive"] {
            let (status, report) =
                info_span!("act").in_scope(|| execute(&[role, &plan, "60", "2", "0.2"]));
            let _assert = info_span!("assert").entered();
            assert!(
                !status.success() && !report.contains("backend_pid="),
                "{report}"
            );
            assert!(report.contains("usage: metis-app"), "{report}");
        }
    }
}

#[test]
fn native_plan_limits_and_repeat_submission_are_observable() {
    let _trace = trace();
    let mut plan = info_span!("arrange").in_scope(|| {
        let value = "ø".repeat(64);
        let raw = format!(
            r#"[
          {{"op":"set_value","id":"label-patient","value":"{value}"}},
          {{"op":"expect_value","id":"label-patient","value":"{value}"}},
          {{"op":"activate","id":"btn-calc"}},
          {{"op":"activate","id":"btn-calc"}}
        ]"#
        );
        let padding = 4096 - raw.len();
        raw + &" ".repeat(padding)
    });
    let (status, report) =
        info_span!("act").in_scope(|| execute(&["--metis-native-drive", &plan, "80", "2", "0.2"]));
    info_span!("assert").in_scope(|| {
        assert!(status.success(), "{report}");
        assert_eq!(report.matches("native_submission=success").count(), 2);
        assert!(report.contains("3 audit records verified"), "{report}");
    });
    plan.push(' ');
    let (status, report) =
        info_span!("act").in_scope(|| execute(&["--metis-native-drive", &plan, "80", "2", "0.2"]));
    let _assert = info_span!("assert").entered();
    assert!(
        !status.success() && !report.contains("backend_pid="),
        "{report}"
    );
}

#[test]
fn automation_rejects_clipboard_and_failed_submissions() {
    let _trace = trace();
    let plans = info_span!("arrange").in_scope(|| [
        (r#"[{"op":"activate","id":"command-menu-toggle"},{"op":"activate","id":"command-copy-result"}]"#, "60", "native step 2"),
        (r#"[{"op":"activate","id":"btn-calc"}]"#, "-1", "native step 1"),
    ]);
    for (plan, weight, expected) in plans {
        let (status, report) = info_span!("act")
            .in_scope(|| execute(&["--metis-native-drive", plan, weight, "2", "0.2"]));
        let _assert = info_span!("assert").entered();
        assert!(!status.success() && report.contains(expected), "{report}");
        assert!(!report.contains("native_steps=") && !report.contains("native_submission=success"));
    }
}

#[cfg(not(feature = "webview2"))]
#[test]
fn native_build_rejects_embedded_pages_before_session_start() {
    let _trace = trace();
    let roles = info_span!("arrange").in_scope(|| {
        [
            "--metis-webview",
            "--metis-webview-frontend",
            "--metis-webview-permission-probe",
            "--metis-webview-permission-probe-frontend",
            "--metis-webview-permission-probe-capture",
            "--metis-webview-permission-probe-capture-frontend",
            "--metis-webview-theme-capture",
            "--metis-webview-theme-capture-frontend",
        ]
    });
    for role in roles {
        let (status, report) = info_span!("act", role).in_scope(|| {
            let capture =
                std::env::temp_dir().join(format!("metis-{}-disabled.png", std::process::id()));
            let mut args = vec![role];
            if role.contains("-capture") {
                args.push(capture.to_str().expect("capture path"));
            }
            if role.contains("-theme-") {
                args.push("dark");
            }
            args.extend(["60", "2", "0.2"]);
            execute(&args)
        });
        let _assert = info_span!("assert", role).entered();
        assert!(!status.success(), "{role}");
        assert!(
            report.contains("enable the webview2 feature"),
            "{role}: {report}"
        );
        assert!(!report.contains("backend_pid="), "{role}: {report}");
        assert!(!report.contains("frontend_pid="), "{role}: {report}");
    }
}
