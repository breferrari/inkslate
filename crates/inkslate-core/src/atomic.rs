use std::fs;
use std::io::Write;
use std::path::Path;
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::{Error, Result, folder};

/// Who may read a written file.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Access {
    /// The platform default.
    Default,
    /// The owner only, where the platform has file modes.
    OwnerOnly,
}

const STAGING_SUFFIX: &str = ".tmp";

/// How old a staging file is when no writer can still be filling it.
const ABANDONED: Duration = Duration::from_secs(600);

/// Tells apart the staging files this process has open at once.
static NEXT_STAGING: AtomicU64 = AtomicU64::new(0);

/// Replaces `path` with `bytes` so a reader never sees a partial file, however
/// many writers there are, and so that a power cut after it does not bring the
/// old file back.
pub(crate) fn write(path: &Path, bytes: &[u8], access: Access) -> Result<()> {
    if let Some(parent) = path.parent() {
        folder::create(parent)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    sweep(path, &format!("{}.", name.to_string_lossy()));
    let serial = NEXT_STAGING.fetch_add(1, Ordering::Relaxed);
    name.push(format!(".{}-{serial}{STAGING_SUFFIX}", process::id()));
    let staging = path.with_file_name(name);

    let written = fill(&staging, bytes, access)
        .map_err(|e| Error::io(&staging, e))
        .and_then(|()| fs::rename(&staging, path).map_err(|e| Error::io(path, e)));
    if written.is_err() {
        let _ = fs::remove_file(&staging);
    }
    written.and_then(|()| folder::sync_above(path))
}

/// Deletes the staging files that writers of `path` left when they were
/// killed. They can hold secrets, so they must not pile up.
fn sweep(path: &Path, prefix: &str) {
    let Some(entries) = path.parent().and_then(|dir| fs::read_dir(dir).ok()) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let abandoned = name.starts_with(prefix)
            && name.ends_with(STAGING_SUFFIX)
            && entry
                .metadata()
                .and_then(|meta| meta.modified())
                .is_ok_and(|at| at.elapsed().is_ok_and(|age| age > ABANDONED));
        if abandoned {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn fill(path: &Path, bytes: &[u8], access: Access) -> std::io::Result<()> {
    let mut file = open(path, access)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn open(path: &Path, access: Access) -> std::io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    if access == Access::OwnerOnly {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    #[cfg(not(unix))]
    let _ = access;
    options.open(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_and_cleans_up() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("file.bin");
        write(&path, b"first", Access::Default).unwrap();
        write(&path, b"second", Access::Default).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"second");
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn concurrent_writes_stay_whole() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("file.bin");
        std::thread::scope(|scope| {
            for letter in b'a'..b'i' {
                let path = &path;
                scope.spawn(move || {
                    let bytes = vec![letter; 1000 * usize::from(letter - b'a' + 1)];
                    for _ in 0..20 {
                        // Windows may refuse to replace a file while another
                        // writer is replacing it.
                        let written = write(path, &bytes, Access::Default);
                        assert!(written.is_ok() || cfg!(windows), "{written:?}");
                    }
                });
            }
        });
        let bytes = fs::read(&path).unwrap();
        assert_eq!(bytes.len(), 1000 * usize::from(bytes[0] - b'a' + 1));
        assert!(bytes.iter().all(|byte| *byte == bytes[0]));
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn abandoned_staging_swept() {
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join("a.json.1-0.tmp");
        let fresh = dir.path().join("a.json.1-1.tmp");
        let other = dir.path().join("b.json.1-0.tmp");
        for path in [&old, &fresh, &other] {
            fs::write(path, b"x").unwrap();
        }
        for path in [&old, &other] {
            let file = fs::File::options().write(true).open(path).unwrap();
            file.set_modified(std::time::SystemTime::UNIX_EPOCH)
                .unwrap();
        }
        write(&dir.path().join("a.json"), b"new", Access::Default).unwrap();
        assert!(!old.exists());
        assert!(fresh.exists() && other.exists());
    }

    #[cfg(unix)]
    #[test]
    fn owner_only_mode() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("secret.json");
        write(&path, b"{}", Access::OwnerOnly).unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}
