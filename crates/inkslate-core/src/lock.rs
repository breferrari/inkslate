use std::fs::{self, File};
use std::io::ErrorKind;
use std::path::Path;

use crate::{Error, Result};

/// A hold on part of the data directory, against every thread and process
/// that asks for the same one. Dropping it lets go.
#[derive(Debug)]
#[must_use = "dropping the lock lets go of it at once"]
pub struct DataLock {
    _file: File,
}

/// Waits for the lock file at `path`, creating it when missing. The file
/// stays: deleting it would let two holders lock two different files.
pub(crate) fn acquire(path: &Path) -> Result<DataLock> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
    }
    let file = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        // Another user's lock file, which can still be locked through a
        // handle that only reads.
        .or_else(|e| match e.kind() {
            ErrorKind::PermissionDenied => File::open(path),
            _ => Err(e),
        })
        .map_err(|e| Error::io(path, e))?;
    file.lock().map_err(|e| Error::io(path, e))?;
    Ok(DataLock { _file: file })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    #[test]
    fn one_holder_at_a_time() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("a.lock");
        let inside = AtomicU32::new(0);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    for _ in 0..20 {
                        let _lock = acquire(&path).unwrap();
                        assert_eq!(inside.fetch_add(1, Ordering::SeqCst), 0);
                        std::thread::yield_now();
                        inside.fetch_sub(1, Ordering::SeqCst);
                    }
                });
            }
        });
    }

    #[cfg(unix)]
    #[test]
    fn another_users_file_locks() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.lock");
        fs::write(&path, b"").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
        assert!(acquire(&path).is_ok());
    }
}
