// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Read Nero chapter lists and QuickTime text-track chapters from an MP4 file.
//!     A `chpl` box stores a versioned list of start ticks and title strings,
//!     while a QuickTime chapter track stores one timed text sample per chapter.
//! Why:
//!     Adapted 2026-12-31 from FFmpeg n9.1 `libavformat/mov.c` `mov_read_chpl` and `mov_read_chapters`,
//!     Copyright (c) 2001 Fabrice Bellard and 2009 Baptiste Coudurier.
//!     Original licence LGPL-2.1-or-later.
//!     Both encodings are read without decoding sound,
//!     and a general subtitle track is never presented as the chapter list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function list(data: Uint8Array, chapters: ChapterFacts[]): void;
//! export function textTrack(source: ReadSeek, information: Body, rate: number, media: Range, chapters: ChapterFacts[]): void;
//! ```

/// What:
///     `super` names the parent MP4 module.
///     From it this file imports `Body` for box payloads,
///     `invalid` for malformed chapter data,
///     and `tags::utf16` for UTF-16 chapter titles.
/// Why:
///     Chapter parsing walks the same box bodies and shares the UTF-16 decoder with the tag reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Body } from './mp4_body.ts';
/// import { invalid } from './mp4.ts';
/// import { utf16 } from './mp4_tags.ts';
/// ```
use super::{
    body::Body,
    invalid,
    tags::utf16,
};
/// What:
///     `crate` names this package's own library modules.
///     From it this file imports `ChapterFacts` for chapter rows,
///     the shared record limit `MAX_TAG_RECORDS`,
///     the tag text limit `MAX_TAG_TEXT_BYTES`,
///     and `clean_text` to drop control characters from display text.
/// Why:
///     Chapter rows and their titles obey the same record cap and cleaning as the rest of File details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChapterFacts } from './chapter_facts.ts';
/// import { MAX_TAG_RECORDS, MAX_TAG_TEXT_BYTES } from './tags.ts';
/// import { cleanText } from './words.ts';
/// ```
use crate::{
    chapter_facts::ChapterFacts,
    tags::{
        MAX_TAG_RECORDS,
        MAX_TAG_TEXT_BYTES,
    },
    words::clean_text,
};
/// What:
///     `monochromatic_audio_decode::mp4` provides the bounded box helpers `child`,
///     `field` and `word`,
///     and `text_samples` to list timed text samples from a sample table.
/// Why:
///     Chapter boxes and sample tables are read with the same ISO bounds as playback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { boxes, textSamples } from '../../../audio-decode/core-rust/src/mp4.ts';
/// ```
use monochromatic_audio_decode::mp4::{
    boxes::{
        child,
        field,
        word,
    },
    text_samples,
};
/// What:
///     `std::io` provides `io::Result` and `io::Error`,
///     `Read` yields bytes and `Seek` moves the cursor.
///     `std::ops::Range<u64>` is a half-open byte range with `start` and `end`.
/// Why:
///     A text track locates its samples by file byte ranges,
///     and a malformed chapter returns an `io::Error`.
///     In TypeScript,
///     a `{ start: bigint; end: bigint }` object and a thrown `Error` play those roles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: { start: bigint; end: bigint } for byte ranges, Error for failures.
/// ```
use std::{
    io::{
        self,
        Read,
        Seek,
    },
    ops::Range,
};

/// What:
///     `title` decodes one chapter title from its stored bytes and drops control characters.
///     `bytes` is the title payload,
///     and the result is `Option<String>`:
///     `Some(title)` is a non-empty cleaned title and `None` means the title was empty or blank.
/// Why:
///     QuickTime chapter titles may be UTF-16BE or UTF-16LE with a byte-order mark,
///     or plain UTF-8 without one.
///     A blank title must stay absent so the chapter row shows no invented text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function title(bytes: Uint8Array): string | undefined {
///   const decoded = startsWith(bytes, [0xfe, 0xff]) ? utf16(bytes.subarray(2), false)
///     : startsWith(bytes, [0xff, 0xfe]) ? utf16(bytes.subarray(2), true)
///     : new TextDecoder().decode(bytes);
///   const text = cleanText(decoded);
///   return text.length > 0 ? text : undefined;
/// }
/// ```
fn title(bytes: &[u8]) -> Option<String> {
    // `match bytes` detects the two UTF-16 byte-order marks and otherwise decodes as UTF-8 lossily.
    let decoded = match bytes {
        // A big-endian BOM means the rest is UTF-16BE.
        [0xfe, 0xff, rest @ ..] => utf16(rest, false),
        // A little-endian BOM means the rest is UTF-16LE.
        [0xff, 0xfe, rest @ ..] => utf16(rest, true),
        // No BOM: decode as UTF-8 and replace invalid bytes.
        _ => String::from_utf8_lossy(bytes).into_owned(),
    };
    // `clean_text(&decoded)` drops control characters while keeping line breaks.
    let text = clean_text(&decoded);
    // `then_some(text)` returns `Some(text)` when non-empty and `None` when empty.
    return (!text.is_empty()).then_some(text);
}

/// What:
///     `list` parses one Nero `chpl` box and appends its chapters.
///     `data` is the box body starting at its FullBox version byte,
///     and `chapters` receives the chapter rows.
/// Why:
///     Version one adds a four-byte reserved word before the one-byte chapter count,
///     while both versions use 100-nanosecond ticks and a one-byte title length per chapter.
///     Stopping at the shared record cap keeps a large list bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function list(data: Uint8Array, chapters: ChapterFacts[]): void {
///   const at = data[0] === 0 ? 4 : 8;
///   const count = data[at];
///   let remaining = data.subarray(at + 1);
///   for (let i = 0; i < count; i += 1) { /* read ticks, title length and title */ }
/// }
/// ```
pub(super) fn list(
    data: &[u8],
    chapters: &mut Vec<ChapterFacts>,
) -> io::Result<()> {
    // Nero ticks are 100-nanosecond units, so ten million ticks make one second.
    /// What:
    ///     `TICKS_PER_SECOND` is the number of 100-nanosecond Nero chapter ticks in one second.
    /// Why:
    ///     Dividing the stored tick count by this constant gives chapter seconds.
    const TICKS_PER_SECOND: f64 = 10_000_000.0;
    // What:
    //     `at` is the offset of the one-byte chapter count in `data`.
    //     `data.first() == Some(&0)` checks for version zero,
    //     where the count follows the four-byte FullBox word;
    //     version one adds four reserved bytes, so the count sits at offset eight.
    // Why:
    //     The two Nero versions differ only by that reserved word before the count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = data[0] === 0 ? 4 : 8;
    // ```
    let at = if data.first() == Some(&0) {
        size_of::<u32>()
    } else {
        size_of::<u64>()
    };
    // `field::<1>(data, at)?[0]` reads the one-byte chapter count at `at`.
    let count = field::<1>(data, at)?[0];
    // `&data[at + 1..]` is the remaining chapter record bytes.
    let mut remaining = &data[at + 1..];
    // Read at most `count` records and at most the shared record cap.
    for _ in 0..count {
        if chapters.len() >= MAX_TAG_RECORDS {
            break;
        }
        // `field(remaining, 0)?` reads the eight-byte big-endian tick count at the record start.
        let ticks = u64::from_be_bytes(field(remaining, 0)?);
        // `field::<1>(remaining, size_of::<u64>())?[0]` reads the one-byte title length after the ticks.
        let length = field::<1>(remaining, size_of::<u64>())?[0] as usize;
        // `split_at_checked(length)` returns `Some((bytes, tail))` only when the full title is present.
        // A truncated title reports the fixed invalid-data error.
        let Some((bytes, tail)) = remaining[size_of::<u64>() + 1..].split_at_checked(length) else {
            return Err(invalid("truncated MP4 chapter title"));
        };
        // Continue with the remaining bytes after this title.
        remaining = tail;
        // `ticks as f64 / TICKS_PER_SECOND` converts 100-nanosecond ticks to seconds.
        chapters.push(ChapterFacts {
            start_secs: ticks as f64 / TICKS_PER_SECOND,
            title: title(bytes),
        });
    }
    // `Ok(())` reports that the list was parsed up to its count or the record cap.
    return Ok(());
}

/// What:
///     `text_track` reads chapter titles from a QuickTime text track referenced by a `chap` track reference.
///     `source` is the source for box headers and sample bytes,
///     `information` is the `minf` body of the track,
///     `rate` is the track's media timescale in ticks per second,
///     `media` is the file range of the media data,
///     and `chapters` receives the chapter rows.
/// Why:
///     Read chapter titles only when referenced by a `chap` track reference,
///     because a general subtitle track must never be presented as the chapter list.
///     External references are rejected before dereferencing text packet offsets,
///     and only `text` or `tx3g` sample descriptions are accepted as timed text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textTrack(source: ReadSeek, information: Body, rate: number, media: Range, chapters: ChapterFacts[]): void {
///   // verify an internal dref and text stsd, then read each timed text sample
/// }
/// ```
pub(super) fn text_track<R: Read + Seek>(
    source: &mut R,
    information: Body<'_>,
    rate: u32,
    media: Range<u64>,
    chapters: &mut Vec<ChapterFacts>,
) -> io::Result<()> {
    // A media information box needs a data information box and a data reference box to prove the track is self-contained.
    let Some(dinf) = information.child(source, b"dinf")? else {
        return Ok(());
    };
    let Some(dref) = dinf.child(source, b"dref")? else {
        return Ok(());
    };
    // `dref.data(source, MAX_TAG_TEXT_BYTES)?` reads the bounded data reference table.
    let reference = dref.data(source, MAX_TAG_TEXT_BYTES)?;
    // The table must be version zero with one entry, and its `url ` child must carry the self-contained flag word `1`.
    if word(&reference, 0)? != 0
        || word(&reference, 4)? != 1
        || child(&reference[8..], b"url ")? != Some(&1_u32.to_be_bytes()[..])
    {
        return Ok(());
    }
    // Find the sample table for this text track.
    let Some(table) = information.child(source, b"stbl")? else {
        return Ok(());
    };
    // `table.data(source, MAX_TAG_TEXT_BYTES)?` reads the bounded sample table bytes.
    let index = table.data(source, MAX_TAG_TEXT_BYTES)?;
    // Find the sample description box inside the sample table.
    let Some(description) = child(&index, b"stsd")? else {
        return Ok(());
    };
    // The sample format sits at bytes 12 to 16 of `stsd`, and a zero timescale cannot turn sample ticks into seconds.
    if !matches!(description.get(12..16), Some(b"text" | b"tx3g")) || rate == 0 {
        return Ok(());
    }
    // `MAX_TAG_RECORDS.saturating_sub(chapters.len())` bounds how many new chapters can still be added.
    let limit = MAX_TAG_RECORDS.saturating_sub(chapters.len());
    // `text_samples(...)` returns the timed text sample records within the media range and limits.
    for sample in text_samples(&index, media, limit, MAX_TAG_TEXT_BYTES)? {
        // `Body::File(sample.data)` wraps the sample byte range for bounded reading,
        // and `.data(source, MAX_TAG_TEXT_BYTES)?` reads its bytes.
        let data = Body::File(sample.data).data(source, MAX_TAG_TEXT_BYTES)?;
        // `field(&data, 0)?` reads the two-byte big-endian text length at the sample start.
        let length = u16::from_be_bytes(field(&data, 0)?) as usize;
        // The text follows the length word; `get(..length)` returns `None` when the sample is truncated.
        let Some(value) = data[2..].get(..length) else {
            return Err(invalid("truncated MP4 text sample"));
        };
        // `sample.tick as f64 / f64::from(rate)` converts the sample's media tick into seconds.
        chapters.push(ChapterFacts {
            start_secs: sample.tick as f64 / f64::from(rate),
            title: title(value),
        });
    }
    // `Ok(())` reports that every accepted sample was visited.
    return Ok(());
}
