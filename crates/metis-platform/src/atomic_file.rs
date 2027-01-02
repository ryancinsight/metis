//! Whole-file replacement that never leaves a partial file behind.

use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_STAGING: AtomicU64 = AtomicU64::new(0);
const MAX_STAGING_ATTEMPTS: usize = 1024;

/// Replaces `path` with `bytes`, creating its parent directory if needed.
///
/// The bytes go to a unique sibling created with `create_new(true)`, flushed,
/// and renamed over `path`, so concurrent writers never unlink or rename each
/// other's staging files and a crash leaves either the old contents or the new
/// ones. On Unix the parent directory is synchronized after the rename.
pub(crate) fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?;
    let parent = path.parent();
    if let Some(dir) = parent
        && !dir.as_os_str().is_empty()
    {
        fs::create_dir_all(dir)?;
    }
    let (staging, mut staged) = open_staging(path, name)?;
    let written = staged.write_all(bytes).and_then(|()| staged.sync_all());
    drop(staged);
    if let Err(error) = written.and_then(|()| fs::rename(&staging, path)) {
        let _ = fs::remove_file(&staging);
        return Err(error);
    }
    sync_parent(parent)
}

fn staging_path(path: &Path, name: &OsStr, pid: u32, sequence: u64) -> PathBuf {
    let mut staging_name = OsString::from(name);
    staging_name.push(format!(".{pid}.{sequence}.saving"));
    path.with_file_name(staging_name)
}

fn open_staging(path: &Path, name: &OsStr) -> io::Result<(PathBuf, File)> {
    let pid = std::process::id();
    for _ in 0..MAX_STAGING_ATTEMPTS {
        let sequence = NEXT_STAGING.fetch_add(1, Ordering::Relaxed);
        let candidate = staging_path(path, name, pid, sequence);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => return Ok((candidate, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not allocate a unique staging file name",
    ))
}

#[cfg(unix)]
fn sync_parent(parent: Option<&Path>) -> io::Result<()> {
    let dir = match parent {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    };
    let handle = File::open(dir)?;
    match handle.sync_all() {
        Ok(()) => Ok(()),
        // Virtual or remote filesystems may reject fsync on directory handles.
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::InvalidInput | io::ErrorKind::Unsupported
            ) =>
        {
            Ok(())
        }
        Err(error) => Err(error),
    }
}

#[cfg(not(unix))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "match the Unix fallible parent-directory sync signature"
)]
const fn sync_parent(_parent: Option<&Path>) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{NEXT_STAGING, replace, staging_path};
    use std::ffi::OsStr;
    use std::fs;
    use std::io;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    const PAYLOAD_LEN: usize = 4096;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            static COUNTER: AtomicUsize = AtomicUsize::new(0);
            loop {
                let id = COUNTER.fetch_add(1, Ordering::Relaxed);
                let path = std::env::temp_dir()
                    .join(format!("metis-atomic-{label}-{}-{id}", std::process::id()));
                match fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(error) => panic!("create temp dir: {error}"),
                }
            }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn valid_payload(bytes: &[u8]) -> bool {
        bytes.len() == PAYLOAD_LEN && bytes.iter().all(|byte| *byte == bytes[0])
    }

    #[test]
    fn concurrent_replace_never_corrupts_or_leaks_staging() {
        let dir = TempDir::new("stress");
        let target = dir.0.join("state.bin");
        let done = AtomicBool::new(false);

        std::thread::scope(|scope| {
            let reader = scope.spawn(|| {
                let mut observed = 0_usize;
                while !done.load(Ordering::Relaxed) {
                    match fs::read(&target) {
                        Ok(bytes) => {
                            assert!(
                                valid_payload(&bytes),
                                "observed partial or corrupted target ({} bytes)",
                                bytes.len()
                            );
                            observed += 1;
                        }
                        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                        Err(error) => panic!("read target: {error}"),
                    }
                }
                observed
            });

            let writers: Vec<_> = (1_u8..=8)
                .map(|writer| {
                    let target = &target;
                    scope.spawn(move || {
                        for step in 0_u8..25 {
                            let fill = writer.wrapping_mul(17).wrapping_add(step);
                            let payload = [fill; PAYLOAD_LEN];
                            replace(target, &payload).expect("atomic replace");
                        }
                    })
                })
                .collect();
            for handle in writers {
                handle.join().expect("writer finished");
            }
            done.store(true, Ordering::Relaxed);
            let _ = reader.join().expect("reader finished");
        });

        let final_bytes = fs::read(&target).expect("final read");
        assert!(valid_payload(&final_bytes));
        let entries: Vec<_> = fs::read_dir(&dir.0)
            .expect("read dir")
            .map(|entry| entry.expect("dir entry").file_name())
            .collect();
        assert_eq!(entries, vec![OsStr::new("state.bin").to_os_string()]);
    }

    #[test]
    fn failed_replace_removes_only_its_own_staging_file() {
        let dir = TempDir::new("fail");
        let target = dir.0.join("target");
        fs::create_dir(&target).expect("directory blocks rename");
        let name = OsStr::new("target");
        let colliding = staging_path(
            &target,
            name,
            std::process::id(),
            NEXT_STAGING.load(Ordering::Relaxed),
        );
        let legacy = dir.0.join("target.saving");
        fs::write(&colliding, b"foreign-collision").expect("seed colliding staging");
        fs::write(&legacy, b"foreign-legacy").expect("seed legacy staging");

        let error =
            replace(&target, b"new-content").expect_err("renaming onto a directory must fail");
        assert!(
            matches!(
                error.kind(),
                io::ErrorKind::IsADirectory
                    | io::ErrorKind::PermissionDenied
                    | io::ErrorKind::AlreadyExists
            ),
            "unexpected rename error kind: {:?}",
            error.kind()
        );
        assert_eq!(
            fs::read(&colliding).expect("colliding intact"),
            b"foreign-collision"
        );
        assert_eq!(fs::read(&legacy).expect("legacy intact"), b"foreign-legacy");

        let mut remaining: Vec<_> = fs::read_dir(&dir.0)
            .expect("read dir")
            .map(|entry| entry.expect("dir entry").file_name())
            .collect();
        remaining.sort();
        let mut expected = vec![
            OsStr::new("target").to_os_string(),
            colliding
                .file_name()
                .expect("colliding name")
                .to_os_string(),
            OsStr::new("target.saving").to_os_string(),
        ];
        expected.sort();
        assert_eq!(remaining, expected);
    }
}
