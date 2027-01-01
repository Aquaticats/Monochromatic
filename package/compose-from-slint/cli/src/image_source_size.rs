//! Reads the natural size of a picture from its file header.
//!
//! What:
//! `natural_size` turns a resolved `@image-url` reference into the width and height Slint's `Image`
//! reports as its preferred size before drawing.
//! Why:
//! a layout size function must count a picture without loading or drawing it,
//! and Slint takes that size from the file's PNG,
//! GIF,
//! JPEG,
//! WebP or SVG header.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function naturalSize(reference: ImageReference): [number, number] | undefined
//! ```

/// What:
/// `use i_slint_compiler::expression_types::ImageReference;` imports Slint's compiled picture source variants.
/// Why:
/// the compiled expression carries the file path or embedded header that decides a picture's natural size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ImageReference } from 'i-slint-compiler/expression_types';
/// ```
use i_slint_compiler::expression_types::ImageReference;

/// What:
/// `use i_slint_compiler::source_path::SourcePath;` imports the path type a compiled `@image-url` holds.
/// Why:
/// `SourcePath::read` loads a source file and a built-in style picture through the compiler's own reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SourcePath } from 'i-slint-compiler/source_path';
/// ```
use i_slint_compiler::source_path::SourcePath;

/// What:
/// `natural_size(reference)` returns the source picture's width and height in logical pixels.
/// Why:
/// a picture reference with no picture has size zero,
/// an embedded header carries its size directly,
/// and a file's header is read from its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function naturalSize(reference: ImageReference): [number, number] | undefined
/// ```
pub(crate) fn natural_size(reference: &ImageReference) -> Option<(f32, f32)> {
    // Match the resolved picture source kind.
    match reference {
        // An absent picture asks for no size.
        ImageReference::None => return Some((0.0, 0.0)),
        // A file on disk or a built-in style file is read for its header.
        ImageReference::Source {
            path,
            ..
        } => return source_path_size(path),
        // A compiled embedded picture with a header already knows its size.
        ImageReference::EmbeddedData {
            header: Some(header),
            ..
        } => return Some((header.width as f32, header.height as f32)),
        // A data URI, a headerless embedded picture and a texture have no size to read here.
        ImageReference::DataUri(_)
        | ImageReference::EmbeddedData {
            header: None,
            ..
        }
        | ImageReference::EmbeddedTexture {
            ..
        } => return None,
    }
}

/// What:
/// `source_path_size(path)` reads one picture file and returns the size in its header.
/// Why:
/// the compiler's path reader reaches both a written file and a built-in style picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sourcePathSize(path: SourcePath): [number, number] | undefined {
///   const bytes = path.read(); return bytes === undefined ? undefined : bytesSize(bytes);
/// }
/// ```
fn source_path_size(path: &SourcePath) -> Option<(f32, f32)> {
    // Read the file through the compiler's own source path reader.
    let bytes = match path.read() {
        // The file's bytes are the input to the format parsers.
        Ok(data) => data,
        // A missing or unreadable file has no size to know.
        Err(_) => return None,
    };
    // Parse the picture header from its bytes.
    return bytes_size(&bytes);
}

/// What:
/// `bytes_size(bytes)` parses the width and height out of one picture's header bytes.
/// Why:
/// the generator reads the same file headers Slint reads for its picture natural size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bytesSize(bytes: Uint8Array): [number, number] | undefined {
///   if (isSvg(bytes)) return svgSize(bytes);
///   if (isPng(bytes)) return pngSize(bytes);
///   ...
/// }
/// ```
fn bytes_size(bytes: &[u8]) -> Option<(f32, f32)> {
    // Skip an optional UTF-8 byte-order mark before sniffing the format.
    let start = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        3
    } else {
        0
    };
    // SVG files begin with an XML declaration or the root `<svg` tag.
    let trimmed = trim_start_ascii_whitespace(&bytes[start..]);
    if (trimmed.starts_with(b"<svg") || trimmed.starts_with(b"<?xml"))
        && let Some(size) = svg_size(bytes)
    {
        return Some(size);
    }
    // PNG files start with the eight-byte PNG signature.
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return png_size(bytes);
    }
    // GIF files start with one of the two GIF signatures.
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return gif_size(bytes);
    }
    // JPEG files start with the start-of-image marker.
    if bytes.starts_with(&[0xFF, 0xD8]) {
        return jpeg_size(bytes);
    }
    // WebP files start with a RIFF container whose form type is WEBP.
    if bytes.len() >= 16 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return webp_size(bytes);
    }
    // Any other format has no size this reader knows.
    return None;
}

/// What:
/// `trim_start_ascii_whitespace(bytes)` drops leading ASCII whitespace from a byte slice.
/// Why:
/// an SVG document may put whitespace before its XML declaration or root tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trimStartAsciiWhitespace(bytes: Uint8Array): Uint8Array {
///   let index = 0; while (index < bytes.length && /\s/.test(String.fromCharCode(bytes[index]))) index++;
///   return bytes.subarray(index);
/// }
/// ```
fn trim_start_ascii_whitespace(bytes: &[u8]) -> &[u8] {
    // Find the first non-whitespace byte.
    let mut index = 0usize;
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    return &bytes[index..];
}

/// What:
/// `png_size(bytes)` reads the PNG IHDR width and height.
/// Why:
/// a PNG stores both 32-bit big-endian dimensions at fixed offsets after its signature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pngSize(bytes: Uint8Array): [number, number] | undefined {
///   return bytes.length < 24 ? undefined : [readU32BE(bytes, 16), readU32BE(bytes, 20)];
/// }
/// ```
fn png_size(bytes: &[u8]) -> Option<(f32, f32)> {
    // A PNG needs its signature and the IHDR dimensions.
    if bytes.len() < 24 {
        return None;
    }
    // Width and height are consecutive big-endian 32-bit integers.
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    return Some((width as f32, height as f32));
}

/// What:
/// `gif_size(bytes)` reads the GIF logical screen width and height.
/// Why:
/// a GIF stores both 16-bit little-endian dimensions at fixed offsets after its signature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gifSize(bytes: Uint8Array): [number, number] | undefined {
///   return bytes.length < 10 ? undefined : [readU16LE(bytes, 6), readU16LE(bytes, 8)];
/// }
/// ```
fn gif_size(bytes: &[u8]) -> Option<(f32, f32)> {
    // A GIF needs its signature and the two sizes.
    if bytes.len() < 10 {
        return None;
    }
    // Width and height are consecutive little-endian 16-bit integers.
    let width = u16::from_le_bytes([bytes[6], bytes[7]]);
    let height = u16::from_le_bytes([bytes[8], bytes[9]]);
    return Some((width as f32, height as f32));
}

/// What:
/// `jpeg_size(bytes)` scans JPEG markers for a start-of-frame segment's width and height.
/// Why:
/// JPEG dimensions live in the first start-of-frame marker rather than at a fixed offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jpegSize(bytes: Uint8Array): [number, number] | undefined {
///   let offset = 2;
///   while (offset + 1 < bytes.length) { ... }
///   return undefined;
/// }
/// ```
fn jpeg_size(bytes: &[u8]) -> Option<(f32, f32)> {
    // Scan markers after the start-of-image bytes.
    let mut offset = 2usize;
    while offset + 1 < bytes.len() {
        // Every segment marker begins with 0xFF; skip fill bytes.
        if bytes[offset] != 0xFF {
            offset += 1;
            continue;
        }
        // Skip any number of 0xFF padding bytes before the marker code.
        while offset < bytes.len() && bytes[offset] == 0xFF {
            offset += 1;
        }
        // A truncated stream ends the scan.
        if offset >= bytes.len() {
            return None;
        }
        // Read the marker code after the 0xFF bytes.
        let marker = bytes[offset];
        offset += 1;
        // Markers without a length payload are standalone; continue after them.
        if marker == 0xD8 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        // End-of-image or start-of-scan has no dimensions left to read.
        if marker == 0xD9 || marker == 0xDA {
            return None;
        }
        // A segment length includes its own two bytes.
        if offset + 1 >= bytes.len() {
            return None;
        }
        let length = u16::from_be_bytes([bytes[offset], bytes[offset + 1]]) as usize;
        if length < 2 || offset + length > bytes.len() {
            return None;
        }
        // A start-of-frame marker stores height then width as 16-bit big-endian integers.
        let is_start_of_frame = matches!(
            marker,
            0xC0 | 0xC1
                | 0xC2
                | 0xC3
                | 0xC5
                | 0xC6
                | 0xC7
                | 0xC9
                | 0xCA
                | 0xCB
                | 0xCD
                | 0xCE
                | 0xCF
        );
        if is_start_of_frame && length >= 7 {
            let height = u16::from_be_bytes([bytes[offset + 3], bytes[offset + 4]]);
            let width = u16::from_be_bytes([bytes[offset + 5], bytes[offset + 6]]);
            return Some((width as f32, height as f32));
        }
        // Skip this segment's payload to the next marker.
        offset += length;
    }
    // No start-of-frame marker was found.
    return None;
}

/// What:
/// `webp_size(bytes)` reads a WebP file's width and height from its first chunk.
/// Why:
/// WebP stores its size in a VP8,
/// VP8L or VP8X chunk after the RIFF header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function webpSize(bytes: Uint8Array): [number, number] | undefined {
///   const chunk = String.fromCharCode(...bytes.slice(12, 16));
///   if (chunk === 'VP8X') return [readU24LE(bytes, 24) + 1, readU24LE(bytes, 27) + 1];
///   ...
/// }
/// ```
fn webp_size(bytes: &[u8]) -> Option<(f32, f32)> {
    // A WebP header must hold the first chunk's type bytes.
    if bytes.len() < 20 {
        return None;
    }
    // The first chunk type selects the layout of the size fields.
    let chunk = &bytes[12..16];
    if chunk == b"VP8X" {
        // The extended header stores width minus one and height minus one as 24-bit values.
        if bytes.len() < 30 {
            return None;
        }
        let width = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]) + 1;
        let height = u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]) + 1;
        return Some((width as f32, height as f32));
    }
    if chunk == b"VP8 " {
        // A lossy bitstream starts its size after the frame tag and the 0x9d 0x01 0x2a sync code.
        if bytes.len() < 30 || bytes[23..26] != [0x9D, 0x01, 0x2A] {
            return None;
        }
        let width = (u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3FFF) as f32;
        let height = (u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3FFF) as f32;
        return Some((width, height));
    }
    if chunk == b"VP8L" {
        // A lossless bitstream packs width minus one and height minus one into 32 bits after 0x2f.
        if bytes.len() < 25 || bytes[20] != 0x2F {
            return None;
        }
        let bits = u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
        let width = ((bits & 0x3FFF) + 1) as f32;
        let height = (((bits >> 14) & 0x3FFF) + 1) as f32;
        return Some((width, height));
    }
    // Any other first chunk carries no size this reader knows.
    return None;
}

/// What:
/// `svg_size(bytes)` reads an SVG root tag's `width` and `height`,
/// falling back to its `viewBox`.
/// Why:
/// an SVG picture's natural size is its written width and height or the size of its coordinate box.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function svgSize(bytes: Uint8Array): [number, number] | undefined {
///   const tag = text.slice(text.indexOf('<svg'), text.indexOf('>', start)); return parseTag(tag);
/// }
/// ```
fn svg_size(bytes: &[u8]) -> Option<(f32, f32)> {
    // Decode the document loosely; numeric attributes are ASCII.
    let text = String::from_utf8_lossy(bytes);
    // What: `?` is Rust's try operator: on `None` it returns `None` from this function early.
    // Why: a document without an `<svg` root tag is not a readable SVG, so the caller gets no size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // return undefined from the enclosing function when nullish
    // ```
    let start = text.find("<svg")?;
    // Take only the root tag text before its closing `>`.
    let rest = &text[start..];
    // The same early `None` when a truncated root tag has no closing `>`.
    let end = rest.find('>')?;
    let tag = &rest[..end];
    let pattern = tag.as_bytes();
    // Parsed width and height attributes and the viewBox fallback.
    let mut width: Option<f32> = None;
    let mut height: Option<f32> = None;
    let mut view_box: Option<(f32, f32)> = None;
    let mut index = 0usize;
    while index < pattern.len() {
        // Skip whitespace, the root tag's name punctuation and attribute separators.
        if pattern[index].is_ascii_whitespace() || matches!(pattern[index], b'<' | b'/' | b'>') {
            index += 1;
            continue;
        }
        // Read one attribute name up to `=`, whitespace or tag punctuation.
        let name_start = index;
        while index < pattern.len()
            && !pattern[index].is_ascii_whitespace()
            && !matches!(pattern[index], b'=' | b'/' | b'>')
        {
            index += 1;
        }
        let name = &tag[name_start..index];
        // Skip whitespace and the `=` between name and value.
        while index < pattern.len() && pattern[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= pattern.len() || pattern[index] != b'=' {
            continue;
        }
        index += 1;
        while index < pattern.len() && pattern[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= pattern.len() {
            break;
        }
        // Read a quoted or unquoted attribute value.
        let value = if pattern[index] == b'"' || pattern[index] == b'\'' {
            let quote = pattern[index];
            index += 1;
            let value_start = index;
            while index < pattern.len() && pattern[index] != quote {
                index += 1;
            }
            let value = &tag[value_start..index];
            if index < pattern.len() {
                index += 1;
            }
            value
        } else {
            let value_start = index;
            while index < pattern.len()
                && !pattern[index].is_ascii_whitespace()
                && !matches!(pattern[index], b'/' | b'>')
            {
                index += 1;
            }
            &tag[value_start..index]
        };
        // Remember the dimensions and coordinate box by their attribute names.
        match name {
            "width" => width = parse_svg_number(value),
            "height" => height = parse_svg_number(value),
            "viewBox" => view_box = parse_view_box(value),
            _ => {}
        }
    }
    // Prefer written width and height when both are positive lengths.
    if let (Some(w), Some(h)) = (width, height)
        && w > 0.0
        && h > 0.0
    {
        return Some((w, h));
    }
    // Fall back to the viewBox's width and height.
    if let Some((w, h)) = view_box
        && w > 0.0
        && h > 0.0
    {
        return Some((w, h));
    }
    // No usable dimensions were written.
    return None;
}

/// What:
/// `parse_svg_number(text)` reads a leading number from an SVG length attribute.
/// Why:
/// SVG lengths carry units such as `px` after the number,
/// and a percentage has no natural size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseSvgNumber(text: string): number | undefined {
///   if (text.trim().endsWith('%')) return undefined; return parseFloat(text);
/// }
/// ```
fn parse_svg_number(text: &str) -> Option<f32> {
    // Trim surrounding whitespace and reject a percentage length.
    let trimmed = text.trim();
    if trimmed.ends_with('%') {
        return None;
    }
    // Keep only the numeric prefix so a unit like `px` or `pt` is ignored.
    let mut end = 0usize;
    for (offset, character) in trimmed.char_indices() {
        let is_numeric =
            character.is_ascii_digit() || matches!(character, '.' | '-' | '+' | 'e' | 'E');
        if !is_numeric {
            break;
        }
        end = offset + character.len_utf8();
    }
    if end == 0 {
        return None;
    }
    // Parse the numeric prefix.
    match trimmed[..end].parse::<f32>() {
        // A valid number is the length.
        Ok(value) => return Some(value),
        // Unparseable text has no length.
        Err(_) => return None,
    }
}

/// What:
/// `parse_view_box(text)` reads the width and height from an SVG viewBox's four numbers.
/// Why:
/// an SVG without width and height attributes takes its natural size from viewBox's third and fourth numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseViewBox(text: string): [number, number] | undefined {
///   const parts = text.trim().split(/[ ,]+/); return parts.length === 4 ? [Number(parts[2]), Number(parts[3])] : undefined;
/// }
/// ```
fn parse_view_box(text: &str) -> Option<(f32, f32)> {
    // Split the four coordinate and size numbers on whitespace or commas.
    let mut numbers: Vec<f32> = Vec::new();
    for part in text
        .trim()
        .split(|character: char| return character.is_ascii_whitespace() || character == ',')
    {
        if part.is_empty() {
            continue;
        }
        // Parse each viewBox number.
        match part.parse::<f32>() {
            // Record one valid coordinate.
            Ok(value) => numbers.push(value),
            // A non-number means this is no usable viewBox.
            Err(_) => return None,
        }
    }
    if numbers.len() != 4 {
        return None;
    }
    // The third and fourth numbers are the viewBox width and height.
    return Some((numbers[2], numbers[3]));
}
