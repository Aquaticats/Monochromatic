//! What a file tells about each picture,
//! kept as text and never kept as picture data.

/// Import the standard visual kind enum.
use symphonia::core::meta::StandardVisualKey;
/// Import the visual description symphonia reads from the metadata.
use symphonia::core::meta::Visual;

/// What a picture says about itself:
/// its kind,
/// format,
/// pixels and byte count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PictureFacts {
    /// Plain English kind,
    /// such as Front cover.
    pub(crate) kind: String,
    /// Plain English format,
    /// such as JPEG.
    pub(crate) format: String,
    /// Width in pixels when the file tells it.
    pub(crate) width: Option<u32>,
    /// Height in pixels when the file tells it.
    pub(crate) height: Option<u32>,
    /// Size of the encoded picture data in bytes.
    pub(crate) bytes: usize,
}

/// Records every picture's text facts and drops its data at once.
pub(crate) fn collect_pictures(
    visuals: &[Visual],
    pictures: &mut Vec<PictureFacts>,
) {
    for visual in visuals {
        let kind = visual
            .usage
            .map(visual_usage_name)
            .unwrap_or("Picture")
            .to_string();
        let format = visual
            .media_type
            .as_deref()
            .map(media_type_name)
            .unwrap_or_else(|| {
                return "Unknown format".to_string();
            });
        let (width, height) = match visual.dimensions {
            Some(size) => (Some(size.width), Some(size.height)),
            None => (None, None),
        };
        pictures.push(PictureFacts {
            kind,
            format,
            width,
            height,
            bytes: visual.data.len(),
        });
    }
}

/// Names a visual kind in plain English;
/// unknown kinds stay Picture.
pub(crate) fn visual_usage_name(usage: StandardVisualKey) -> &'static str {
    return match usage {
        StandardVisualKey::FileIcon => "File icon",
        StandardVisualKey::OtherIcon => "Other icon",
        StandardVisualKey::FrontCover => "Front cover",
        StandardVisualKey::BackCover => "Back cover",
        StandardVisualKey::Leaflet => "Leaflet",
        StandardVisualKey::Media => "Media",
        StandardVisualKey::LeadArtistPerformerSoloist => "Lead artist",
        StandardVisualKey::ArtistPerformer => "Artist",
        StandardVisualKey::Conductor => "Conductor",
        StandardVisualKey::BandOrchestra => "Band or orchestra",
        StandardVisualKey::Composer => "Composer",
        StandardVisualKey::Lyricist => "Lyricist",
        StandardVisualKey::RecordingLocation => "Recording location",
        StandardVisualKey::RecordingSession => "Recording session",
        StandardVisualKey::Performance => "Performance",
        StandardVisualKey::ScreenCapture => "Screen capture",
        StandardVisualKey::Illustration => "Illustration",
        StandardVisualKey::BandArtistLogo => "Band or artist logo",
        StandardVisualKey::PublisherStudioLogo => "Publisher or studio logo",
        StandardVisualKey::Other => "Other",
        _ => "Picture",
    };
}

/// Names a picture's media type in plain English.
pub(crate) fn media_type_name(media_type: &str) -> String {
    let lowered = media_type.to_ascii_lowercase();
    if lowered.contains("jpeg") || lowered.contains("jpg") {
        return "JPEG".to_string();
    }
    if lowered.contains("png") {
        return "PNG".to_string();
    }
    if lowered.contains("gif") {
        return "GIF".to_string();
    }
    if lowered.contains("webp") {
        return "WebP".to_string();
    }
    if lowered.contains("bmp") {
        return "BMP".to_string();
    }
    if lowered.contains("tiff") {
        return "TIFF".to_string();
    }
    return media_type.to_string();
}
