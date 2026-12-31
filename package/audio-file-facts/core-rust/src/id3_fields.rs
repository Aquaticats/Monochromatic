// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     ID3v2.2,
//!     v2.3 and v2.4 frame interpretation.
//!     It decodes text encodings,
//!     TXXX and WXXX custom fields,
//!     COMM and USLT comments,
//!     APIC and PIC pictures,
//!     POPM ratings,
//!     PCNT play counters and CHAP chapters.
//! Why:
//!     The framing in `id3v2.rs` decides where each frame ends and unwraps its bytes.
//!     This file turns one validated frame into the typed tag records and picture facts
//!     that File details shows.
//!     The interpretation is adapted from FFmpeg n9.1 libavformat/id3v2.c,
//!     copyright 2003 Fabrice Bellard.
//!     Raw frame sizes,
//!     text encodings and the CHAP fields follow the ID3 specifications.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function collect(version: number, key: string, data: Uint8Array, facts: AudioFileFacts, budget: { remaining: number }): void { /* ... */ }
//! ```

/// What:
///     `super::frames` is the frame walker from the parent `id3v2` module.
///     It parses consecutive frame headers and hands each decoded payload to a callback.
/// Why:
///     A CHAP chapter stores its title as a TIT2 subframe in the same layout as top-level frames,
///     so this file reuses the parent's frame walker instead of parsing subframes again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { frames } from './id3v2.rs';
/// ```
use super::frames;
/// What:
///     `crate` names this package's own library.
///     From it this file imports `ChapterFacts` for chapter records,
///     `genre` for TCON numeric genre names,
///     `add_picture` for picture facts,
///     `AudioFileFacts` for the result record,
///     and `add_described` plus `add_text` for tag records.
/// Why:
///     Every interpreted frame either adds a text record,
///     adds a described subfield,
///     adds a picture fact or pushes a chapter.
///     Those helpers apply the shared record limits and standard tag meanings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChapterFacts } from './chapter_facts.rs';
/// import { genre } from './id3v1.rs';
/// import { addPicture } from './picture_facts.rs';
/// import type { AudioFileFacts } from './public_types.rs';
/// import { addDescribed, addText } from './tags.rs';
/// ```
use crate::{
    chapter_facts::ChapterFacts,
    id3v1::genre,
    picture_facts::add_picture,
    public_types::AudioFileFacts,
    tags::{
        add_described,
        add_text,
    },
};

/// What:
///     `latin` decodes bytes as ISO-8859-1 text.
///     `bytes: &[u8]` is a borrowed byte slice.
///     It returns an owned `String` because the byte values become UTF-8 text that needs a new buffer.
/// Why:
///     ID3v2 encoding zero and all URL frames use ISO-8859-1,
///     where each byte's numeric value is the character's Unicode code point.
///     Decoding byte by byte keeps every value,
///     unlike a UTF-8 decode that would reject or replace bytes above 127.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function latin(bytes: Uint8Array): string {
///   return Array.from(bytes, (byte) => String.fromCharCode(byte)).join('');
/// }
/// ```
pub(super) fn latin(bytes: &[u8]) -> String {
    // `iter` borrows each byte, `copied` copies it out, `char::from` maps the u8 to its code point, and `collect` builds the String.
    return bytes.iter().copied().map(char::from).collect();
}

/// What:
///     `Utf16CodeUnits<'a>` iterates the two-byte UTF-16 code units of a borrowed byte slice.
///     `rest: &'a [u8]` is the remaining bytes to read;
///     `'a` is the lifetime during which the slice stays borrowed.
///     `little_endian: bool` chooses little-endian when true and big-endian when false.
/// Why:
///     ID3v2 stores UTF-16 text as a byte stream in either byte order.
///     An iterator lets `char::decode_utf16` handle surrogate pairs and replacement characters,
///     while this struct reads each unit in the chosen order without a closure.
///     A trailing odd byte is ignored because no complete code unit exists for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Utf16CodeUnits {
///   constructor(private rest: Uint8Array, private littleEndian: boolean) {}
///   *[Symbol.iterator](): Generator<number> { /* read pairs until fewer than 2 bytes remain */ }
/// }
/// ```
struct Utf16CodeUnits<'a> {
    /// What:
    ///     `rest: &'a [u8]` is the borrowed bytes not yet read as code units.
    /// Why:
    ///     Each call to `next` takes two bytes from the front so the iterator advances through the slice.
    rest: &'a [u8],
    /// What:
    ///     `little_endian: bool` says whether each pair is little-endian.
    /// Why:
    ///     One UTF-16 value can switch byte order through a mark,
    ///     and the iterator needs to apply that chosen order to every pair.
    little_endian: bool,
}

/// What:
///     The `impl<'a> Iterator for Utf16CodeUnits<'a>` block makes the UTF-16 reader a standard iterator.
/// Why:
///     `char::decode_utf16` accepts any iterator of `u16` code units,
///     so implementing `Iterator` lets the standard decoder handle surrogates for this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Utf16CodeUnits implements Iterable<number>.
/// ```
impl<'a> Iterator for Utf16CodeUnits<'a> {
    /// What:
    ///     `type Item = u16` declares that this iterator yields one 16-bit code unit.
    /// Why:
    ///     A UTF-16 character is made of one or two such units,
    ///     and `char::decode_utf16` combines them into characters.
    type Item = u16;

    /// What:
    ///     `next` returns the next code unit in the chosen byte order or `None` when fewer than two bytes remain.
    /// Why:
    ///     The iterator must stop cleanly at the end of the slice and drop an odd trailing byte.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// next(): number | undefined {
    ///   if (this.rest.length < 2) return undefined;
    ///   const pair = this.rest.subarray(0, 2);
    ///   this.rest = this.rest.subarray(2);
    ///   return readUint16(pair, this.littleEndian);
    /// }
    /// ```
    fn next(&mut self) -> Option<u16> {
        // What: `split_at_checked(2)?` calls the method that returns `Some((first, rest))` with at least two bytes or `None` otherwise.
        // `?` is Rust's early-return operator on `Option`: on `None` it returns `None` from this function, otherwise it unwraps the pair.
        // Why: an iterator reports exhaustion by returning `None`, so fewer than two remaining bytes must end this iterator at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const split = this.rest.length >= 2 ? [this.rest.subarray(0, 2), this.rest.subarray(2)] : undefined;
        // if (split === undefined) return undefined;
        // const [first, rest] = split;
        // ```
        let (first, rest) = self.rest.split_at_checked(2)?;
        // Keep the remaining bytes for the next call.
        self.rest = rest;
        // Copy the two bytes into a fixed array for the endian decoder.
        let pair = [first[0], first[1]];
        // Decode in the selected byte order.
        if self.little_endian {
            return Some(u16::from_le_bytes(pair));
        }
        return Some(u16::from_be_bytes(pair));
    }
}

/// What:
///     `text` decodes one ID3v2 text value according to its encoding byte.
///     `encoding: u8` is the frame's first byte:
///     zero for ISO-8859-1,
///     one for UTF-16 with a byte order mark,
///     two for UTF-16 big-endian without a mark,
///     and three for UTF-8.
///     `bytes: &[u8]` is the borrowed encoded text.
///     `little: bool` is the byte order to use for UTF-16 without its own mark,
///     preserving the order of an earlier value in the same frame.
///     The returned `String` is owned display text.
/// Why:
///     ID3v2.4 section 4 allows four encodings,
///     and a v2.4 text frame may hold several zero-separated values.
///     An encoding byte of one permits a byte order mark,
///     and the next value in the same frame may omit a second mark,
///     so the previous value's byte order is passed in through `little`.
///     Malformed UTF-8 and unpaired UTF-16 surrogates become replacement characters
///     so one bad character does not discard the rest of the tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function text(encoding: number, bytes: Uint8Array, little: boolean): string {
///   switch (encoding) {
///     case 0: return latin(bytes);
///     case 3: return new TextDecoder('utf-8').decode(bytes).replace(/\0+$/, '');
///     case 1:
///     case 2: {
///       const [body, le] = stripBom(bytes) ?? [bytes, little];
///       return decodeUtf16(body, le).replace(/\0+$/, '');
///     }
///     default: return '';
///   }
/// }
/// ```
fn text(
    encoding: u8,
    bytes: &[u8],
    little: bool,
) -> String {
    // `match` picks the decoder for the four ID3 text encodings.
    let decoded = match encoding {
        // Encoding zero is ISO-8859-1.
        0 => latin(bytes),
        // Encoding three is UTF-8; malformed bytes become replacement characters and the result is owned.
        3 => String::from_utf8_lossy(bytes).into_owned(),
        // Encodings one and two are UTF-16, with a byte order mark optionally present.
        1 | 2 => {
            // Strip a byte order mark when present and record its order; otherwise keep the passed order.
            let (body, le) = if let Some(rest) = bytes.strip_prefix(&[0xff, 0xfe]) {
                (rest, true)
            } else if let Some(rest) = bytes.strip_prefix(&[0xfe, 0xff]) {
                (rest, false)
            } else {
                (bytes, little)
            };
            // Build an iterator over the body's UTF-16 code units in the selected byte order.
            let units = Utf16CodeUnits {
                rest: body,
                little_endian: le,
            };
            // Start an empty owned string for the decoded characters.
            let mut decoded_utf16 = String::new();
            // `decode_utf16` turns code units into characters; an unpaired surrogate yields an error.
            for unit in char::decode_utf16(units) {
                // A valid character is pushed as decoded.
                if let Ok(character) = unit {
                    decoded_utf16.push(character);
                    continue;
                }
                // An unpaired surrogate becomes the Unicode replacement character.
                decoded_utf16.push(char::REPLACEMENT_CHARACTER);
            }
            // The loop filled the owned string for this encoding arm.
            decoded_utf16
        }
        // An unknown encoding byte yields no text rather than an error that would drop the tag.
        _ => return String::new(),
    };
    // A text value may end with NUL code points; `trim_end_matches` borrows the trimmed slice and `to_string` copies it.
    return decoded.trim_end_matches('\0').to_string();
}

/// What:
///     `split` cuts a string field at its first zero code point and returns the two sides.
///     `encoding: u8` decides whether a code unit is one byte or two.
///     `bytes: &[u8]` is the borrowed frame bytes.
///     It returns a pair of borrowed slices:
///     the first is the text before the terminator and the second is everything after it.
///     When no terminator exists the whole slice is the first part and the second is empty.
/// Why:
///     ID3v2 separates a description or MIME type from the next field by a zero code point.
///     A UTF-16 character often contains a zero byte without ending the text,
///     so the search must step in two-byte units for encodings one and two.
///     Returning borrowed slices avoids copying the remaining picture bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function split(encoding: number, bytes: Uint8Array): [Uint8Array, Uint8Array] {
///   const width = encoding === 1 || encoding === 2 ? 2 : 1;
///   for (let i = 0; i + width <= bytes.length; i += width) {
///     if (bytes.subarray(i, i + width).every((b) => b === 0)) {
///       return [bytes.subarray(0, i), bytes.subarray(i + width)];
///     }
///   }
///   return [bytes, new Uint8Array(0)];
/// }
/// ```
fn split(
    encoding: u8,
    bytes: &[u8],
) -> (&[u8], &[u8]) {
    // UTF-16 encodings use two-byte code units; the others use one byte.
    let width = if matches!(encoding, 1 | 2) { 2 } else { 1 };
    // Walk whole code units in order and stop at the first unit whose bytes are all zero.
    let mut chunk_index = 0;
    let mut terminator = None;
    for part in bytes.chunks_exact(width) {
        // Check every byte of this code unit for zero.
        let mut all_zero = true;
        for byte in part {
            if *byte != 0 {
                all_zero = false;
                break;
            }
        }
        // The first all-zero unit is the terminator; its chunk index is the position.
        if all_zero {
            terminator = Some(chunk_index);
            break;
        }
        chunk_index += 1;
    }
    // No terminator means the whole input is the first field and nothing follows.
    let Some(position) = terminator else {
        return (bytes, &[]);
    };
    // Convert the chunk index back to a byte offset.
    let end = position * width;
    // The second slice starts after the terminator's full width so a UTF-16 zero byte does not leak into it.
    return (&bytes[..end], &bytes[end + width..]);
}

/// What:
///     `picture` interprets an APIC or PIC frame and records the picture's text facts.
///     `data: &[u8]` is the decoded frame body.
///     `short: bool` selects the PIC v2.2 layout when true and the APIC layout otherwise.
///     `facts: &mut AudioFileFacts` receives the picture record.
/// Why:
///     In both layouts the body starts with the text encoding byte,
///     then a media descriptor and one picture-type byte,
///     then a zero-terminated description and the encoded image.
///     PIC spells the media as three characters while APIC spells a zero-terminated MIME type.
///     APIC can also use the special media type `-->` for an external URL,
///     which must never be fetched or stored as a picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function picture(data: Uint8Array, short: boolean, facts: AudioFileFacts): void {
///   const [encoding, bytes] = splitFirst(data);
///   if (encoding === undefined) return;
///   const [media, fields] = short ? splitAt(bytes, 3) : split(0, bytes);
///   const [role, body] = splitFirst(fields);
///   const [, image] = split(encoding, body);
///   const mime = latin(media);
///   if (mime !== '-->') addPicture(facts, image, mime, role);
/// }
/// ```
fn picture(
    data: &[u8],
    short: bool,
    facts: &mut AudioFileFacts,
) {
    // Split off the encoding byte; an empty frame has no picture to read.
    let Some((&encoding, bytes)) = data.split_first() else {
        return;
    };
    // Split the media descriptor from the rest of the fields in the layout this frame version uses.
    let (media, fields) = if short {
        // PIC v2.2 starts with exactly three format characters; a shorter body is malformed.
        let Some(parts) = bytes.split_at_checked(3) else {
            return;
        };
        parts
    } else {
        // APIC uses a zero-terminated Latin-1 MIME type.
        split(0, bytes)
    };
    // The next byte is the picture role code; the rest holds description and image.
    let Some((&role, body)) = fields.split_first() else {
        return;
    };
    // Skip the zero-terminated description in the frame's encoding; `_` discards the description text.
    let (_, image) = split(encoding, body);
    // Convert the media descriptor to display text for the format guess.
    let mime = latin(media);
    // A `-->` media type is an external URL and must never be followed or stored here.
    if mime != "-->" {
        // Record the image facts with its media type and role code.
        add_picture(facts, image, &mime, role);
    }
}

/// What:
///     `collect_title` records the first non-empty TIT2 subframe as a chapter title.
///     `title: &mut Option<String>` is the chapter's title slot.
///     `key: &str` is the borrowed subframe ID.
///     `bytes: &[u8]` is the borrowed decoded subframe payload.
///     `_budget: &mut usize` is unused because a title frame has no nested chapter budget of its own.
/// Why:
///     A CHAP chapter stores its title as a nested TIT2 frame.
///     `frames` calls this named function with its context instead of a closure,
///     and looking only for TIT2 also means a nested CHAP frame is never interpreted recursively.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectTitle(title: { value?: string }, key: string, bytes: Uint8Array, budget: { remaining: number }): void {
///   if (key !== 'TIT2' || title.value !== undefined) return;
///   const [encoding, value] = splitFirst(bytes);
///   if (encoding === undefined) return;
///   const name = text(encoding, value, false);
///   if (name !== '') title.value = name;
/// }
/// ```
fn collect_title(
    title: &mut Option<String>,
    key: &str,
    bytes: &[u8],
    _budget: &mut usize,
) {
    // Only the first TIT2 frame with a text payload can become the chapter title.
    if key == "TIT2"
        && title.is_none()
        && let Some((&encoding, value)) = bytes.split_first()
    {
        // Decode the text payload with the frame's encoding and no external byte order hint.
        let name = text(encoding, value, false);
        // Keep the first non-empty title.
        if !name.is_empty() {
            *title = Some(name);
        }
    }
}

/// What:
///     `chapter` interprets one CHAP frame and pushes the chapter record it describes.
///     `version: u8` is the tag revision used to parse nested subframes.
///     `data: &[u8]` is the decoded CHAP body.
///     `facts: &mut AudioFileFacts` receives the chapter record.
///     `remaining: &mut usize` is the shared decompression budget for nested subframes.
/// Why:
///     A CHAP body starts with a zero-terminated element ID,
///     followed by four big-endian 32-bit values:
///     the start time and end time in milliseconds,
///     then the start and end byte offsets.
///     File details needs only the start time and the nested TIT2 title.
///     Looking only for TIT2 also means a nested CHAP frame is never interpreted recursively.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chapter(version: number, data: Uint8Array, facts: AudioFileFacts, budget: { remaining: number }): void {
///   const [, body] = split(0, data);
///   const [positions, subframes] = splitAt(body, 16) ?? return;
///   const start = readU32BE(positions, 0);
///   const title: { value?: string } = {};
///   frames(version, subframes, false, budget, title, collectTitle);
///   facts.chapters.push({ startSecs: start / 1000, title });
/// }
/// ```
fn chapter(
    version: u8,
    data: &[u8],
    facts: &mut AudioFileFacts,
    remaining: &mut usize,
) {
    // Drop the zero-terminated element ID at the start of the CHAP body.
    let (_, body) = split(0, data);
    // The next sixteen bytes are four 32-bit position values; a shorter body is malformed.
    let Some((positions, subframes)) = body.split_at_checked(16) else {
        return;
    };
    // The first four bytes are the start time in milliseconds, read as big-endian.
    let start = u32::from_be_bytes(positions[..4].try_into().expect("CHAP timestamp"));
    // `title` starts absent and takes the first non-empty TIT2 subframe value.
    let mut title = None;
    // Walk the nested frames looking only for a title; an empty unsync flag matches the parent's handling.
    frames(
        version,
        subframes,
        false,
        remaining,
        &mut title,
        collect_title,
    );
    // Convert the millisecond start to seconds and push the chapter record.
    facts.chapters.push(ChapterFacts {
        start_secs: f64::from(start) / 1000.0,
        title,
    });
}

/// What:
///     `text_frame` interprets a text frame or a described comment frame into tag records.
///     `key: &str` is the four-character frame ID.
///     `payload: &[u8]` is the decoded frame body.
///     `facts: &mut AudioFileFacts` receives the records through its tag list.
/// Why:
///     ID3v2 text frames share one layout:
///     an encoding byte followed by encoded text.
///     TXXX and WXXX add a zero-terminated description before the value,
///     and WXXX's value is a Latin-1 URL regardless of the description's encoding.
///     COMM and USLT add a three-byte language code before the description and value.
///     TCON may carry a parenthesized numeric genre index,
///     which maps through the shared ID3v1 genre table.
///     A single text frame can hold several NUL-separated values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textFrame(key: string, payload: Uint8Array, facts: AudioFileFacts): void {
///   const [encoding, data] = splitFirst(payload);
///   if (encoding === undefined) return;
///   const little = encoding === 1 && startsWith(data, [0xff, 0xfe]);
///   const tags = facts.tagRecords;
///   if (key === 'TXXX' || key === 'WXXX') { /* description + value */ }
///   else if (key === 'COMM' || key === 'USLT') { /* language + description + value */ }
///   else { /* possibly multi-value text and TCON genre lookup */ }
/// }
/// ```
fn text_frame(
    key: &str,
    payload: &[u8],
    facts: &mut AudioFileFacts,
) {
    // Split off the encoding byte; an empty frame yields nothing.
    let Some((&encoding, data)) = payload.split_first() else {
        return;
    };
    // A UTF-16 little-endian BOM at the start sets the byte order for the following value.
    let little = encoding == 1 && data.starts_with(&[0xff, 0xfe]);
    // Borrow the record list from the facts record for the helper calls below.
    let tags = &mut facts.tag_records;
    // `match` selects the layout for the frame kind.
    match key {
        // Custom text and URL frames store a description before the value.
        "TXXX" | "WXXX" => {
            // Split the zero-terminated description from the value bytes.
            let (name, value) = split(encoding, data);
            // Decode the description with the frame's encoding and byte order.
            let label = text(encoding, name, little);
            // WXXX always stores its URL in Latin-1; TXXX decodes its value with the frame encoding.
            let content = if key == "WXXX" {
                latin(value)
            } else {
                text(encoding, value, little)
            };
            // Record the pair under the decoded description as label.
            add_text(tags, &label, &content);
        }
        // Comments and unsynchronised lyrics begin with a three-byte ISO-639-2 language code.
        "COMM" | "USLT" => {
            // Skip the language code; a frame shorter than three bytes is malformed.
            let Some(rest) = data.get(3..) else {
                return;
            };
            // Split the description from the text after the language code.
            let (name, value) = split(encoding, rest);
            // The description is decoded without a byte order hint.
            let label = text(encoding, name, false);
            // The three language letters are Latin-1 ASCII.
            let language = latin(&data[..3]);
            // Preserve a little-endian BOM from the description when the value omitted a second mark.
            let content = text(encoding, value, name.starts_with(&[0xff, 0xfe]));
            // Record the frame with its language and short description as subfields.
            add_described(
                tags,
                key,
                &content,
                &[("LANGUAGE", &language), ("SHORT_DESCRIPTION", &label)],
            );
        }
        // Every other text frame holds one or more encoded values.
        _ => {
            // Decode the whole value with the frame encoding and byte order.
            let content = text(encoding, data, little);
            // ID3v2.4 allows several values separated by a NUL character.
            for value in content.split('\0') {
                // A TCON genre value may be a parenthesized ID3v1 genre index such as "(17)".
                if key == "TCON" {
                    // Strip one opening and one closing parenthesis before trying a numeric index.
                    let numeric = value.trim_start_matches('(').trim_end_matches(')');
                    // Parse as u8 and look up the shared genre name; a non-number or unknown index falls through.
                    if let Some(name) = numeric.parse::<u8>().ok().and_then(genre) {
                        // Record the named genre as the Genre row.
                        add_text(tags, "GENRE", name);
                        continue;
                    }
                }
                // Otherwise record the value under the frame's own key.
                add_text(tags, key, value);
            }
        }
    }
}

/// What:
///     `collect` interprets one validated ID3v2 frame and adds its facts to the result record.
///     `version: u8` is the tag revision.
///     `key: &str` is the frame ID from the framing layer.
///     `data: &[u8]` is the decoded frame payload.
///     `facts: &mut AudioFileFacts` receives every record the frame produces.
///     `remaining: &mut usize` is the shared decompression budget for nested CHAP frames.
///     It returns nothing.
/// Why:
///     v2.2 uses three-character frame IDs while v2.3 and v2.4 use four-character IDs for the same fields.
///     Expanding the v2.2 IDs first lets one match handle all revisions.
///     URLs and text frames take different decoders,
///     pictures become picture facts,
///     and unknown binary frames are summarized by length so no raw artwork is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collect(version: number, key: string, data: Uint8Array, facts: AudioFileFacts, budget: { remaining: number }): void {
///   const id = V22_TO_V24[key] ?? key;
///   if (id === 'PIC' || id === 'APIC') picture(data, id === 'PIC', facts);
///   else if (id === 'CHAP') chapter(version, data, facts, budget);
///   else if (id === 'POPM') addRating(data, facts);
///   else if (id === 'PCNT') addPlayCounter(data, facts);
///   else if (id === 'WXXX' || id === 'COMM' || id === 'USLT') textFrame(id, data, facts);
///   else if (id.startsWith('T')) textFrame(id, data, facts);
///   else if (id.startsWith('W')) addText(facts.tagRecords, id, latin(data));
///   else addText(facts.tagRecords, id, `${data.length} bytes`);
/// }
/// ```
pub(super) fn collect(
    version: u8,
    key: &str,
    data: &[u8],
    facts: &mut AudioFileFacts,
    remaining: &mut usize,
) {
    // Map each v2.2 three-character frame ID to its v2.3 and v2.4 spelling; unknown IDs keep their own key.
    let id = match key {
        "TT2" => "TIT2",
        "TT1" => "TIT1",
        "TT3" => "TIT3",
        "TP1" => "TPE1",
        "TP2" => "TPE2",
        "TP3" => "TPE3",
        "TP4" => "TPE4",
        "TAL" => "TALB",
        "TRK" => "TRCK",
        "TPA" => "TPOS",
        "TYE" => "TYER",
        "TEN" => "TENC",
        "TSS" => "TSSE",
        "TCM" => "TCOM",
        "TCO" => "TCON",
        "TXT" => "TEXT",
        "TXX" => "TXXX",
        "WXX" => "WXXX",
        "COM" => "COMM",
        "ULT" => "USLT",
        "TBP" => "TBPM",
        "TCR" => "TCOP",
        "TLA" => "TLAN",
        "TPB" => "TPUB",
        "TSR" => "TSRC",
        "POP" => "POPM",
        "CNT" => "PCNT",
        // A frame ID with no v2.2 alias, or a four-character ID, stays as given.
        _ => key,
    };
    // `match` dispatches on the expanded frame ID.
    match id {
        // Pictures use the short or the full layout depending on which ID appeared.
        "PIC" | "APIC" => picture(data, id == "PIC", facts),
        // Chapters carry a start time and nested title.
        "CHAP" => chapter(version, data, facts, remaining),
        // Popularimeter: a zero-terminated email then a one-byte rating from zero to 255.
        "POPM" => {
            // Drop the email and take the bytes starting at the rating byte.
            let (_, rating) = split(0, data);
            // A missing rating byte means the frame is malformed.
            if let Some(mark) = rating.first() {
                // Scale 255 to 100 percent with half-up rounding: (mark * 100 + 127) / 255.
                let percent = (u32::from(*mark) * 100 + 127) / 255;
                // Record the percentage as the Rating row.
                add_text(&mut facts.tag_records, "RATING", &percent.to_string());
            }
        }
        // Play counter: a big-endian unsigned integer of at most eight bytes.
        "PCNT" => {
            // Ignore a counter longer than eight bytes because it cannot fit u64.
            if data.len() <= 8 {
                // Build the big-endian count one byte at a time.
                let mut count = 0u64;
                for byte in data {
                    // Shift the accumulated value left one byte and add this byte.
                    count = (count << 8) | u64::from(*byte);
                }
                // Record the decimal count as the Play counter row.
                add_text(&mut facts.tag_records, "PLAY_COUNTER", &count.to_string());
            }
        }
        // Described frames behave like text frames with a description or language prefix.
        "WXXX" | "COMM" | "USLT" => text_frame(id, data, facts),
        // Every remaining frame whose ID starts with T is a text frame.
        _ if id.starts_with('T') => text_frame(id, data, facts),
        // A URL frame with no description holds a plain Latin-1 URL.
        _ if id.starts_with('W') => add_text(&mut facts.tag_records, id, &latin(data)),
        // Any other frame is binary to this reader; only its byte length is shown.
        _ => add_text(
            &mut facts.tag_records,
            id,
            &crate::words::raw_value_text(&crate::words::RawValue::from(data)),
        ),
    }
}
