//! Snapshot the ICO and linker input together. The linker receives the resource
//! only for the declared entry binary. It never runs on an installed file.
use super::database::guid;
use crate::{
    Result,
    manifest::{self, Application},
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub(crate) struct Artwork {
    pub(crate) ico: PathBuf,
    pub(crate) resource: PathBuf,
}

pub(crate) fn with_artwork<T>(
    application: &Application,
    root: &Path,
    use_files: impl FnOnce(&Artwork) -> Result<T>,
) -> Result<T> {
    let (ico, resource) = manifest::icon_source(root, application.icon.as_deref())?;
    let dir = std::env::temp_dir()
        .canonicalize()?
        .join(format!("metis-icon-{}", guid()?));
    fs::create_dir(&dir)?;
    let files = Artwork {
        ico: dir.join("application.ico"),
        resource: dir.join("application.res"),
    };
    let mut created = Vec::new();
    let result = (|| {
        for (path, bytes) in [(&files.ico, ico), (&files.resource, resource)] {
            let mut file = fs::File::create_new(path)?;
            created.push(path);
            file.write_all(&bytes)?;
        }
        use_files(&files)
    })();
    let mut failure = None;
    for path in created {
        if let Err(error) = fs::remove_file(path) {
            failure = Some(error);
        }
    }
    if let Err(error) = fs::remove_dir(dir) {
        failure = Some(error);
    }
    match (result, failure) {
        (Ok(value), None) => Ok(value),
        (Err(error), None) => Err(error),
        (Ok(_), Some(error)) => Err(error.into()),
        (Err(error), Some(cleanup)) => {
            Err(format!("{error}; icon cleanup failed: {cleanup}").into())
        }
    }
}

/// Preserve all application-supplied groups, including non-ordinal names.
/// The count query requests no icon handles and never launches the application.
/// See <https://learn.microsoft.com/windows/win32/api/shellapi/nf-shellapi-extracticonexw>.
pub(crate) fn has_entry_icon(executable: &Path) -> Result<bool> {
    use super::{database::wide, ffi};
    use std::{io, ptr};

    let name = wide(executable.as_os_str())?;
    // SAFETY: name is a live, terminated UTF-16 path. Index -1 with both
    // arrays absent returns the number of RT_GROUP_ICON resources in the EXE.
    match unsafe { ffi::ExtractIconExW(name.as_ptr(), -1, ptr::null_mut(), ptr::null_mut(), 0) } {
        u32::MAX => Err(io::Error::last_os_error().into()),
        count => Ok(count != 0),
    }
}
