//! Dimensions and text stored for an embedded image.
//! No pixel data is retained.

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

/// What:
/// Obtain the dimensions of a JPEG,
/// GIF,
/// PNG,
/// BMP or WebP without rendering it.
/// Why:
/// A truncated picture must not suppress the track's textual metadata.
/// In TypeScript,
/// `const { width, height } = readImageHeader(bytes) ?? {}`.
pub(crate) fn dimensions(data: &[u8]) -> (Option<u32>, Option<u32>) {
    let reader = image::ImageReader::new(std::io::Cursor::new(data));
    if let Ok(known) = reader.with_guessed_format()
        && let Ok((width, height)) = known.into_dimensions()
    {
        return (Some(width), Some(height));
    }
    return (None, None);
}

/// Interpret the APIC picture type shared with FLAC and the common APE cover types.
pub(crate) fn kind_name(code: u8) -> &'static str {
    return match code {
        0 => "Other",
        1 => "File icon",
        2 => "Other icon",
        3 => "Front cover",
        4 => "Back cover",
        5 => "Leaflet",
        6 => "Media",
        7 => "Lead artist",
        8 => "Artist",
        9 => "Conductor",
        10 => "Band or orchestra",
        11 => "Composer",
        12 => "Lyricist",
        13 => "Recording location",
        14 => "Recording session",
        15 => "Performance",
        16 => "Screen capture",
        18 => "Illustration",
        19 => "Band or artist logo",
        20 => "Publisher or studio logo",
        _ => "Picture",
    };
}

/// Retain the header facts,
/// never the encoded artwork.
pub(crate) fn add_picture(
    facts: &mut crate::public_types::AudioFileFacts,
    data: &[u8],
    mime: &str,
    role: u8,
) {
    if data.is_empty() || data.len() > crate::reading::VISUAL_BYTES_LIMIT {
        return;
    }
    let (width, height) = dimensions(data);
    let format = if mime.is_empty() {
        image::guess_format(data).ok().map_or_else(
            || return "Unknown format".to_string(),
            |kind| return media_type_name(kind.to_mime_type()),
        )
    } else {
        media_type_name(mime)
    };
    facts.pictures.push(PictureFacts {
        kind: kind_name(role).to_string(),
        format,
        width,
        height,
        bytes: data.len(),
    });
}
