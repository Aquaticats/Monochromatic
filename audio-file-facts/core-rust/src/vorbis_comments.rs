//! What:
//!     Read the Vorbis comment block shared by FLAC and Ogg files.
//!     The block holds an encoder vendor string,
//!     key/value text fields,
//!     timed chapter pairs,
//!     and cover art,
//!     either as a base64 picture field or as an embedded FLAC picture block.
//! Why:
//!     FLAC and Ogg keep their tags in the same Xiph Vorbis comment layout,
//!     so one parser serves both readers and keeps their rows identical.
//!     Xiph Vorbis I section 5 stores lengths little-endian,
//!     while the embedded FLAC picture of RFC 9639 section 8.8 uses big-endian fields.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function read(bytes: Uint8Array, facts: AudioFileFacts): void;
//! export function picture(bytes: Uint8Array): PictureFacts | undefined;
//! ```

/// What:
///     `crate` names this package's own library modules.
///     From it this file imports the two row records `ChapterFacts` and `PictureFacts`,
///     the `PictureFacts` helpers `dimensions`,
///     `kind_name` and `media_type_name`,
///     the shared `AudioFileFacts` result,
///     the encoded-picture size limit `VISUAL_BYTES_LIMIT`,
///     the shared record limit `MAX_TAG_RECORDS`,
///     and `add_text` to append one text row.
/// Why:
///     A comment block can add cover art and chapters as well as text,
///     and both callers,
///     `crate::ogg::read` and `crate::flac_info::read`,
///     need the same picture naming and size policy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChapterFacts } from './chapter_facts.ts';
/// import { PictureFacts, dimensions, kindName, mediaTypeName } from './picture_facts.ts';
/// import { AudioFileFacts } from './public_types.ts';
/// import { VISUAL_BYTES_LIMIT } from './reading.ts';
/// import { MAX_TAG_RECORDS, addText } from './tags.ts';
/// ```
use crate::{
    chapter_facts::ChapterFacts,
    picture_facts::{
        PictureFacts,
        dimensions,
        kind_name,
        media_type_name,
    },
    public_types::AudioFileFacts,
    reading::VISUAL_BYTES_LIMIT,
    tags::{
        MAX_TAG_RECORDS,
        add_text,
    },
};
/// What:
///     `base64` is the standard Rust base64 library.
///     It encodes and decodes the base64 alphabet with configurable padding,
///     and `Engine` is the trait that runs those operations.
///     `STANDARD_PAD_INDIFFERENT` is the standard alphabet engine that accepts input with or without trailing padding.
/// Why:
///     Vorbis stores a cover picture as base64 text in `METADATA_BLOCK_PICTURE`,
///     and real files differ in whether they pad it.
///     The crate is already a workspace dependency for the same field in other readers.
///     In TypeScript,
///     Node's built-in `Buffer.from(text, 'base64')` does the same decode without an import.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Buffer.from(raw, 'base64').
/// const decoded = Buffer.from(raw, 'base64');
/// ```
use base64::{
    Engine,
    engine::general_purpose::STANDARD_PAD_INDIFFERENT,
};
/// What:
///     `BTreeMap` is Rust's ordered key-to-value map,
///     sorted by key.
///     Its siblings are `HashMap`,
///     which has no order but faster arbitrary lookup,
///     and `Vec`,
///     which stores an unordered list.
/// Why:
///     Chapter numbers arrive as `CHAPTER001NAME` and `CHAPTER001` in any order,
///     and the output must be in chapter-index order,
///     so the sorted map gives the ordering for free.
///     `HashMap` would need an explicit sort afterward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Map keeps insertion order and sortKeys orders numbers.
/// const chapters = new Map<number, { start?: number; title?: string }>();
/// ```
use std::collections::BTreeMap;

/// What:
///     `take` removes `count` bytes from the front of a borrowed byte slice cursor.
///     `&mut &'a [u8]` is a mutable borrow of a borrowed slice:
///     the outer `&mut` lets this function move the cursor while `'a` says the returned bytes live as long as the original buffer.
///     `Option<&'a [u8]>` is Rust's `Uint8Array | undefined`:
///     `Some(field)` is the found slice and `None` means the cursor was too short.
/// Why:
///     Every length field must be checked before slicing,
///     and advancing only after a successful take stops a truncated comment from forming an unchecked end offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function take(cursor: { bytes: Uint8Array }, count: number): Uint8Array | undefined {
///   if (cursor.bytes.length < count) return undefined;
///   const field = cursor.bytes.subarray(0, count);
///   cursor.bytes = cursor.bytes.subarray(count);
///   return field;
/// }
/// ```
fn take<'a>(
    source: &mut &'a [u8],
    count: usize,
) -> Option<&'a [u8]> {
    // What:
    //     `source.split_at_checked(count)` returns `Some((front, rest))` only when `count` bytes exist,
    //     and `None` otherwise.
    //     The `let ... else` returns `None` immediately when the slice is too short,
    //     leaving the cursor unchanged.
    // Why:
    //     A malformed length field must stop this field only,
    //     without panicking or moving the cursor past the buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (source.bytes.length < count) return undefined;
    // const [field, rest] = [source.bytes.subarray(0, count), source.bytes.subarray(count)];
    // ```
    let (field, rest) = source.split_at_checked(count)?;
    // What:
    //     `*source = rest` writes through the mutable borrow,
    //     replacing the caller's slice view with the bytes left after this field.
    // Why:
    //     The next read starts at `rest`,
    //     so the cursor advances only here, after the field was proven present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // source.bytes = rest;
    // ```
    *source = rest;
    // `Some(field)` wraps the borrowed field as the present variant of `Option`.
    return Some(field);
}

/// What:
///     `little` reads one little-endian 32-bit length and widens it to `usize`.
///     `usize` is the machine's unsigned memory-sized integer;
///     its siblings `u32`,
///     `u64` and `isize` are fixed-width or signed,
///     and `usize` is chosen because the value is used in slice indexing and lengths.
/// Why:
///     Vorbis comment lengths and the comment count are four-byte little-endian words,
///     and slicing needs the platform's index width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function little(cursor: Cursor): number | undefined {
///   const bytes = take(cursor, 4);
///   if (bytes === undefined) return undefined;
///   return new DataView(bytes.buffer, bytes.byteOffset, 4).getUint32(0, true);
/// }
/// ```
fn little(source: &mut &[u8]) -> Option<usize> {
    // `take(source, 4)?` returns early with `None` when four bytes are absent,
    // otherwise unwraps the four-byte slice.
    // `try_into().ok()?` converts that slice to a fixed `[u8; 4]` array, returning `None` if its length differs.
    // `u32::from_le_bytes` reads the little-endian word, and `as usize` widens it for slice arithmetic.
    return Some(u32::from_le_bytes(take(source, 4)?.try_into().ok()?) as usize);
}

/// What:
///     `big` reads one big-endian 32-bit word from the cursor.
/// Why:
///     An embedded FLAC picture stores its role,
///     MIME length,
///     dimensions and data length as four-byte big-endian words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function big(cursor: Cursor): number | undefined {
///   const bytes = take(cursor, 4);
///   if (bytes === undefined) return undefined;
///   return new DataView(bytes.buffer, bytes.byteOffset, 4).getUint32(0, false);
/// }
/// ```
fn big(source: &mut &[u8]) -> Option<u32> {
    // `take(source, 4)?` stops on a short cursor,
    // `try_into().ok()?` makes the fixed four-byte array,
    // and `u32::from_be_bytes` reads it in big-endian order.
    return Some(u32::from_be_bytes(take(source, 4)?.try_into().ok()?));
}

/// What:
///     `picture` extracts the declared kind,
///     MIME type,
///     byte size and pixel dimensions from one FLAC picture block.
///     `bytes` is `&[u8]`,
///     a borrowed byte slice whose sibling `Vec<u8>` owns its bytes.
///     The block layout is RFC 9639 section 8.8:
///     a 32-bit picture type,
///     a MIME string,
///     a description string,
///     width,
///     height,
///     depth,
///     palette size,
///     and the encoded picture bytes.
/// Why:
///     File details shows a cover row without keeping the full image bytes after reading its dimensions,
///     and a `METADATA_BLOCK_PICTURE` that is actually a URL (`-->`) is never fetched.
///     Returning only `PictureFacts` keeps the encoded bytes out of the long-lived facts record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function picture(bytes: Uint8Array): PictureFacts | undefined {
///   // read role, mime, description, width, height, skip depth/palette, read length and data
///   // return { kind, format, width, height, bytes: length };
/// }
/// ```
pub(crate) fn picture(mut bytes: &[u8]) -> Option<PictureFacts> {
    // `mut bytes` is a local mutable slice cursor used by `big` and `take`.
    // `big(&mut bytes)?` reads the picture role; `&mut bytes` lends the cursor for mutation,
    // and `?` returns `None` when the block ends early.
    let role = big(&mut bytes)?;
    // The MIME length is a 32-bit word widened with `as usize` because `take` counts bytes.
    let mime_length = big(&mut bytes)? as usize;
    // `take(&mut bytes, mime_length)?` advances past the MIME text.
    // `std::str::from_utf8(...).ok()?` keeps it only when it is valid UTF-8.
    let mime = std::str::from_utf8(take(&mut bytes, mime_length)?).ok()?;
    // A MIME type of `-->` marks a URL rather than embedded bytes; File details never follows it.
    if mime == "-->" {
        return None;
    }
    // The description length is another big-endian 32-bit word.
    let description = big(&mut bytes)? as usize;
    // Skip the description text without keeping it.
    take(&mut bytes, description)?;
    // Read the declared picture width and height; zero means the encoder did not state them.
    let width = big(&mut bytes)?;
    let height = big(&mut bytes)?;
    // Depth and palette size occupy two big-endian words and do not describe the sound.
    take(&mut bytes, size_of::<[u32; 2]>())?;
    // The encoded picture length is a big-endian 32-bit word.
    let length = big(&mut bytes)? as usize;
    // A picture larger than the shared limit is skipped before reading its bytes.
    if length > VISUAL_BYTES_LIMIT {
        return None;
    }
    // `take` keeps the picture bytes inside the declared block and returns `None` if they are truncated.
    let data = take(&mut bytes, length)?;
    // Detect dimensions from the image header only when the block left width or height as zero.
    let (detected_width, detected_height) = if width == 0 || height == 0 {
        dimensions(data)
    } else {
        (None, None)
    };
    // What:
    //     `u8::try_from(role)` returns `Ok(code)` when the 32-bit role fits one byte, or `Err` otherwise.
    //     A zero role and an out-of-range role both mean a plain picture.
    // Why:
    //     The shared naming helper takes a byte role,
    //     while the file field is 32 bits and may hold a value outside its table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = role === 0 || role > 255 ? 'Picture' : kindName(role);
    // ```
    let kind = match u8::try_from(role) {
        // Role zero means no more specific picture kind.
        Ok(0) | Err(_) => "Picture",
        // A known role byte maps to the shared picture-kind word.
        Ok(code) => kind_name(code),
    };
    // `kind.to_owned()` allocates an owned `String` from the borrowed name so it can live in `PictureFacts`.
    // `Some(...)` wraps the finished `PictureFacts` record as the present `Option` result.
    // `(width != 0).then_some(width)` keeps a declared non-zero width and otherwise falls back to the detected one.
    return Some(PictureFacts {
        kind: kind.to_owned(),
        format: media_type_name(mime),
        width: (width != 0).then_some(width).or(detected_width),
        height: (height != 0).then_some(height).or(detected_height),
        bytes: length,
    });
}

/// What:
///     `timestamp` parses a chapter start written as `hours:minutes:seconds`.
///     The seconds may have a decimal fraction.
/// Why:
///     Vorbis chapters store start times as text such as `00:01:23.500`,
///     and the chapter row needs seconds as a floating-point number.
///     A line without exactly three fields,
///     or with minutes or seconds out of range,
///     is not a timestamp and stays an ordinary tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function timestamp(text: string): number | undefined {
///   const [hours, minutes, seconds] = text.split(':');
///   if (hours === undefined || minutes === undefined || seconds === undefined) return undefined;
///   if (text.split(':').length !== 3) return undefined;
///   const h = Number(hours), m = Number(minutes), s = Number(seconds);
///   if (!Number.isInteger(h) || !Number.isInteger(m) || m >= 60 || !(s >= 0 && s < 60)) return undefined;
///   return (h * 60 + m) * 60 + s;
/// }
/// ```
fn timestamp(text: &str) -> Option<f64> {
    // `text.split(':')` yields the colon-separated fields lazily.
    // `fields.next()?` returns `None` when the field is absent.
    // `parse::<u32>()` accepts only an unsigned whole number, and `.ok()?` turns a parse failure into `None`.
    let mut fields = text.split(':');
    let hours = fields.next()?.parse::<u32>().ok()?;
    // Minutes fit one byte and must be less than sixty.
    let minutes = fields.next()?.parse::<u8>().ok()?;
    // Seconds are a floating-point number so fractional seconds survive.
    let seconds = fields.next()?.parse::<f64>().ok()?;
    // A fourth field, out-of-range minutes or seconds, or a negative or non-numeric second is not a chapter time.
    if fields.next().is_some() || minutes >= 60 || !(0.0..60.0).contains(&seconds) {
        return None;
    }
    // `Some(...)` wraps the total seconds computed from hours, minutes and fractional seconds.
    return Some((f64::from(hours) * 60.0 + f64::from(minutes)) * 60.0 + seconds);
}

/// What:
///     `chapter` recognises one `CHAPTER###` or `CHAPTER###NAME` tag and stores its time or title.
///     `chapters` maps the chapter number to a pair of optional start seconds and optional title.
///     `BTreeMap` was explained on the `std::collections::BTreeMap` import.
/// Why:
///     A file may write the title before its time or the time before its title,
///     and the map pairs them by number so the final chapter list is ordered and complete.
///     If the value is malformed it returns `false`,
///     letting the caller keep the field under Other tags instead of hiding it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chapter(key: string, value: string, chapters: Map<number, [number?, string?]>): boolean {
///   const prefix = key.slice(0, 7);
///   if (prefix.toLowerCase() !== 'chapter') return false;
///   const suffix = key.slice(7).toUpperCase();
///   const isName = suffix.endsWith('NAME');
///   const number = Number(isName ? suffix.slice(0, -4) : suffix);
///   if (!Number.isInteger(number) || number < 0) return false;
///   if (isName) { chapters.get(number)[1] = value; return true; }
///   const at = timestamp(value);
///   if (at === undefined) return false;
///   chapters.get(number)[0] = at;
///   return true;
/// }
/// ```
fn chapter(
    key: &str,
    value: &str,
    chapters: &mut BTreeMap<u32, (Option<f64>, Option<String>)>,
) -> bool {
    // `key.get(..7)` takes the ASCII prefix only if the boundary exists and lands on a character boundary.
    let Some(prefix) = key.get(..7) else {
        return false;
    };
    // A key must start with `CHAPTER` ignoring ASCII case.
    if !prefix.eq_ignore_ascii_case("CHAPTER") {
        return false;
    }
    // `key[7..]` is the suffix after the checked prefix; `to_ascii_uppercase` makes `name` match `NAME`.
    let suffix = key[7..].to_ascii_uppercase();
    // A `NAME` suffix marks a title; otherwise the suffix is the chapter number.
    let number = suffix.strip_suffix("NAME").unwrap_or(&suffix);
    // `parse::<u32>()` accepts only an unsigned chapter number; `Ok(index)` is the parsed number.
    let Ok(index) = number.parse::<u32>() else {
        return false;
    };
    // `number.len() != suffix.len()` is true exactly when `NAME` was stripped.
    if number.len() != suffix.len() {
        // `chapters.entry(index).or_default()` inserts an empty pair when the index is new,
        // and returns a mutable borrow of the pair so `.1 = Some(...)` can store the title.
        chapters.entry(index).or_default().1 = Some(value.to_string());
    } else if let Some(at) = timestamp(value) {
        // The same entry records the start seconds in its first field.
        chapters.entry(index).or_default().0 = Some(at);
    } else {
        return false;
    }
    // `true` reports that this key was a chapter field and is not an ordinary tag.
    return true;
}

/// What:
///     `equals_separator` reports whether one byte is the `=` that separates a key from its value.
/// Why:
///     The named function lets the loop pass it directly to `position` without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function equalsSeparator(byte: number): boolean { return byte === 0x3d; }
/// ```
fn equals_separator(byte: &u8) -> bool {
    return *byte == b'=';
}

/// What:
///     `read` parses the length-prefixed Vorbis comment block and fills text rows,
///     chapters and pictures in `facts`.
///     `bytes` is the comment payload after the codec signature.
///     `facts` is a mutable borrow of the shared facts record.
/// Why:
///     The block is length-prefixed with little-endian words,
///     and a declared count never controls allocation,
///     so a corrupt count or truncated suffix cannot make the reader allocate or discard completed fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(bytes: Uint8Array, facts: AudioFileFacts): void {
///   // skip vendor string, read count, then at most MAX_TAG_RECORDS key=value fields
/// }
/// ```
pub(crate) fn read(
    mut bytes: &[u8],
    facts: &mut AudioFileFacts,
) {
    // `little(&mut bytes)` reads the vendor string length; `let Some(...) else` returns when the block is too short.
    let Some(vendor) = little(&mut bytes) else {
        return;
    };
    // `take` skips the vendor bytes; `is_none()` returns early when the declared length runs past the block.
    if take(&mut bytes, vendor).is_none() {
        return;
    }
    // The next little-endian word is the declared key/value count.
    let Some(count) = little(&mut bytes) else {
        return;
    };
    // `BTreeMap::new()` creates an empty ordered map for chapter fields, explained on the import.
    let mut chapters = BTreeMap::new();
    // `count.min(MAX_TAG_RECORDS)` caps the loop by the shared record limit and the declared count.
    for _ in 0..count.min(MAX_TAG_RECORDS) {
        // Each key/value field starts with its own little-endian byte length.
        let Some(size) = little(&mut bytes) else {
            break;
        };
        // `take` returns the field only when the full declared length remains;
        // a partial suffix breaks the loop without losing fields already read.
        let Some(field) = take(&mut bytes, size) else {
            break;
        };
        // `position` finds the first byte equal to `=`;
        // `let Some(index) else` skips a field without an equals sign.
        let Some(index) = field.iter().position(equals_separator) else {
            continue;
        };
        // The key before the equals sign must be UTF-8; an invalid key is skipped.
        let Ok(key) = std::str::from_utf8(&field[..index]) else {
            continue;
        };
        // `raw` borrows the value bytes after the equals sign.
        let raw = &field[index + 1..];
        // What:
        //     `METADATA_BLOCK_PICTURE` stores a base64-encoded FLAC picture block as its text value.
        //     The length check limits the encoded work before decoding.
        //     `STANDARD_PAD_INDIFFERENT.decode(raw)` returns `Ok(decoded)` for valid base64.
        //     `picture(&decoded)` returns `Some(image)` only for a complete block.
        // Why:
        //     Cover art is a picture row rather than a text row,
        //     and a malformed base64 or picture block must not hide the following tags.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (key === 'METADATA_BLOCK_PICTURE' || key.toLowerCase() === 'metadata_block_picture') {
        //   const decoded = Buffer.from(raw, 'base64');
        //   const image = picture(decoded);
        //   if (image) facts.pictures.push(image);
        //   continue;
        // }
        // ```
        if key.eq_ignore_ascii_case("METADATA_BLOCK_PICTURE") {
            // `VISUAL_BYTES_LIMIT.div_ceil(3) * 4` is the largest base64 text that can decode to the shared limit.
            if raw.len() <= VISUAL_BYTES_LIMIT.div_ceil(3) * 4
                && let Ok(decoded) = STANDARD_PAD_INDIFFERENT.decode(raw)
                && let Some(image) = picture(&decoded)
            {
                // `facts.pictures.push(image)` appends the picture row to the facts record.
                facts.pictures.push(image);
            }
            continue;
        }
        // `String::from_utf8_lossy(raw)` makes text even when a tag value is not valid UTF-8,
        // replacing bad bytes so the row stays readable.
        let value = String::from_utf8_lossy(raw);
        // `chapter(key, &value, &mut chapters)` returns true when this key was a chapter field.
        // A false answer means an ordinary tag, so `add_text` adds its row.
        if !chapter(key, &value, &mut chapters) {
            add_text(&mut facts.tag_records, key, &value);
        }
    }
    // `for (index, (time, title)) in chapters` visits the ordered chapter map by value.
    for (index, (time, title)) in chapters {
        if let Some(start_secs) = time {
            // A timed chapter becomes one chapter row with its optional title.
            facts.chapters.push(ChapterFacts {
                start_secs,
                title,
            });
        } else if let Some(name) = title {
            // A title without a time is not a chapter row; keep it as a text tag under its original key shape.
            add_text(
                &mut facts.tag_records,
                &format!("CHAPTER{index:03}NAME"),
                &name,
            );
        }
    }
}
