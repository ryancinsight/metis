//! The scaffold is the public starting point for a branded application.
use std::{fs, process::Command, time::SystemTime};

#[test]
fn init_supplies_a_replaceable_windows_icon() {
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let _test = tracing::info_span!("scaffold_identity").entered();
    let root = tracing::info_span!("arrange").in_scope(|| {
        let nonce = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .expect("clock after Unix epoch");
        std::env::temp_dir()
            .canonicalize()
            .expect("temp directory")
            .join(format!(
                "metis-icon-{}-{}",
                std::process::id(),
                nonce.as_nanos()
            ))
    });
    let (status, manifest, icon) = tracing::info_span!("act").in_scope(|| {
        let output = Command::new(env!("CARGO_BIN_EXE_metis"))
            .arg("init")
            .arg(&root)
            .output()
            .expect("run metis init");
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(root.join("metis.json")).expect("generated manifest"))
                .expect("JSON");
        let icon = fs::read(root.join("application.ico"));
        fs::remove_dir_all(root).expect("clean generated application");
        (output.status, manifest, icon)
    });
    let _assert = tracing::info_span!("assert").entered();
    assert!(status.success());
    assert_eq!(manifest["icon"], "application.ico");
    assert_eq!(
        icon.expect("editable project icon"),
        include_bytes!("../../../examples/browser/assets/metis-mark.ico")
    );
}

#[test]
fn malformed_or_unavailable_signing_never_builds_unsigned() {
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let _test = tracing::info_span!("signature_admission").entered();
    let cases = tracing::info_span!("arrange").in_scope(|| {
        let mut cases = vec![
            (vec!["--sign".to_owned()], "exactly one"),
            (vec!["--sign=".to_owned()], "use --sign"),
            (vec!["--sign".to_owned(), "1".repeat(39)], "40 hexadecimal"),
            (vec!["--sign".to_owned(), "z".repeat(40)], "40 hexadecimal"),
            (vec!["--sign".to_owned(), "a".repeat(41)], "40 hexadecimal"),
            (
                vec![
                    "--sign".to_owned(),
                    "1".repeat(40),
                    "--sign".to_owned(),
                    "2".repeat(40),
                ],
                "exactly one",
            ),
        ];
        if !cfg!(windows) {
            cases.push((
                vec!["--sign".to_owned(), "A1".repeat(20)],
                "requires Windows",
            ));
        }
        cases
    });
    for command in ["build", "package"] {
        for (selector, message) in &cases {
            let output = tracing::info_span!("act", command).in_scope(|| {
                Command::new(env!("CARGO_BIN_EXE_metis"))
                    .args([command, "missing.json", "out"])
                    .args(selector)
                    .output()
                    .expect("invoke native builder")
            });
            let _assert = tracing::info_span!("assert").entered();
            assert!(!output.status.success());
            let error = String::from_utf8_lossy(&output.stderr);
            assert!(error.contains(message), "{error}");
        }
    }
}
