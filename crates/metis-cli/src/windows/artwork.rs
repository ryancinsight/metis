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
    use_files: impl FnOnce(Option<&Artwork>) -> Result<T>,
) -> Result<T> {
    let Some(relative) = &application.icon else {
        return use_files(None);
    };
    let (ico, resource) = manifest::icon_source(root, relative)?;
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
        use_files(Some(&files))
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
