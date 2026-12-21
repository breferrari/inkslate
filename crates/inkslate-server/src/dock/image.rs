use inkslate_render::{Dither, Fit, Mode, Output, Presentation};
use serde::Deserialize;

use crate::{Error, ImageSource, Result};

/// An image to show, and how.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "ImageFields")]
pub struct ImageRequest {
    /// Where the image comes from.
    pub source: ImageSource,
    /// How it fills its area.
    pub fit: Fit,
    /// How the frame is dressed.
    pub presentation: Presentation,
    /// A short name, drawn when captioned.
    pub title: Option<String>,
    /// A one-line credit, drawn when captioned.
    pub caption: Option<String>,
    /// Whether to draw the payload-age stamp.
    pub show_stamp: bool,
    /// The gray depth and dithering of the frame.
    pub output: Output,
}

/// An image request as callers write it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ImageFields {
    file_path: Option<String>,
    image_base64: Option<String>,
    media_type: Option<String>,
    #[serde(default)]
    fit: Fit,
    #[serde(default)]
    presentation: Presentation,
    title: Option<String>,
    caption: Option<String>,
    #[serde(default)]
    show_stamp: bool,
    #[serde(default)]
    mode: Mode,
    #[serde(default)]
    dither: Dither,
}

/// The kinds of image a caller may send inline.
pub(crate) const MEDIA_TYPES: [&str; 4] = ["image/png", "image/jpeg", "image/bmp", "image/webp"];

impl TryFrom<ImageFields> for ImageRequest {
    type Error = Error;

    fn try_from(fields: ImageFields) -> Result<Self> {
        let source = match (fields.file_path, fields.image_base64) {
            (Some(path), None) => ImageSource::MediaFile(path),
            (None, Some(text)) => {
                let known = fields
                    .media_type
                    .as_deref()
                    .is_some_and(|media_type| MEDIA_TYPES.contains(&media_type));
                if !known {
                    return Err(Error::Image(format!(
                        "image_base64 needs media_type, one of {}",
                        MEDIA_TYPES.join(", ")
                    )));
                }
                ImageSource::from_base64(&text)?
            }
            _ => {
                return Err(Error::Image(
                    "give exactly one of file_path or image_base64".into(),
                ));
            }
        };
        Ok(Self {
            source,
            fit: fields.fit,
            presentation: fields.presentation,
            title: fields.title,
            caption: fields.caption,
            show_stamp: fields.show_stamp,
            output: Output {
                mode: fields.mode,
                dither: fields.dither,
            },
        })
    }
}
