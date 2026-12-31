//! What:
//!     The text facts of one embedded picture:
//!     its kind,
//!     its format,
//!     its pixel dimensions and its encoded byte size.
//!     No pixel data is retained here.
//! Why:
//!     File details shows a short line with the cover kind,
//!     its format and its size
//!     without decoding or drawing the image.
//!     Every container reader describes its artwork as this same record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type PictureFacts = {
//!   kind: string;
//!   format: string;
//!   width?: number;
//!   height?: number;
//!   bytes: number;
//! };
//! ```

/// What:
///     `PictureFacts` is one embedded picture described by text and numbers.
///     Its siblings are the raw picture bytes in the container,
///     which are never kept after the size and dimensions are read.
///     `#[derive(Clone, Debug, PartialEq, Eq)]` generates copying,
///     test printing and exact comparison for tests.
/// Why:
///     The dialog needs a short description of each picture.
///     A record with owned text and plain numbers can be cloned and passed between threads,
///     while raw artwork bytes would waste memory the dialog never draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PictureFacts = {
///   kind: string;
///   format: string;
///   width: number | undefined;
///   height: number | undefined;
///   bytes: number;
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PictureFacts {
    /// What:
    ///     `kind: String` is the picture's plain English kind,
    ///     such as Front cover or Leaflet.
    ///     `String` is an owned growable UTF-8 buffer;
    ///     its sibling `&str` is a borrowed view tied to the bytes it points into.
    /// Why:
    ///     The display needs the kind word after the tag parser's temporary buffers are gone,
    ///     and different formats name the same role through different numeric codes.
    pub(crate) kind: String,
    /// What:
    ///     `format: String` is the picture's plain English format,
    ///     such as JPEG or PNG.
    /// Why:
    ///     The format is derived from the MIME type or from the image header.
    ///     The record owns the text because the source string belongs to a tag buffer.
    pub(crate) format: String,
    /// What:
    ///     `width: Option<u32>` is the picture's width in pixels when the file tells it.
    ///     `Option<T>` is Rust's `T | undefined`.
    ///     `Some` holds a value and `None` holds nothing.
    ///     Its sibling `Result<T, E>` carries an error instead of absence.
    ///     `u32` is an unsigned 32-bit integer;
    ///     its siblings `u64` and `usize` are wider or platform-sized,
    ///     while image headers store dimensions as 32-bit fields.
    /// Why:
    ///     A truncated or unrecognized image has no readable dimensions,
    ///     and the row still shows its kind and size rather than dropping the picture entirely.
    pub(crate) width: Option<u32>,
    /// What:
    ///     `height: Option<u32>` is the picture's height in pixels when the file tells it.
    /// Why:
    ///     The height shares the width's absence rule and 32-bit field width,
    ///     and the row prints both dimensions together when both are present.
    pub(crate) height: Option<u32>,
    /// What:
    ///     `bytes: usize` is the encoded picture data's size in bytes.
    ///     `usize` is the machine's unsigned memory-sized integer.
    ///     Its siblings `u32` and `u64` are fixed-width,
    ///     and `usize` matches the slice length the reader measured.
    /// Why:
    ///     The dialog shows the encoded size,
    ///     so the record stores the length of the byte slice it was given without keeping the slice.
    pub(crate) bytes: usize,
}

/// What:
///     `media_type_name` names a picture's media type in plain English.
///     `media_type: &str` is borrowed media-type or format text;
///     its sibling `String` owns a copy.
///     The returned `String` is owned because both branches build or copy text for the record.
/// Why:
///     Different containers spell the same image type differently,
///     such as `image/jpeg` and `JPG` or `image/png` and `PNG`.
///     Matching a few substrings normalizes them so the dialog shows one spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mediaTypeName(mediaType: string): string {
///   const lowered = mediaType.toLowerCase();
///   if (lowered.includes('jpeg') || lowered.includes('jpg')) return 'JPEG';
///   // ... PNG, GIF, WebP, BMP, TIFF
///   return mediaType;
/// }
/// ```
pub(crate) fn media_type_name(media_type: &str) -> String {
    // Lowercase a temporary owned copy so the substring checks ignore case.
    let lowered = media_type.to_ascii_lowercase();
    // Both JPEG spellings come from MIME types and short format names.
    if lowered.contains("jpeg") || lowered.contains("jpg") {
        return "JPEG".to_string();
    }
    // PNG media types contain the format name.
    if lowered.contains("png") {
        return "PNG".to_string();
    }
    // GIF media types contain the format name.
    if lowered.contains("gif") {
        return "GIF".to_string();
    }
    // WebP media types contain the format name.
    if lowered.contains("webp") {
        return "WebP".to_string();
    }
    // BMP media types contain the format name.
    if lowered.contains("bmp") {
        return "BMP".to_string();
    }
    // TIFF media types contain the format name.
    if lowered.contains("tiff") {
        return "TIFF".to_string();
    }
    // An unknown media type is shown as given after copying it into owned text.
    return media_type.to_string();
}

/// What:
///     `dimensions` obtains the pixel width and height of a JPEG,
///     GIF,
///     PNG,
///     BMP or WebP image without rendering it.
///     `data: &[u8]` is a borrowed slice of encoded picture bytes;
///     its siblings `Vec<u8>` and `[u8; N]` own or fix the length.
///     It returns a pair of `Option<u32>` values:
///     `Some` with the pixel count when the header is readable,
///     and `None` in each slot when it is not.
/// Why:
///     A truncated or hostile picture must not suppress the track's textual metadata,
///     and File details shows only the size of an image it cannot measure.
///     Reading the header through the `image` crate's reader does not decode or keep pixels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dimensions(data: Uint8Array): [number | undefined, number | undefined] {
///   try {
///     const reader = ImageReader.fromBuffer(data).withGuessedFormat();
///     const { width, height } = reader.intoDimensions();
///     return [width, height];
///   } catch {
///     return [undefined, undefined];
///   }
/// }
/// ```
pub(crate) fn dimensions(data: &[u8]) -> (Option<u32>, Option<u32>) {
    // Build a reader over an in-memory cursor; the cursor borrows the picture bytes without copying them.
    let reader = image::ImageReader::new(std::io::Cursor::new(data));
    // Guess the format from the header bytes and ask for dimensions; both steps can fail on bad data.
    if let Ok(known) = reader.with_guessed_format()
        && let Ok((width, height)) = known.into_dimensions()
    {
        // Both dimensions came from the header, so wrap each in Some.
        return (Some(width), Some(height));
    }
    // A missing or unreadable header yields absence for both dimensions.
    return (None, None);
}

/// What:
///     `kind_name` turns an APIC picture type code into its plain English kind word.
///     `code: u8` is the one-byte role code shared by ID3v2 APIC frames,
///     FLAC picture blocks and the common APE cover-art keys.
///     The returned `&'static str` is borrowed text baked into the program,
///     so no allocation happens per picture.
/// Why:
///     Each container encodes the same roles with the same numeric table,
///     and the dialog needs words such as Front cover rather than numbers.
///     Codes the table does not name fall back to the generic word Picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindName(code: number): string {
///   const names: Record<number, string> = { 0: 'Other', 3: 'Front cover', /* ... */ };
///   return names[code] ?? 'Picture';
/// }
/// ```
pub(crate) fn kind_name(code: u8) -> &'static str {
    // `match` maps every known code to its borrowed static text and sends the rest to the fallback arm.
    return match code {
        // Zero is the unspecified "Other" role.
        0 => "Other",
        1 => "File icon",
        2 => "Other icon",
        // Three and four are the front and back covers.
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
        // Every other code, including the standard's 17, shows only the generic word.
        _ => "Picture",
    };
}

/// What:
///     `add_picture` appends one described picture to the facts when its bytes are usable.
///     `facts: &mut AudioFileFacts` is the growing facts record borrowed for mutation.
///     `data: &[u8]` is the encoded picture bytes,
///     `mime: &str` is the media type text when the container knows one,
///     and `role: u8` is the picture-type code.
/// Why:
///     Every format reader needs the same emptiness and size limit,
///     the same dimension probe and the same format naming.
///     Keeping them here means one picture rule applies to ID3,
///     FLAC and APE artwork,
///     and the picture's pixel data is dropped after its facts are recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addPicture(facts: AudioFileFacts, data: Uint8Array, mime: string, role: number): void {
///   if (data.length === 0 || data.length > VISUAL_BYTES_LIMIT) return;
///   const [width, height] = dimensions(data);
///   const format = mime === '' ? guessedFormatName(data) : mediaTypeName(mime);
///   facts.pictures.push({ kind: kindName(role), format, width, height, bytes: data.length });
/// }
/// ```
pub(crate) fn add_picture(
    facts: &mut crate::public_types::AudioFileFacts,
    data: &[u8],
    mime: &str,
    role: u8,
) {
    // An empty picture describes nothing, and one over the shared limit would keep the reader busy for no value.
    if data.is_empty() || data.len() > crate::reading::VISUAL_BYTES_LIMIT {
        return;
    }
    // Ask for the pixel dimensions without rendering the image.
    let (width, height) = dimensions(data);
    // When the container gave no media type, guess the format from the image header bytes.
    let format = if mime.is_empty() {
        // `Ok(kind)` gives the guessed image format; `Err` means the bytes match no known header.
        image::guess_format(data).ok().map_or_else(
            // No guess shows the generic words rather than an empty format field.
            || return "Unknown format".to_string(),
            // A guessed format converts to its MIME name and then to the plain English name.
            |kind| return media_type_name(kind.to_mime_type()),
        )
    } else {
        // A container-provided media type is normalized to the same plain English spelling.
        media_type_name(mime)
    };
    // Append one record holding only the text facts and the encoded size; the pixel bytes stay behind.
    facts.pictures.push(PictureFacts {
        kind: kind_name(role).to_string(),
        format,
        width,
        height,
        bytes: data.len(),
    });
}
