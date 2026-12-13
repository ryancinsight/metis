//! Link an application icon only into the selected Cargo binary.
//! Passing global rustflags would also brand unrelated build scripts, helper
//! applications and dependencies. Each call retains Cargo's package identity.
use super::{
    CARGO_BUILD_DEADLINE,
    artifacts::{artifacts, targets},
    cargo_target,
};
use crate::{Result, manifest::Application, process};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Profile {
    #[cfg(windows)]
    Dev {
        started: Instant,
        limit: Duration,
    },
    Release,
}

pub(crate) struct Compilation {
    pub(crate) binaries: BTreeMap<String, PathBuf>,
    #[cfg(windows)]
    pub(crate) linked_icon: bool,
}

pub(crate) fn compile(
    cargo_manifest: &Path,
    application: &Application,
    resource: Option<&Path>,
    profile: Profile,
) -> Result<Compilation> {
    let cargo = process::tool("cargo")?;
    let metadata_args = [
        OsString::from("metadata"),
        OsString::from("--no-deps"),
        OsString::from("--format-version=1"),
        OsString::from("--locked"),
        OsString::from("--manifest-path"),
        cargo_manifest.as_os_str().to_owned(),
    ];
    let metadata = process::capture(&cargo, &metadata_args, Duration::from_mins(1), &[])?;
    let selected = targets(&metadata, application)?;
    let (start, deadline) = match profile {
        Profile::Release => (Instant::now(), CARGO_BUILD_DEADLINE),
        #[cfg(windows)]
        Profile::Dev { started, limit } => (started, limit),
    };
    let mut result = BTreeMap::<String, PathBuf>::new();
    // Only an omitted override can inherit project-supplied artwork.
    // Build that entry normally first. If it has no icon, only the entry
    // needs a second link. Both passes share the original deadline.
    let implicit = resource.is_some() && application.icon.is_none();
    #[cfg(windows)]
    let mut linked_icon = false;
    for link_icon in [false, true] {
        #[cfg(windows)]
        if link_icon && implicit && crate::windows::has_entry_icon(&result[&application.entry])? {
            break;
        }
        let mut owners = BTreeMap::new();
        let mut args = vec![
            OsString::from(if link_icon { "rustc" } else { "build" }),
            OsString::from("--locked"),
            OsString::from("--message-format=json-render-diagnostics"),
            OsString::from("--manifest-path"),
            cargo_manifest.as_os_str().to_owned(),
        ];
        if profile == Profile::Release {
            args.push("--release".into());
        }
        if let Some(target) = cargo_target(std::env::consts::OS, std::env::consts::ARCH) {
            args.push(format!("--target={target}").into());
        }
        for binary in &application.binaries {
            let entry = binary.bin == application.entry;
            let selected_for_pass = if link_icon {
                entry && resource.is_some()
            } else if entry {
                resource.is_none() || implicit
            } else {
                profile == Profile::Release
            };
            if !selected_for_pass {
                continue;
            }
            owners.insert(binary.bin.clone(), selected[&binary.bin].clone());
            args.extend([
                OsString::from("--package"),
                OsString::from(&binary.package),
                OsString::from("--bin"),
                OsString::from(&binary.bin),
            ]);
        }
        if owners.is_empty() {
            continue;
        }
        if link_icon {
            let mut argument = OsString::from("link-arg=");
            argument.push(resource.ok_or("missing icon resource")?);
            args.extend([OsString::from("--"), OsString::from("-C"), argument]);
        }
        let remaining = deadline
            .checked_sub(start.elapsed())
            .ok_or("application build exceeded its deadline")?;
        let messages = process::capture(&cargo, &args, remaining, &[])?;
        result.extend(artifacts(&messages, &owners)?);
        #[cfg(windows)]
        {
            linked_icon = link_icon;
        }
    }
    Ok(Compilation {
        binaries: result,
        #[cfg(windows)]
        linked_icon,
    })
}
