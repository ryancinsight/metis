//! One compiler-produced inventory feeds portable directories and installers.
use crate::{
    Result,
    manifest::{self, Application, PAYLOAD_LIMIT},
};
#[cfg(test)]
use artifacts::{artifacts, targets};
use serde::Serialize;
use signing::Signer;
#[cfg(test)]
use std::collections::BTreeMap;
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

pub(crate) mod artifacts;
pub(crate) mod compiler;
#[cfg(any(not(windows), test))]
mod install;
pub(crate) mod offline;
mod platform;
pub(crate) mod signing;
pub(crate) mod web;

#[cfg(any(not(windows), test))]
pub(crate) use platform::{desktop_icon, desktop_word};

// A cold RITK workspace can exceed five minutes on a hosted Windows runner;
// fifteen minutes leaves the packaging workflow's remaining budget for MSI
// authoring and inventory verification while keeping compiler ownership finite.
const CARGO_BUILD_DEADLINE: Duration = Duration::from_mins(15);

#[derive(Clone, Copy)]
pub(crate) enum OutputKind {
    Portable,
    Installer,
}

#[derive(Serialize)]
struct Inventory<'a> {
    schema: u32,
    application: &'a Application,
    entry: String,
    files: Vec<FileRecord>,
    installer: Option<InstallerRecord>,
    platform_package: Option<platform::PlatformPackageRecord>,
}

#[derive(Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FileRecord {
    pub(crate) destination: String,
    pub(crate) bytes: u64,
    pub(crate) sha256: String,
}
#[derive(Serialize)]
struct InstallerRecord {
    file: String,
    product_code: String,
    sha256: String,
}

struct StagedPayload {
    files: Vec<FileRecord>,
    entries: Vec<(PathBuf, String)>,
}

pub(crate) fn application(
    application: &Application,
    root: &Path,
    output: &Path,
    kind: OutputKind,
    signer: Option<&Signer>,
) -> Result<()> {
    if matches!(kind, OutputKind::Installer) && !supports_host_package() {
        return Err("package requires an x86-64 Windows, macOS or Linux host".into());
    }
    #[cfg(windows)]
    return crate::windows::with_artwork(application, root, |art| {
        stage(
            application,
            root,
            output,
            kind,
            signer,
            Some(&art.resource),
            &art.ico,
        )
    });
    #[cfg(not(windows))]
    stage(application, root, output, kind, signer, None)
}

fn stage(
    application: &Application,
    root: &Path,
    output: &Path,
    kind: OutputKind,
    signer: Option<&Signer>,
    resource: Option<&Path>,
    #[cfg(windows)] icon: &Path,
) -> Result<()> {
    let cargo_manifest = manifest::source(root, &application.cargo_manifest)?;
    let output = absolute_output(output)?;
    if output.try_exists()? {
        return Err("output already exists; choose a new output directory".into());
    }
    let mut resources = Vec::new();
    for resource in &application.resources {
        let source = manifest::source(root, &resource.source)?;
        manifest::validate_resource_file(&source)?;
        resources.push((source, resource.destination.clone()));
    }
    #[cfg(target_os = "linux")]
    if matches!(kind, OutputKind::Installer) {
        platform::check_linux_paths(application)?;
    }
    let compilation = compiler::compile(
        &cargo_manifest,
        application,
        resource,
        compiler::Profile::Release,
    )?;
    let entry = format!("{}{}", application.entry, std::env::consts::EXE_SUFFIX);
    let artifacts = compilation.binaries;
    let executable_count = artifacts.len();
    let payload = artifacts
        .into_iter()
        .map(|(name, path)| (path, format!("{name}{}", std::env::consts::EXE_SUFFIX)))
        .chain(resources)
        .collect::<Vec<_>>();
    validate_payload(&payload)?;
    // Create-new ownership is the rollback boundary: no pre-existing output is
    // overwritten or recursively erased, including on partial build failure.
    fs::create_dir(&output)?;
    let portable = output.join("app");
    fs::create_dir(&portable)?;
    let mut staged = stage_payload(&payload, &portable)?;
    if let Some(signer) = signer {
        // The first N rows come only from Cargo's verified binary inventory.
        // Resource names, including those ending in .exe, confer no authority.
        for ((path, _), record) in staged
            .entries
            .iter()
            .zip(&mut staged.files)
            .take(executable_count)
        {
            signer.sign_and_verify(path)?;
            record.bytes = fs::metadata(path)?.len();
            record.sha256 = digest_file(path)?;
        }
        validate_payload(&staged.entries)?;
    }
    #[cfg(windows)]
    let installer = installer(
        kind,
        application,
        &output,
        &entry,
        compilation.linked_icon.then_some(icon),
        &staged,
        signer,
    )?;
    #[cfg(not(windows))]
    let installer = installer(kind);
    #[cfg(windows)]
    let platform_package = platform_package(kind);
    #[cfg(not(windows))]
    let platform_package = platform_package(kind, application, &output, &entry, &staged.entries)?;
    let inventory = Inventory {
        schema: 1,
        application,
        entry,
        files: staged.files,
        installer,
        platform_package,
    };
    let mut report = fs::File::options()
        .write(true)
        .create_new(true)
        .open(output.join("inventory.json"))?;
    serde_json::to_writer_pretty(&mut report, &inventory)?;
    report.write_all(b"\n")?;
    report.sync_all()?;
    println!("{}", output.join("inventory.json").display());
    Ok(())
}

#[cfg(not(windows))]
pub(crate) fn install(archive: &Path, prefix: &Path) -> Result<()> {
    install::run(archive, prefix)
}

#[cfg(windows)]
pub(crate) fn install(_archive: &Path, _prefix: &Path) -> Result<()> {
    Err("Linux package installation requires a Linux host".into())
}

#[cfg(not(windows))]
pub(crate) fn uninstall(application_id: &str, prefix: &Path) -> Result<()> {
    install::uninstall(application_id, prefix)
}

#[cfg(windows)]
pub(crate) fn uninstall(_application_id: &str, _prefix: &Path) -> Result<()> {
    Err("Linux package removal requires a Linux host".into())
}

fn supports_host_package() -> bool {
    cfg!(all(windows, target_arch = "x86_64"))
        || cfg!(target_os = "macos")
        || cfg!(target_os = "linux")
}

fn stage_payload(payload: &[(PathBuf, String)], portable: &Path) -> Result<StagedPayload> {
    let mut files = Vec::new();
    let mut staged = Vec::new();
    let mut written = 0_u64;
    for (path, destination) in payload {
        let target = portable.join(destination);
        fs::create_dir_all(target.parent().ok_or("payload destination has no parent")?)?;
        files.push(copy(path, &target, destination.clone(), &mut written)?);
        staged.push((target, destination.clone()));
    }
    Ok(StagedPayload {
        files,
        entries: staged,
    })
}

#[cfg(windows)]
fn installer(
    kind: OutputKind,
    application: &Application,
    output: &Path,
    entry: &str,
    icon: Option<&Path>,
    staged: &StagedPayload,
    signer: Option<&Signer>,
) -> Result<Option<InstallerRecord>> {
    if matches!(kind, OutputKind::Portable) {
        return Ok(None);
    }
    let file = format!("{}.msi", application.id);
    let path = output.join(&file);
    let spec = crate::windows::InstallerSpec {
        id: &application.id,
        name: &application.name,
        version: &application.version,
        manufacturer: &application.manufacturer,
        upgrade_code: &application.upgrade_code,
        entry,
        arguments: &application.arguments,
        url_schemes: &application.url_schemes,
        file_associations: &application.file_associations,
        files: &staged.entries,
        icon,
    };
    let product_code = crate::windows::build(&spec, &path)?;
    if let Some(signer) = signer {
        signer.sign_and_verify(&path)?;
    }
    let (stored_code, stored_files) = crate::windows::inspect(&path)?;
    if stored_code != product_code || stored_files.len() != staged.files.len() {
        return Err("installer inventory does not match staged application".into());
    }
    Ok(Some(InstallerRecord {
        file,
        product_code,
        sha256: digest_file(&path)?,
    }))
}

#[cfg(not(windows))]
fn installer(_kind: OutputKind) -> Option<InstallerRecord> {
    None
}

#[cfg(windows)]
fn platform_package(_kind: OutputKind) -> Option<platform::PlatformPackageRecord> {
    None
}

#[cfg(not(windows))]
fn platform_package(
    kind: OutputKind,
    application: &Application,
    output: &Path,
    entry: &str,
    staged: &[(PathBuf, String)],
) -> Result<Option<platform::PlatformPackageRecord>> {
    if matches!(kind, OutputKind::Portable) {
        return Ok(None);
    }
    Ok(Some(platform::build(application, output, entry, staged)?))
}

fn validate_payload(payload: &[(PathBuf, String)]) -> Result<()> {
    let mut total = 0_u64;
    for (path, _) in payload {
        let meta = fs::symlink_metadata(path)?;
        if !meta.is_file() || manifest::linked(&meta) {
            return Err("artifact is not a regular, unlinked file".into());
        }
        total = total
            .checked_add(meta.len())
            .ok_or("payload size overflow")?;
        if total > PAYLOAD_LIMIT {
            return Err("application payload exceeds the 1 GiB budget".into());
        }
    }
    Ok(())
}

pub(crate) fn cargo_target(os: &str, architecture: &str) -> Option<&'static str> {
    (os == "windows" && architecture == "x86_64").then_some("x86_64-pc-windows-msvc")
}

pub(crate) fn absolute_output(path: &Path) -> Result<PathBuf> {
    let name = path.file_name().ok_or("output requires a directory name")?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    // Preserve parent components until link checks finish: normalizing `..`
    // first could erase the very junction that must be rejected.
    let parent = std::env::current_dir()?.join(parent);
    let mut cursor = parent.as_path();
    loop {
        if manifest::linked(&fs::symlink_metadata(cursor)?) {
            return Err("linked output parent is not admitted".into());
        }
        let Some(next) = cursor.parent() else {
            break;
        };
        cursor = next;
    }
    Ok(parent.canonicalize()?.join(name))
}

pub(super) fn copy(
    source: &Path,
    target: &Path,
    destination: String,
    total: &mut u64,
) -> Result<FileRecord> {
    let mut source = fs::File::open(source)?;
    let expected = source.metadata()?.len();
    let mut output = fs::File::options()
        .create_new(true)
        .write(true)
        .open(target)?;
    let mut hash = moirai_crypto::Sha256::new();
    let mut buffer = [0; 16 * 1024];
    let mut bytes = 0_u64;
    loop {
        let count = source.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        bytes = bytes
            .checked_add(count as u64)
            .ok_or("file size overflow")?;
        *total = total
            .checked_add(count as u64)
            .ok_or("payload size overflow")?;
        if bytes > expected || *total > PAYLOAD_LIMIT {
            return Err("payload grew beyond its validated budget".into());
        }
        output.write_all(&buffer[..count])?;
        hash.update(&buffer[..count]);
    }
    if bytes != expected {
        return Err("payload changed size during staging".into());
    }
    output.set_permissions(source.metadata()?.permissions())?;
    output.sync_all()?;
    Ok(FileRecord {
        destination,
        bytes,
        sha256: hex(&hash.finalize()),
    })
}

pub(crate) fn digest_file(path: &Path) -> Result<String> {
    let mut source = fs::File::open(path)?;
    let mut hash = moirai_crypto::Sha256::new();
    let mut buffer = [0; 16 * 1024];
    loop {
        let count = source.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hash.update(&buffer[..count]);
    }
    Ok(hex(&hash.finalize()))
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(output, "{byte:02x}").expect("invariant: String formatting cannot fail");
    }
    output
}

#[cfg(test)]
mod tests;
