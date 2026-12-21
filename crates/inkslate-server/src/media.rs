use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use inkslate_core::DataDir;
use inkslate_render::Picture;

use crate::{Error, Result};

/// The largest image file the host accepts.
pub const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;

/// Where a caller's image comes from.
#[derive(Clone, PartialEq, Eq)]
pub enum ImageSource {
    /// A file inside the host's media directory, as a relative path.
    MediaFile(String),
    /// The file's bytes.
    Inline(Vec<u8>),
}

impl fmt::Debug for ImageSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MediaFile(path) => write!(f, "MediaFile({path:?})"),
            Self::Inline(bytes) => write!(f, "Inline({} bytes)", bytes.len()),
        }
    }
}

impl ImageSource {
    /// Image bytes from standard base64.
    ///
    /// # Errors
    ///
    /// [`Error::Image`] when the text is not base64 or decodes to more than
    /// [`MAX_IMAGE_BYTES`].
    pub fn from_base64(text: &str) -> Result<Self> {
        if text.len() / 4 * 3 > MAX_IMAGE_BYTES + 2 {
            return Err(too_large());
        }
        let bytes = STANDARD
            .decode(text.trim())
            .map_err(|e| Error::Image(format!("not valid base64: {e}")))?;
        Ok(Self::Inline(bytes))
    }

    /// Reads and decodes the image.
    pub(crate) fn load(&self, data: &DataDir) -> Result<Picture> {
        let read;
        let bytes = match self {
            Self::Inline(bytes) => bytes,
            Self::MediaFile(relative) => {
                read = read_media(&data.media_dir(), relative)?;
                &read
            }
        };
        if bytes.len() > MAX_IMAGE_BYTES {
            return Err(too_large());
        }
        Ok(Picture::decode(bytes)?)
    }
}

fn too_large() -> Error {
    Error::Image(format!(
        "larger than {} MB",
        MAX_IMAGE_BYTES / (1024 * 1024)
    ))
}

fn read_media(root: &Path, relative: &str) -> Result<Vec<u8>> {
    let file = media_file(root, relative)?;
    let unreadable = |e: std::io::Error| Error::Image(format!("cannot read {relative}: {e}"));
    let length = fs::metadata(&file).map_err(unreadable)?.len();
    if length > MAX_IMAGE_BYTES as u64 {
        return Err(too_large());
    }
    fs::read(&file).map_err(unreadable)
}

/// The real path of `relative` under `root`, refused if it leaves `root` by
/// any route, a symlink included.
fn media_file(root: &Path, relative: &str) -> Result<PathBuf> {
    let outside = || Error::Image(format!("{relative} is not inside the media directory"));

    let path = Path::new(relative);
    let plain = path
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    if !plain || relative.is_empty() {
        return Err(outside());
    }
    let root = root.canonicalize().map_err(|_| {
        Error::Image(format!(
            "the media directory {} does not exist",
            root.display()
        ))
    })?;
    let file = root
        .join(path)
        .canonicalize()
        .map_err(|_| Error::Image(format!("no image at {relative} in the media directory")))?;
    if file.starts_with(&root) {
        Ok(file)
    } else {
        Err(outside())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn media_root() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("media");
        fs::create_dir_all(root.join("covers")).unwrap();
        fs::write(root.join("covers").join("a.png"), b"x").unwrap();
        fs::write(dir.path().join("secret.txt"), b"s").unwrap();
        (dir, root)
    }

    #[test]
    fn file_inside_is_found() {
        let (_dir, root) = media_root();
        let file = media_file(&root, "covers/a.png").unwrap();
        assert!(file.ends_with("a.png"));
    }

    #[test]
    fn escapes_are_refused() {
        let (dir, root) = media_root();
        let absolute = dir.path().join("secret.txt");
        let escapes = [
            "../secret.txt",
            "covers/../../secret.txt",
            "./covers/a.png",
            "",
            "/etc/passwd",
            "C:\\Windows\\win.ini",
            absolute.to_str().unwrap(),
        ];
        for path in escapes {
            assert!(
                matches!(media_file(&root, path), Err(Error::Image(_))),
                "{path}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn symlink_out_is_refused() {
        let (dir, root) = media_root();
        std::os::unix::fs::symlink(dir.path().join("secret.txt"), root.join("link.png")).unwrap();
        assert!(matches!(
            media_file(&root, "link.png"),
            Err(Error::Image(_))
        ));
    }

    #[test]
    fn missing_file_and_root() {
        let (dir, root) = media_root();
        assert!(media_file(&root, "nope.png").is_err());
        assert!(media_file(&dir.path().join("absent"), "a.png").is_err());
    }

    #[test]
    fn base64_limits() {
        assert_eq!(
            ImageSource::from_base64("aGk=").unwrap(),
            ImageSource::Inline(b"hi".to_vec())
        );
        assert!(ImageSource::from_base64("not base64!").is_err());
        let huge = "A".repeat((MAX_IMAGE_BYTES + 3) / 3 * 4 + 8);
        assert!(ImageSource::from_base64(&huge).is_err());
    }

    #[test]
    fn debug_hides_bytes() {
        let shown = format!("{:?}", ImageSource::Inline(vec![7; 2048]));
        assert_eq!(shown, "Inline(2048 bytes)");
    }
}
