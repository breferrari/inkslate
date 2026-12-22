use std::fs;
use std::io;
use std::path::Path;

use crate::{Error, Result};

/// Creates `dir` and the folders above it where they are missing, for their
/// owner only where the platform has file modes. A folder that is there keeps
/// its mode.
pub(crate) fn create(dir: &Path) -> Result<()> {
    if dir.as_os_str().is_empty() || dir.is_dir() {
        return Ok(());
    }
    if let Some(above) = dir.parent() {
        create(above)?;
    }
    match private().create(dir) {
        Ok(()) => sync_above(dir),
        // Another writer was first.
        Err(_) if dir.is_dir() => Ok(()),
        Err(e) => Err(Error::io(dir, e)),
    }
}

fn private() -> fs::DirBuilder {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
}

/// Makes the name of `path` in its folder outlast a power cut. A rename or a
/// new entry can otherwise be undone by one, though the file was synced.
pub(crate) fn sync_above(path: &Path) -> Result<()> {
    let above = match path.parent() {
        Some(above) if above.as_os_str().is_empty() => Path::new("."),
        Some(above) => above,
        None => return Ok(()),
    };
    match sync(above) {
        // Some file systems cannot sync a folder.
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::InvalidInput | io::ErrorKind::Unsupported
            ) =>
        {
            Ok(())
        }
        synced => synced.map_err(|e| Error::io(above, e)),
    }
}

#[cfg(unix)]
fn sync(dir: &Path) -> io::Result<()> {
    fs::File::open(dir)?.sync_all()
}

/// Windows cannot open a folder as a file.
#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)]
fn sync(_: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_folders_created() {
        let temp = tempfile::tempdir().unwrap();
        let deep = temp.path().join("a").join("b").join("c");
        create(&deep).unwrap();
        create(&deep).unwrap();
        assert!(deep.is_dir());
        let file = temp.path().join("file");
        fs::write(&file, b"").unwrap();
        assert!(create(&file.join("d")).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn new_data_folder_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("inkslate");
        drop(crate::DataDir::at(&root).lock_devices().unwrap());
        assert_eq!(mode(&root), 0o700);

        let open = temp.path().join("open");
        fs::create_dir(&open).unwrap();
        fs::set_permissions(&open, fs::Permissions::from_mode(0o755)).unwrap();
        let data = crate::DataDir::at(&open);
        data.write_frame(&"desk".parse().unwrap(), b"x").unwrap();
        assert_eq!(mode(&open), 0o755);
    }
}
