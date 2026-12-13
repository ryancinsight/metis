use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static TEST_ID: AtomicUsize = AtomicUsize::new(0);

fn capture() -> tracing::subscriber::DefaultGuard {
    tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    )
}

fn fixture() -> (Application, PathBuf, Vec<(PathBuf, String)>) {
    let mut application = crate::manifest::tests::fixture();
    application.resources.clear();
    application.icon = None;
    let root = std::env::temp_dir().join(format!(
        "metis-platform-package-{}-{}",
        std::process::id(),
        TEST_ID.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&root).expect("package fixture directory");
    let executable_name = format!("metis-app{}", std::env::consts::EXE_SUFFIX);
    let executable = root.join(&executable_name);
    let resource = root.join("manual.txt");
    fs::write(&executable, b"executable").expect("executable fixture");
    fs::write(&resource, b"resource").expect("resource fixture");
    (
        application,
        root,
        vec![
            (executable, executable_name),
            (resource, "manual.txt".to_owned()),
        ],
    )
}

#[test]
fn macos_bundle_writes_info_plist_and_payload() {
    let _trace = capture();
    let _case = tracing::info_span!("macos_package").entered();
    let (application, root, staged) = tracing::info_span!("arrange").in_scope(fixture);
    let record = tracing::info_span!("act")
        .in_scope(|| build_for(Platform::MacOs, &application, &root, "metis-app", &staged))
        .expect("macOS package");
    let _assert = tracing::info_span!("assert").entered();
    assert_eq!(record.format, "macos-app-bundle");
    let executable = format!("metis-app{}", std::env::consts::EXE_SUFFIX);
    assert!(
        root.join("org.atlas.metis.demo.app/Contents/MacOS")
            .join(&executable)
            .is_file()
    );
    let plist = fs::read_to_string(root.join("org.atlas.metis.demo.app/Contents/Info.plist"))
        .expect("Info.plist");
    assert!(plist.contains("CFBundleIdentifier"));
    assert!(
        fs::read(
            root.join("org.atlas.metis.demo.app/Contents/MacOS")
                .join(&executable)
        )
        .expect("bundle executable")
        .starts_with(b"executable")
    );
    assert_eq!(
        fs::read_to_string(root.join("org.atlas.metis.demo.app/Contents/Resources/manual.txt"))
            .expect("bundle resource"),
        "resource"
    );
    assert!(plist.contains("<key>CFBundleIconFile</key><string>application.icns</string>"));
    let mark = include_bytes!("../../../metis-starter/icons/application.icns");
    assert_eq!(
        fs::read(
            root.join(&record.file)
                .join("Contents/Resources/application.icns")
        )
        .expect("default ICNS"),
        mark
    );
    let icon = record
        .files
        .iter()
        .find(|file| file.destination == "Contents/Resources/application.icns")
        .expect("icon inventory");
    assert_eq!(icon.sha256, digest(mark));
    assert_eq!(
        record.bytes,
        record.files.iter().map(|file| file.bytes).sum::<u64>()
    );
    assert_eq!(record.files.len(), 4);
    fs::remove_dir_all(root).expect("remove package fixture");
}

#[test]
fn linux_archive_contains_fhs_payload_and_desktop_entry() {
    let _trace = capture();
    let _case = tracing::info_span!("linux_package").entered();
    let (application, root, staged) = tracing::info_span!("arrange").in_scope(fixture);
    let record = tracing::info_span!("act")
        .in_scope(|| build_for(Platform::Linux, &application, &root, &staged[0].1, &staged))
        .expect("Linux package");
    let _assert = tracing::info_span!("assert").entered();
    assert_eq!(record.format, "linux-tar");
    let archive = fs::read(root.join("org.atlas.metis.demo.tar")).expect("tar archive");
    let text = String::from_utf8_lossy(&archive);
    assert!(text.contains("usr/bin/metis-app"));
    assert!(text.contains("usr/share/applications/org.atlas.metis.demo.desktop"));
    assert!(text.contains(&format!("Exec=/usr/bin/{} 60 2 0.2\n", staged[0].1)));
    assert!(
        archive
            .windows(b"executable".len())
            .any(|bytes| bytes == b"executable")
    );
    assert!(
        archive
            .windows(b"resource".len())
            .any(|bytes| bytes == b"resource")
    );
    assert_eq!(record.sha256, digest(&archive));
    assert_eq!(record.bytes, archive.len() as u64);
    let icon_path = "usr/share/org.atlas.metis.demo/metis-mark.png";
    assert!(text.contains(&format!("Icon=/{icon_path}\n")));
    let mark = include_bytes!("../../../../examples/browser/assets/metis-mark.png");
    let icon = record
        .files
        .iter()
        .find(|file| file.destination == icon_path)
        .expect("icon inventory");
    assert_eq!(icon.sha256, digest(mark));
    assert_eq!(record.files.len(), 4);
    let prefix = root.join("prefix");
    fs::create_dir(&prefix).expect("prefix");
    let prefix = prefix.canonicalize().expect("absolute prefix");
    super::super::install::install_archive(&root.join(&record.file), &prefix)
        .expect("install archive");
    let installed = prefix
        .join("share")
        .join(&application.id)
        .join("metis-mark.png");
    assert_eq!(fs::read(&installed).expect("installed icon"), mark);
    let desktop =
        fs::read_to_string(prefix.join("share/applications/org.atlas.metis.demo.desktop"))
            .expect("installed desktop");
    assert!(
        desktop
            .lines()
            .any(|line| line == format!("Icon={}", desktop_icon(&installed.to_string_lossy())))
    );
    fs::remove_dir_all(root).expect("remove package fixture");
}

#[test]
fn custom_launcher_keeps_the_declared_filename_and_bytes() {
    let _trace = capture();
    let _case = tracing::info_span!("custom_launcher").entered();
    let arrange = tracing::info_span!("arrange").entered();
    let (mut application, root, mut staged) = fixture();
    let icon = "assets/my mark.svg";
    let mark = include_bytes!("../../../../examples/browser/assets/metis-mark.svg");
    let source = root.join("custom.svg");
    fs::write(&source, mark).expect("custom icon");
    application.resources.push(crate::manifest::Resource {
        source: "custom.svg".to_owned(),
        destination: icon.to_owned(),
    });
    staged.push((source, icon.to_owned()));
    let prefix = root.join("prefix");
    fs::create_dir(&prefix).expect("prefix");
    let prefix = prefix.canonicalize().expect("absolute prefix");
    drop(arrange);
    let record = tracing::info_span!("act").in_scope(|| {
        let record = build_for(Platform::Linux, &application, &root, &staged[0].1, &staged)
            .expect("Linux package");
        super::super::install::install_archive(&root.join(&record.file), &prefix)
            .expect("install icon with escaped space");
        record
    });
    let _assert = tracing::info_span!("assert").entered();
    let installed = prefix.join("share").join(&application.id).join(icon);
    assert_eq!(fs::read(&installed).expect("installed icon"), mark);
    let desktop =
        fs::read_to_string(prefix.join("share/applications/org.atlas.metis.demo.desktop"))
            .expect("installed desktop");
    let expected = format!("Icon={}", desktop_icon(&installed.to_string_lossy()));
    assert_eq!(
        desktop
            .lines()
            .filter(|line| line.starts_with("Icon="))
            .collect::<Vec<_>>(),
        [expected]
    );
    assert_eq!(record.files.len(), 4);
    fs::remove_dir_all(root).expect("remove package fixture");
}

#[test]
fn launcher_directory_and_resource_prefix_can_coincide() {
    let _trace = capture();
    let _case = tracing::info_span!("shared_directory").entered();
    let arrange = tracing::info_span!("arrange").entered();
    let (mut application, root, mut staged) = fixture();
    application.id = "applications".to_owned();
    let destination = "metis-mark.png/manual.txt";
    application.resources.push(crate::manifest::Resource {
        source: "manual.txt".to_owned(),
        destination: destination.to_owned(),
    });
    staged[1].1 = destination.to_owned();
    application
        .validate()
        .expect("legal app and resource directory");
    let prefix = root.join("prefix");
    fs::create_dir(&prefix).expect("prefix");
    drop(arrange);
    tracing::info_span!("act").in_scope(|| {
        let record = build_for(Platform::Linux, &application, &root, &staged[0].1, &staged)
            .expect("package with directory collision");
        super::super::install::install_archive(&root.join(record.file), &prefix)
            .expect("install with shared directory");
    });
    let _assert = tracing::info_span!("assert").entered();
    let shared = prefix.join("share/applications");
    assert_eq!(
        fs::read(shared.join(destination)).expect("resource"),
        b"resource"
    );
    assert_eq!(
        fs::read(shared.join("metis-mark-1.png")).expect("generated icon"),
        crate::branding::LINUX
    );
    fs::remove_dir_all(root).expect("remove package fixture");
}

#[test]
fn tar_path_split_preserves_nested_destination() {
    let path = format!("usr/share/{}/{}", "x".repeat(100), "y".repeat(100));
    let (name, prefix) = split_tar_path(&path).expect("split path");
    assert_eq!(name.len(), 100);
    assert_eq!(prefix.len(), 110);
}

#[test]
fn desktop_words_preserve_empty_and_reserved_arguments() {
    assert_eq!(desktop_word(""), "\"\"");
    assert_eq!(desktop_word("a b"), "\"a b\"");
    assert_eq!(desktop_word("$HOME"), "\"\\\\$HOME\"");
    assert_eq!(desktop_word("a%b"), "\"a%%b\"");
    assert_eq!(desktop_word("a\u{60}b"), "\"a\\\\\u{60}b\"");
}

#[test]
fn desktop_icon_escapes_string_value_characters() {
    assert_eq!(desktop_icon("/tmp/a b;icon"), "/tmp/a\\sb\\;icon");
}

#[test]
fn declared_url_schemes_are_registered_in_desktop_entry_and_bundle() {
    let (mut application, root, _) = fixture();
    let unregistered = desktop_entry(
        &application,
        "metis-app",
        "usr/share/org.atlas.metis.demo/metis-mark.png",
    );
    assert!(!unregistered.contains("MimeType") && !unregistered.contains("%u"));
    assert!(url_schemes::plist_registration(&application).is_empty());

    application.url_schemes = vec!["org.atlas.viewer".to_owned(), "atlas-viewer".to_owned()];
    let entry = desktop_entry(
        &application,
        "metis-app",
        "usr/share/org.atlas.metis.demo/metis-mark.png",
    );
    let exec = entry
        .lines()
        .find(|line| line.starts_with("Exec="))
        .expect("Exec line");
    assert!(exec.ends_with(" %u"), "{exec}");
    assert!(
        entry.contains(
            "MimeType=x-scheme-handler/org.atlas.viewer;x-scheme-handler/atlas-viewer;\n"
        )
    );
    let plist = url_schemes::plist_registration(&application);
    assert!(plist.contains("<key>CFBundleURLName</key><string>org.atlas.metis.demo</string>"));
    assert!(
        plist.contains(
            "<array><string>org.atlas.viewer</string><string>atlas-viewer</string></array>"
        )
    );
    fs::remove_dir_all(root).expect("remove package fixture");
}

#[test]
fn declared_file_associations_are_registered_in_every_package() {
    let (mut application, root, staged) = fixture();
    assert!(file_associations::mime_package(&application).is_none());
    assert!(file_associations::plist_registration(&application).is_empty());
    application.file_associations = vec![crate::manifest::FileAssociation {
        extensions: vec!["dcm".to_owned(), "dicom".to_owned()],
        mime_type: "application/dicom".to_owned(),
        description: "DICOM <image>".to_owned(),
    }];
    application.url_schemes = vec!["org.atlas.viewer".to_owned()];
    let entry = desktop_entry(
        &application,
        "metis-app",
        "usr/share/org.atlas.metis.demo/metis-mark.png",
    );
    assert_eq!(entry.matches("%u").count(), 1, "{entry}");
    assert!(entry.contains("MimeType=x-scheme-handler/org.atlas.viewer;application/dicom;\n"));
    let package = file_associations::mime_package(&application).expect("MIME package");
    assert!(package.contains("<mime-type type=\"application/dicom\">"));
    assert!(package.contains("<comment>DICOM &lt;image&gt;</comment>"));
    assert!(package.contains("<glob pattern=\"*.dicom\"/>"));
    let plist = file_associations::plist_registration(&application);
    assert!(plist.contains("<key>CFBundleTypeName</key><string>DICOM &lt;image&gt;</string>"));
    assert!(plist.contains("<array><string>dcm</string><string>dicom</string></array>"));

    let record = build_for(Platform::Linux, &application, &root, &staged[0].1, &staged)
        .expect("Linux package");
    assert!(
        record
            .files
            .iter()
            .any(|file| file.destination == "usr/share/mime/packages/org.atlas.metis.demo.xml")
    );
    fs::remove_dir_all(root).expect("remove package fixture");
}

#[test]
fn ustar_searches_all_legal_byte_boundaries() {
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let prefix = tracing::info_span!("arrange").in_scope(|| format!("{}x", "é".repeat(77)));
    for (length, fits) in [(99, true), (100, true), (101, false)] {
        let suffix = format!("{}/f", "s".repeat(length - 2));
        let path = format!("{prefix}/{suffix}");
        let result = tracing::info_span!("act", length).in_scope(|| split_tar_path(&path));
        let _assert = tracing::info_span!("assert").entered();
        if fits {
            assert_eq!(
                result.expect("representable"),
                (suffix.as_str(), prefix.as_str())
            );
        } else {
            assert_eq!(
                result.expect_err("suffix too long").to_string(),
                "tar path exceeds the USTAR prefix and name fields"
            );
        }
    }
}

#[test]
fn linux_file_budget_counts_only_generated_artwork_as_an_extra_entry() {
    let _trace = capture();
    let _case = tracing::info_span!("linux_file_budget").entered();
    // One binary and the generated desktop entry leave 4,094 slots.
    // The built-in PNG costs one more slot than a declared image.
    for (resources, supplied, fits) in [
        (4093, false, true),
        (4094, false, false),
        (4094, true, true),
        (4095, true, false),
    ] {
        let app = tracing::info_span!("arrange", resources, supplied).in_scope(|| {
            let mut app = crate::manifest::tests::fixture();
            app.icon = None;
            app.resources = (0..resources)
                .map(|index| crate::manifest::Resource {
                    source: "docs/manual/applications.md".into(),
                    destination: format!("manual/{index}.md"),
                })
                .collect();
            if supplied {
                app.resources[0] = crate::manifest::Resource {
                    source: "examples/browser/assets/metis-mark.png".into(),
                    destination: "app.png".into(),
                };
            }
            app
        });
        let result = tracing::info_span!("act").in_scope(|| check_linux_paths(&app));
        let _assert = tracing::info_span!("assert", resources, supplied, fits).entered();
        if fits {
            result.expect("exactly 4096 package files");
        } else {
            assert_eq!(
                result.expect_err("4097 package files").to_string(),
                "generated Linux package exceeds the installer file limit"
            );
        }
    }
}

#[test]
fn linux_archive_preflight_and_written_headers_share_path_limits() {
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    let (mut app, root, mut staged) = tracing::info_span!("arrange").in_scope(fixture);
    let destination = format!("{}/{}/file", "a".repeat(90), "b".repeat(80));
    staged[1].1.clone_from(&destination);
    app.resources.push(crate::manifest::Resource {
        source: "manual.txt".into(),
        destination,
    });
    let act = tracing::info_span!("act").entered();
    check_linux_paths(&app).expect("valid non-final split");
    build_for(Platform::Linux, &app, &root, "metis-app", &staged).expect("write tar");
    let tar = fs::read(root.join(format!("{}.tar", app.id))).expect("archive");
    drop(act);
    let _assert = tracing::info_span!("assert").entered();
    // First file occupies a 512-byte header and one padded data block.
    let header = &tar[1024..1536];
    let text = |bytes: &[u8]| {
        String::from_utf8_lossy(bytes)
            .trim_end_matches(char::from(0))
            .to_owned()
    };
    let full = format!("{}/{}", text(&header[345..500]), text(&header[..100]));
    assert_eq!(full, format!("usr/share/{}/{}", app.id, staged[1].1));
    app.resources[0].destination = "a".repeat(101);
    assert_eq!(
        check_linux_paths(&app)
            .expect_err("resource suffix too long")
            .to_string(),
        "tar path exceeds the USTAR prefix and name fields"
    );
    app.resources.clear();
    app.id = "a".repeat(93);
    assert_eq!(
        check_linux_paths(&app)
            .expect_err("desktop suffix too long")
            .to_string(),
        "tar path exceeds the USTAR prefix and name fields"
    );
    fs::remove_dir_all(root).expect("remove fixture");
}
