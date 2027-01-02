use super::storage_error;
use metis_core::error::{ErrorCode, Result};
#[cfg(unix)]
use std::fs;
use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

pub(super) fn open_snapshot_file(path: &Path) -> Result<File> {
    let mut options = OpenOptions::new();
    options.create(true).truncate(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options
        .open(path)
        .map_err(|_| storage_error(ErrorCode::IoError))?;
    restrict_file(&file)?;
    Ok(file)
}

pub(super) fn write_snapshot_with(
    path: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> Result<()> {
    let mut file = open_snapshot_file(path)?;
    write(&mut file).map_err(|_| storage_error(ErrorCode::IoError))?;
    file.sync_all()
        .map_err(|_| storage_error(ErrorCode::IoError))
}

#[cfg(unix)]
pub(super) fn restrict_directory(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = fs::metadata(path)
        .map_err(|_| storage_error(ErrorCode::IoError))?
        .permissions();
    permissions.set_mode(0o700);
    fs::set_permissions(path, permissions).map_err(|_| storage_error(ErrorCode::IoError))
}

#[cfg(not(unix))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "share the fallible Unix permission API at the platform boundary"
)]
pub(super) const fn restrict_directory(_path: &Path) -> Result<()> {
    Ok(())
}

#[cfg(unix)]
pub(super) fn restrict_file(file: &File) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = file
        .metadata()
        .map_err(|_| storage_error(ErrorCode::IoError))?
        .permissions();
    permissions.set_mode(0o600);
    file.set_permissions(permissions)
        .map_err(|_| storage_error(ErrorCode::IoError))
}

#[cfg(not(unix))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "share the fallible Unix permission API at the platform boundary"
)]
pub(super) const fn restrict_file(_file: &File) -> Result<()> {
    Ok(())
}
