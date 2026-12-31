//! What:
//!     Read Apple QuickTime metadata item lists and iTunes freeform values from an MP4 `meta` box.
//!     An `ilst` holds one entry per tag,
//!     each entry named by a four-character atom or a one-based key index,
//!     with `data` children carrying a type code and value bytes.
//! Why:
//!     QuickTime metadata keeps unknown names,
//!     and the display dictionary is shared with the other formats.
//!     The layout follows FFmpeg n9.1 `libavformat/mov.c` `mov_read_keys`,
//!     `mov_read_udta_string` and `mov_read_covr`,
//!     and the previous player's `atoms/ilst.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readTags(source: ReadSeek, metadata: Body, facts: AudioFileFacts): void;
//! ```

/// What:
///     `super` names the parent MP4 module.
///     From it this file imports `Body` for box payloads and `invalid` for a malformed metadata value.
/// Why:
///     Tag parsing walks child boxes through the same representation the movie reader uses,
///     and a bad value reports the shared invalid-data category.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Body } from './mp4_body.ts';
/// import { invalid } from './mp4.ts';
/// ```
use super::{
    body::Body,
    invalid,
};
/// What:
///     `crate` names this package's own library modules.
///     From it this file imports the shared `AudioFileFacts` record,
///     the picture record and `dimensions` helper,
///     the encoded picture size limit `VISUAL_BYTES_LIMIT`,
///     and the tag limits `MAX_TAG_RECORDS` and `MAX_TAG_TEXT_BYTES` with `add_text`.
/// Why:
///     Metadata rows and cover pictures must respect the same limits and row shape as every other container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioFileFacts } from './public_types.ts';
/// import { PictureFacts, dimensions } from './picture_facts.ts';
/// import { VISUAL_BYTES_LIMIT } from './reading.ts';
/// import { MAX_TAG_RECORDS, MAX_TAG_TEXT_BYTES, addText } from './tags.ts';
/// ```
use crate::{
    AudioFileFacts,
    picture_facts::{
        PictureFacts,
        dimensions,
    },
    reading::VISUAL_BYTES_LIMIT,
    tags::{
        MAX_TAG_RECORDS,
        MAX_TAG_TEXT_BYTES,
        add_text,
    },
};
/// What:
///     `monochromatic_audio_decode::mp4::boxes` provides `field` to read a fixed-width slice,
///     `next` to walk child boxes in a slice,
///     and `word` to read one big-endian 32-bit word.
/// Why:
///     Metadata boxes are bounded slices,
///     and reusing the shared box reader keeps the length and endianness rules identical to playback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { field, next, word } from '../../../audio-decode/core-rust/src/mp4_boxes.ts';
/// ```
use monochromatic_audio_decode::mp4::boxes::{
    field,
    next,
    word,
};
/// What:
///     `std::borrow::Cow` is Rust's copy-on-write string or byte slice:
///     it holds either borrowed text or an owned `String`/`Vec<u8>`.
///     Its siblings `&str` and `String` borrow only or always own.
///     `std::io` provides `io::Result` and `io::Error`,
///     `Read` yields bytes and `Seek` moves the cursor.
/// Why:
///     Most metadata text can borrow from the movie buffer,
///     while numeric and UTF-16 values build a new string,
///     and one return type handles both without always allocating.
///     In TypeScript,
///     strings are immutable and garbage-collected,
///     so a plain `string` is the equivalent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string for text, Error for failures, a Uint8Array cursor or node:fs handle for bytes.
/// ```
use std::{
    borrow::Cow,
    io::{
        self,
        Read,
        Seek,
    },
};

/// What:
///     `FULL` is the size of one 32-bit FullBox version-and-flags word,
///     four bytes.
/// Why:
///     A FullBox starts with this word before its payload,
///     and it is skipped before reading metadata children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FULL = 4;
/// ```
const FULL: usize = size_of::<u32>();
/// What:
///     `DATA_HEADER` is the eight-byte prefix of a `data` box:
///     four-byte type code and four-byte locale indicator.
/// Why:
///     `names` and `value` skip this prefix before reading the stored key list or value bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DATA_HEADER = 8;
/// ```
const DATA_HEADER: usize = 2 * FULL;

/// What:
///     `names` reads a `keys` box into the ordered list of key names its count promises.
///     `data` is the `keys` payload and returns `io::Result<Vec<String>>`,
///     where `String` owns one key's text and `Vec<String>` is the ordered list of keys.
///     Each child box names its namespace in the four-byte type and carries the key name in its body;
///     only the body text is kept.
/// Why:
///     A metadata item whose four-byte name is a binary one-based index selects a key from this list.
///     The list is capped by the shared record count,
///     and a key count that disagrees with the parsed boxes is reported as malformed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function names(data: Uint8Array): string[] {
///   const count = readU32(data, 4);
///   const keys: string[] = [];
///   for (const [, key] of boxes(data.subarray(8))) {
///     if (keys.length === MAX_TAG_RECORDS) return keys;
///     keys.push(new TextDecoder().decode(key));
///   }
///   if (keys.length !== count) throw invalid('MP4 key count disagrees with the metadata list');
///   return keys;
/// }
/// ```
fn names(data: &[u8]) -> io::Result<Vec<String>> {
    // `word(data, FULL)?` reads the one-based key count at offset four.
    // `as usize` widens it for comparison with the list length.
    let count = word(data, FULL)? as usize;
    // `&data[DATA_HEADER..]` borrows the child box bytes after the FullBox word and count.
    let mut fields = &data[DATA_HEADER..];
    // `Vec::new()` creates an empty owned list of key names.
    let mut keys = Vec::new();
    // `next(&mut fields)?` walks each child `mdta` box, advancing the slice.
    while let Some((_, key)) = next(&mut fields)? {
        // Stop at the shared record cap.
        if keys.len() == MAX_TAG_RECORDS {
            return Ok(keys);
        }
        // `String::from_utf8_lossy(key).into_owned()` decodes the box body as text,
        // replacing invalid UTF-8 bytes and allocating the owned key string.
        keys.push(String::from_utf8_lossy(key).into_owned());
    }
    // The declared count must equal the number of child boxes that were present.
    if keys.len() != count {
        return Err(invalid("MP4 key count disagrees with the metadata list"));
    }
    // `Ok(keys)` wraps the key list in the success variant of `io::Result`.
    return Ok(keys);
}

/// What:
///     `utf16` decodes UTF-16 bytes into a `String`.
///     `little` chooses little-endian decoding;
///     `false` means big-endian.
/// Why:
///     QuickTime type codes 2 and 5 and chapter titles can use UTF-16,
///     and some writers prepend a byte-order mark while others do not.
///     Unpaired surrogate code units become the replacement character so one bad pair cannot discard the whole title.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function utf16(bytes: Uint8Array, little: boolean): string {
///   const units: number[] = [];
///   for (const pair of chunksOfTwo(bytes)) units.push(little ? readU16LE(pair) : readU16BE(pair));
///   return String.fromCharCode(...units).replace(unpairedSurrogates, '\uFFFD');
/// }
/// ```
pub(super) fn utf16(
    bytes: &[u8],
    little: bool,
) -> String {
    // `bytes.as_chunks::<2>().0` splits the bytes into complete two-byte pairs and ignores a trailing odd byte.
    // `Vec::new()` creates an empty owned list of 16-bit code units.
    let mut units = Vec::new();
    // Walk every byte pair read-only.
    for pair in bytes.as_chunks::<2>().0 {
        // Pick the endianness and append the decoded 16-bit code unit.
        let unit = if little {
            u16::from_le_bytes(*pair)
        } else {
            u16::from_be_bytes(*pair)
        };
        units.push(unit);
    }
    // `String::new()` creates an empty owned output string.
    let mut text = String::new();
    // `char::decode_utf16(units)` iterates over the UTF-16 code units as results.
    for character in char::decode_utf16(units) {
        match character {
            // A valid code point is pushed into the output string.
            Ok(value) => text.push(value),
            // An unpaired surrogate is replaced so the remaining text survives.
            Err(_) => text.push(char::REPLACEMENT_CHARACTER),
        }
    }
    // Return the decoded text.
    return text;
}

/// What:
///     `text` decodes one `data` value according to its QuickTime Metadata Data Type Code.
///     `kind` is the 24-bit type code,
///     `bytes` is the value bytes after the eight-byte data header,
///     and the result is `Option<Cow<'_, str>>`:
///     `Some` wraps text that either borrows or owns its buffer and `None` means the value has no text form.
/// Why:
///     QuickTime well-known types include UTF-8,
///     UTF-16BE,
///     big-endian signed and unsigned integers of varying widths,
///     and big-endian floats.
///     Numeric types are turned into their decimal text,
///     and an unknown type or malformed length is treated as absent rather than failing the whole tag list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function text(kind: number, bytes: Uint8Array): string | undefined {
///   // decode UTF-8, UTF-16, signed and unsigned integers or floats by QuickTime type code
/// }
/// ```
fn text(
    kind: u32,
    bytes: &[u8],
) -> Option<Cow<'_, str>> {
    // `match kind` picks the value representation from the QuickTime type code.
    let value = match kind {
        // Types 1 and 4 are UTF-8 text without a terminator.
        1 | 4 => return Some(String::from_utf8_lossy(bytes)),
        // Types 2 and 5 are UTF-16BE; a leading big-endian BOM is stripped when present.
        2 | 5 => utf16(bytes.strip_prefix(&[0xfe, 0xff]).unwrap_or(bytes), false),
        // The guard accepts 1 to 8 bytes for codes 21, 22, 65 to 67 and 74 to 78;
        // 21, 65 to 67 and 74 are signed and the rest are unsigned.
        21 | 22 | 65..=67 | 74..=78 if (1..=8).contains(&bytes.len()) => {
            // `signed` is true for the signed codes, which must sign-extend when the first byte's high bit is set.
            let signed = matches!(kind, 21 | 65..=67 | 74);
            // `negative` is true only for a signed value whose first byte has its high bit set.
            let negative = signed && bytes[0] & 0x80 != 0;
            // Build an eight-byte big-endian buffer padded with sign bytes or zeros, then copy the value into its tail.
            let mut raw = [if negative { u8::MAX } else { 0 }; size_of::<u64>()];
            let skip = raw.len() - bytes.len();
            raw[skip..].copy_from_slice(bytes);
            // Read the padded buffer as signed or unsigned and turn it into decimal text.
            if signed {
                i64::from_be_bytes(raw).to_string()
            } else {
                u64::from_be_bytes(raw).to_string()
            }
        }
        // Type 23 is a big-endian 32-bit IEEE float; `try_into().ok()?` refuses a wrong length.
        23 => f32::from_be_bytes(bytes.try_into().ok()?).to_string(),
        // Type 24 is a big-endian 64-bit IEEE float.
        24 => f64::from_be_bytes(bytes.try_into().ok()?).to_string(),
        // Any other type falls back to UTF-8 when the bytes happen to be valid UTF-8.
        // `str::from_utf8(bytes).ok()` borrows the text without copying, and `.map(Cow::Borrowed)` keeps that borrow.
        _ => return std::str::from_utf8(bytes).ok().map(Cow::Borrowed),
    };
    // `Some(Cow::Owned(value))` wraps the newly built text.
    return Some(Cow::Owned(value));
}

/// What:
///     `picture` builds one cover-art row from a `covr` data value.
///     `kind` is the QuickTime data type code and `data` the encoded image bytes.
/// Why:
///     File details shows a cover row with its format,
///     byte size and pixel dimensions,
///     and the image header is inspected only for dimensions without decoding or retaining the picture bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function picture(kind: number, data: Uint8Array): PictureFacts {
///   const format = sniffsJpeg(data) ? 'JPEG' : sniffsPng(data) ? 'PNG' : sniffsGif(data) ? 'GIF' : sniffsWebp(data) ? 'WebP'
///     : kind === 13 ? 'JPEG' : kind === 14 ? 'PNG' : kind === 27 ? 'BMP' : 'Unknown format';
///   const [width, height] = dimensions(data);
///   return { kind: 'Front cover', format, bytes: data.length, width, height };
/// }
/// ```
fn picture(
    kind: u32,
    data: &[u8],
) -> PictureFacts {
    // Sniff the image signature first; some writers use a generic data type code.
    let format = match data {
        [0xff, 0xd8, ..] => "JPEG",
        [0x89, b'P', b'N', b'G', ..] => "PNG",
        [b'G', b'I', b'F', ..] => "GIF",
        _ if data.get(8..12) == Some(b"WEBP") => "WebP",
        // Without a signature, trust the QuickTime type code for the three common formats.
        _ => match kind {
            13 => "JPEG",
            14 => "PNG",
            27 => "BMP",
            _ => "Unknown format",
        },
    };
    // `dimensions(data)` reads the pixel size from the image header when it recognises the format.
    let (width, height) = dimensions(data);
    // `to_string()` allocates an owned copy of the static format name for the record.
    return PictureFacts {
        kind: "Front cover".to_string(),
        format: format.to_string(),
        bytes: data.len(),
        width,
        height,
    };
}

/// What:
///     `value` interprets one `data` box for one metadata item entry and adds rows to `facts`.
///     `facts` receives tags and cover pictures,
///     `name` is the four-character item type,
///     `key` is the resolved display key,
///     and `data` is the full `data` box body including type and locale words.
/// Why:
///     `covr` adds a picture,
///     `trkn` and `disk` store two big-endian `u16` counters in binary,
///     and `gnre` stores a one-based ID3v1 genre index.
///     Everything else becomes text through the type-code decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function value(facts: AudioFileFacts, name: Uint8Array, key: string, data: Uint8Array): void {
///   // read type and value; handle covr, trkn/disk, gnre or text
/// }
/// ```
fn value(
    facts: &mut AudioFileFacts,
    name: &[u8; 4],
    key: &str,
    data: &[u8],
) -> io::Result<()> {
    // `word(data, 0)?` reads the type-and-locale word, and the mask keeps the low 24 bits of type code.
    let kind = word(data, 0)? & 0x00ff_ffff;
    // `data.get(DATA_HEADER..)` borrows the value bytes; `None` means the box is shorter than its header.
    let Some(bytes) = data.get(DATA_HEADER..) else {
        return Err(invalid("short MP4 metadata value"));
    };
    // A `covr` entry adds a picture row while the record cap allows.
    if name == b"covr" {
        if !bytes.is_empty() && facts.pictures.len() < MAX_TAG_RECORDS {
            // `picture(kind, bytes)` builds the row from the image header and length.
            facts.pictures.push(picture(kind, bytes));
        }
        // `Ok(())` reports the cover was handled.
        return Ok(());
    }
    // `&mut facts.tag_records` borrows the tag row list for appending.
    let records = &mut facts.tag_records;
    // `trkn` and `disk` store a number and total as two big-endian 16-bit counters after two reserved bytes.
    if matches!(name, b"trkn" | b"disk") && bytes.len() >= 6 {
        // `field(bytes, 2)?` reads the track or disc number as two big-endian bytes.
        let number = u16::from_be_bytes(field(bytes, 2)?);
        // `field(bytes, 4)?` reads its total.
        let total = u16::from_be_bytes(field(bytes, 4)?);
        // Pick the pair of shared labels from the item name.
        let (part, all) = if name == b"trkn" {
            ("TRACK", "TRACKTOTAL")
        } else {
            ("DISC", "DISCTOTAL")
        };
        // A zero track or disc number means the field was not set, so only non-zero counters become rows.
        if number != 0 {
            // `number.to_string()` formats the counter as decimal text.
            add_text(records, part, &number.to_string());
        }
        if total != 0 {
            // `total.to_string()` formats the total counter as decimal text.
            add_text(records, all, &total.to_string());
        }
    } else if name == b"gnre" && bytes.len() == 2 {
        // `gnre` stores a one-based ID3v1 genre index.
        let index = u16::from_be_bytes(field(bytes, 0)?);
        // `checked_sub(1)` converts the one-based index to zero-based and rejects zero.
        if let Some(zero_based) = index.checked_sub(1) {
            // `u8::try_from` keeps only indices that fit one byte.
            if let Ok(code) = u8::try_from(zero_based) {
                // `crate::id3v1::genre(code)` maps the index to its shared genre name.
                if let Some(genre) = crate::id3v1::genre(code) {
                    add_text(records, "GENRE", genre);
                }
            }
        }
    } else if let Some(text) = text(kind, bytes) {
        // `&text` lends the decoded text to the shared row appender.
        add_text(records, key, &text);
    }
    // `Ok(())` reports the value was handled or skipped as textless.
    return Ok(());
}

/// What:
///     `component` reads one named child box of a freeform `----` item,
///     such as its `mean` namespace or its `name` field name,
///     and returns its text.
///     `source` is the source for child box headers,
///     `entry` is the freeform item body,
///     and `kind` is the four-byte child tag to find.
/// Why:
///     A freeform item holds a `mean` namespace and a `name` field name before its `data` values,
///     and both have the same FullBox-prefixed text layout.
///     A missing child yields an empty string so the item still produces a key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function component(source: ReadSeek, entry: Body, kind: Uint8Array): string {
///   const part = entry.child(source, kind);
///   if (!part) return '';
///   part.skip(4);
///   return new TextDecoder().decode(part.data(source, MAX_TAG_TEXT_BYTES));
/// }
/// ```
fn component<R: Read + Seek>(
    source: &mut R,
    entry: &Body<'_>,
    kind: &[u8; 4],
) -> io::Result<String> {
    // `entry.child(source, kind)?` finds the named child body, or `None` when it is absent.
    let Some(mut part) = entry.child(source, kind)? else {
        return Ok(String::new());
    };
    // `part.skip(FULL)?` skips the child's four-byte FullBox word.
    part.skip(FULL)?;
    // `part.data(source, MAX_TAG_TEXT_BYTES)?` reads the bounded text bytes.
    let bytes = part.data(source, MAX_TAG_TEXT_BYTES)?;
    // `String::from_utf8_lossy(&bytes).into_owned()` decodes the bytes and allocates the owned result.
    return Ok(String::from_utf8_lossy(&bytes).into_owned());
}

/// What:
///     `freeform` builds the key for a freeform `----` item from its `mean` namespace and `name`.
///     `source` is the source for child headers and `entry` is the item body.
/// Why:
///     iTunes writes freeform keys such as `com.apple.iTunes:MusicBrainz Track Id`,
///     joining the namespace and name with a colon.
///     A missing namespace returns just the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function freeform(source: ReadSeek, entry: Body): string {
///   const namespace = component(source, entry, 'mean');
///   const name = component(source, entry, 'name');
///   return namespace === '' ? name : `${namespace}:${name}`;
/// }
/// ```
fn freeform<R: Read + Seek>(
    source: &mut R,
    entry: &Body<'_>,
) -> io::Result<String> {
    // Read the namespace and field name child boxes.
    let namespace = component(source, entry, b"mean")?;
    let name = component(source, entry, b"name")?;
    // A missing namespace leaves just the field name.
    if namespace.is_empty() {
        return Ok(name);
    }
    // `format!` joins the non-empty namespace and name with a colon.
    return Ok(format!("{namespace}:{name}"));
}

/// What:
///     `read` reads one `meta` box's metadata list and adds its tags and pictures to `facts`.
///     `source` is the source for child headers and data reads,
///     `metadata` is the `meta` box body,
///     and `facts` receives rows.
/// Why:
///     A `meta` box begins with a FullBox word and can hold `keys` and `ilst` children.
///     Key-indexed entries resolve their binary atom name through the `keys` list,
///     while ordinary entries keep their four-byte name or freeform key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTags(source: ReadSeek, metadata: Body, facts: AudioFileFacts): void {
///   metadata.skip(4);
///   const list = metadata.child(source, 'ilst');
///   if (!list) return;
///   const keys = metadata.child(source, 'keys')?.data(...) ?? [];
///   for (const [name, entry] of list.next()) { /* resolve key, read data children */ }
/// }
/// ```
pub(super) fn read<R: Read + Seek>(
    source: &mut R,
    mut metadata: Body<'_>,
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    // `metadata.skip(FULL)?` skips the `meta` box's FullBox word before its children.
    metadata.skip(FULL)?;
    // `metadata.child(source, b"ilst")?` finds the metadata item list; a meta box without one has no tags.
    let Some(mut list) = metadata.child(source, b"ilst")? else {
        return Ok(());
    };
    // What:
    //     `metadata.child(source, b"keys")?` finds the optional key table.
    //     `table.data(source, MAX_TAG_TEXT_BYTES)?` reads its bounded bytes,
    //     and `names(...)?` parses the key list.
    //     Without a table the key list is an empty `Vec::new()`,
    //     which has the same type as the parsed list.
    // Why:
    //     Key-indexed entries cannot resolve their names without this table,
    //     while ordinary iTunes files omit it entirely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = metadata.child(source, 'keys');
    // const keys = table ? names(table.data(source, MAX_TAG_TEXT_BYTES)) : [];
    // ```
    let keys = if let Some(table) = metadata.child(source, b"keys")? {
        names(&table.data(source, MAX_TAG_TEXT_BYTES)?)?
    } else {
        Vec::new()
    };
    // Walk each item entry in the metadata list.
    while let Some((name, mut entry)) = list.next(source)? {
        // `u32::from_be_bytes(name)` reads the four-byte item type as a one-based key index candidate.
        let number = u32::from_be_bytes(name);
        // Resolve the item name into a display key:
        // freeform `----` items join mean and name,
        // `©enc` maps to ENCODEDBY,
        // numeric item types select a key by one-based index,
        // and every other four-character atom becomes its four characters.
        let key = if &name == b"----" {
            freeform(source, &entry)?
        } else if &name == b"\xa9enc" {
            String::from("ENCODEDBY")
        } else {
            // `number.checked_sub(1)` converts the one-based index to zero-based.
            let candidate = if let Some(index) = number.checked_sub(1) {
                keys.get(index as usize)
            } else {
                None
            };
            // Use the key table entry when the one-based index found one.
            if let Some(indexed) = candidate {
                indexed.clone()
            } else {
                // Build the fallback key from the four atom bytes one character at a time.
                let mut fallback = String::new();
                for &byte in &name {
                    fallback.push(char::from(byte));
                }
                fallback
            }
        };
        // Cover art may be larger than text, so it uses the visual limit while every other value uses the text limit.
        let limit = if &name == b"covr" {
            VISUAL_BYTES_LIMIT
        } else {
            MAX_TAG_TEXT_BYTES
        };
        // Walk the item's `data` children.
        while let Some((kind, data)) = entry.next(source)? {
            // Only a `data` child within the limit plus its header is a value.
            if &kind != b"data" || data.len() > (limit + DATA_HEADER) as u64 {
                continue;
            }
            // `data.data(source, limit + DATA_HEADER)?` reads the bounded box body.
            let bytes = data.data(source, limit + DATA_HEADER)?;
            // `value(facts, &name, &key, &bytes)?` interprets the value and adds its row or picture.
            value(facts, &name, &key, &bytes)?;
        }
    }
    // `Ok(())` reports the whole metadata list was read.
    return Ok(());
}
