// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Checked ID3v2 framing for loose MPEG files and RIFF or AIFF chunks.
//!     It reads v2.2,
//!     v2.3 and v2.4 tag headers and frames,
//!     unwraps grouping,
//!     length prefixes,
//!     compression and byte stuffing,
//!     and hands each complete frame payload to the field interpreter.
//! Why:
//!     ID3v2 is the most common tag format on MP3 files,
//!     and the same bytes can appear inside a WAVE or AIFF chunk.
//!     A malformed size must end the tag rather than let one frame consume the next,
//!     and decompression must share one byte budget across the whole read.
//!     The framing is adapted from FFmpeg n9.1 libavformat/id3v2.c,
//!     copyright 2003 Fabrice Bellard.
//!     ID3v2.4 section 4.1 uses seven-bit integers for frame sizes,
//!     while the preceding v2.3 format uses ordinary big-endian lengths inside the tag.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function read(input: ReadSeek, facts: AudioFileFacts): void { /* ... */ }
//! ```

/// What:
///     The `fields` module interprets the payload of one already framed ID3v2 frame.
///     Its `collect` function turns text,
///     URL,
///     picture and chapter frames into tag records and picture facts.
/// Why:
///     Framing decides where a frame starts and ends and how its bytes are unwrapped.
///     Field interpretation needs only the frame name and its final bytes,
///     so it lives in a sibling file with its own explanations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collect } from './id3_fields.rs';
/// ```
#[path = "id3_fields.rs"]
mod fields;
/// What:
///     `crate` names this package's own library.
///     From it this file imports `AudioFileFacts`,
///     the result record the field interpreter fills,
///     `VISUAL_BYTES_LIMIT`,
///     the 16 MiB picture size cap,
///     and `TAG_BYTES_LIMIT`,
///     the 256 KiB text block cap.
/// Why:
///     The frame reader refuses any frame or decompressed payload larger than the shared caps,
///     and it collects everything into the one facts record both apps receive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioFileFacts } from './public_types.rs';
/// import { VISUAL_BYTES_LIMIT } from './reading.rs';
/// import { TAG_BYTES_LIMIT } from './wave_info.rs';
/// ```
use crate::{
    public_types::AudioFileFacts,
    reading::VISUAL_BYTES_LIMIT,
    wave_info::TAG_BYTES_LIMIT,
};
/// What:
///     `std` names the Rust standard library.
///     `Cow<'_, [u8]>` is Rust's copy-on-write byte slice:
///     it holds either a borrowed slice without copying
///     or an owned vector that was freshly built.
///     Its siblings are a plain borrowed slice `&[u8]` and an owned `Vec<u8>`;
///     `Cow` is chosen where most frames need no change but unsynchronised frames need a copy.
///     `io` is the module path used as `io::Result` and `io::Error`.
///     `Read` is the trait for reading bytes,
///     `Seek` is the trait for moving a cursor,
///     and `SeekFrom` names an absolute or relative position.
///     Their siblings are `BufRead` and `Write`;
///     this reader only reads and seeks on the caller's source.
/// Why:
///     Most ID3v2 frames point straight into the tag body and need no copy,
///     while a byte-stuffed or decompressed frame owns a fresh buffer.
///     The reader takes any readable and seekable handle,
///     skips oversized tags by seeking forward and rewinds when the next bytes are not a tag.
///     A malformed length surfaces as an `io::Error` with the `InvalidData` kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const bytes: Uint8Array | { owned: Uint8Array }
/// // Built in, so there is nothing to import: a readable handle and a seek request.
/// ```
use std::{
    borrow::Cow,
    io::{
        self,
        Read,
        Seek,
        SeekFrom,
    },
};

/// What:
///     `HEADER: usize` is the ten-byte fixed ID3v2 tag header length.
///     `usize` is the machine's unsigned memory-sized integer.
///     Its siblings `u32` and `u64` are fixed-width,
///     and `usize` matches the array length and seek offsets below.
/// Why:
///     Every ID3v2 tag starts with `ID3`,
///     a two-byte version,
///     one flags byte and a four-byte syncsafe size.
///     ID3v2.4 can also add a ten-byte footer when the footer flag is set,
///     so the same length skips either fixed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEADER = 10;
/// ```
const HEADER: usize = 10;

/// What:
///     `MAX_BODY: usize` is the largest tag body or decompressed frame payload this reader accepts,
///     the picture limit plus the text block limit.
/// Why:
///     A single ID3 tag may contain both the largest permitted picture and a full block of text,
///     so one picture plus one text block is the largest useful tag.
///     The same figure bounds compressed frames across all revisions and nested chapter titles,
///     which keeps a crafted tag from allocating or decompressing without bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_BODY = VISUAL_BYTES_LIMIT + TAG_BYTES_LIMIT;
/// ```
const MAX_BODY: usize = VISUAL_BYTES_LIMIT + TAG_BYTES_LIMIT;

/// What:
///     `size` decodes a four-byte ID3v2 integer.
///     `bytes: &[u8]` is the borrowed four-byte field.
///     `safe: bool` chooses seven value bits per byte for ID3v2.4 syncsafe integers
///     over ordinary eight-bit big-endian bytes for v2.3 and v2.2.
///     It returns `Option<usize>`:
///     `Some` carries the decoded size and `None` means a high bit was set in a syncsafe field or the value overflowed.
///     `Option<T>` is Rust's `T | undefined`,
///     while its sibling `Result<T, E>` carries an error message instead of absence.
/// Why:
///     ID3v2.4 section 4.1 forbids the top bit in each size byte so a size can never look like a frame sync.
///     Rejecting a set high bit keeps a corrupt size from pointing outside the tag.
///     Checked arithmetic turns an overflowing length into `None` instead of wrapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function size(bytes: Uint8Array, safe: boolean): number | undefined {
///   let n = 0;
///   for (const b of bytes) {
///     if (safe && b >= 128) return undefined;
///     n = n * (safe ? 128 : 256) + b;
///     if (!Number.isSafeInteger(n)) return undefined;
///   }
///   return n;
/// }
/// ```
fn size(
    bytes: &[u8],
    safe: bool,
) -> Option<usize> {
    // Seven bits per byte for a syncsafe integer and eight for the older format.
    let bits = if safe { 7 } else { 8 };
    // `n` accumulates the big-endian value; `usize` is the index and length type callers need.
    let mut n = 0usize;
    // Walk each byte from most significant to least significant.
    for &b in bytes {
        // A syncsafe byte may never have its top bit set.
        if safe && b >= 128 {
            return None;
        }
        // `checked_mul` and `checked_add` return None on overflow; `?` returns that None from the function.
        n = n.checked_mul(1 << bits)?.checked_add(usize::from(b))?;
    }
    // A valid size is always present;
    // the earlier checks already returned None for a high bit or overflow.
    return Some(n);
}

/// What:
///     `resynchronise` removes the zero byte inserted after each `0xff` by ID3v2 unsynchronisation.
///     `bytes: &[u8]` is borrowed tag or frame bytes.
///     It returns `Cow<'_, [u8]>`:
///     the original borrowed slice when no `0xff 0x00` pair exists,
///     or a freshly owned vector with each stuffing zero dropped.
///     `'_` means the output borrows the input for as long as the caller keeps it.
/// Why:
///     ID3v2.3 and v2.4 insert a zero after every `0xff` so a tag cannot imitate a frame sync,
///     and the original bytes must be restored before parsing text or nested frames.
///     Most tags contain no such pair,
///     so borrowing avoids copying the whole tag in the common case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resynchronise(bytes: Uint8Array): Uint8Array {
///   if (!hasPair(bytes, 0xff, 0x00)) return bytes;
///   const out: number[] = [];
///   let previous = 0;
///   for (const byte of bytes) {
///     if (previous !== 0xff || byte !== 0) out.push(byte);
///     previous = byte;
///   }
///   return Uint8Array.from(out);
/// }
/// ```
fn resynchronise(bytes: &[u8]) -> Cow<'_, [u8]> {
    // `windows(2)` yields every adjacent pair; scan for a stuffing pair before allocating.
    let mut has_stuffing = false;
    for pair in bytes.windows(2) {
        // A 0xff followed by zero is the stuffing pair this function removes.
        if pair == [0xff, 0] {
            has_stuffing = true;
            break;
        }
    }
    // If none is ff 00 the bytes can be borrowed unchanged.
    if !has_stuffing {
        return Cow::Borrowed(bytes);
    }
    // Allocate the output with the same capacity as the input in case nothing is dropped.
    let mut output = Vec::with_capacity(bytes.len());
    // Track the previous byte to recognise a stuffing zero after 0xff.
    let mut previous = 0;
    // Copy every byte except a zero that directly follows 0xff.
    for &byte in bytes {
        if previous != 0xff || byte != 0 {
            output.push(byte);
        }
        previous = byte;
    }
    // Hand back the owned clean bytes as a copy-on-write value.
    return Cow::Owned(output);
}

/// What:
///     `payload` unwraps one frame's group ID,
///     length prefix,
///     compression and byte stuffing and returns the bytes the field interpreter reads.
///     `version: u8` selects the v2.2,
///     v2.3 or v2.4 flag layout.
///     `flags: u8` is the frame's second flag byte.
///     `unsync: bool` says the tag header marked all frames unsynchronised.
///     `data: &'input [u8]` is the borrowed raw frame body.
///     `limit: usize` is the largest allowed payload for this frame kind.
///     `remaining: &mut usize` is the shared decompression budget borrowed from the tag reader.
///     It returns `Option<Cow<'input, [u8]>>`:
///     `Some` carries the usable bytes and `None` means the frame is encrypted,
///     too large,
///     malformed or over budget.
/// Why:
///     In v2.3 a compressed frame starts with a four-byte uncompressed length,
///     and a grouped frame starts with a one-byte group ID.
///     In v2.4 a data length indicator adds a four-byte syncsafe length,
///     and a grouping flag adds one group byte.
///     Encryption cannot be read without a key,
///     so that frame is dropped.
///     The bound applies to expanded bytes as well as the declared field,
///     and the shared budget charges every decompression attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function payload(version: number, flags: number, unsync: boolean, data: Uint8Array, limit: number, budget: { remaining: number }): Uint8Array | undefined {
///   const [compressed, skip] = flagLayout(version, flags); // undefined when encrypted
///   const body = data.subarray(skip);
///   if (body.length > limit) return undefined;
///   const original = version === 4 && (unsync || (flags & 2) !== 0) ? resynchronise(body) : body;
///   if (!compressed) return original;
///   if (budget.remaining === 0) return undefined;
///   const available = Math.min(limit, budget.remaining);
///   const output = inflateLimited(original, available + 1);
///   budget.remaining = Math.max(0, budget.remaining - output.length);
///   return output.ok && output.length <= available ? output.bytes : undefined;
/// }
/// ```
fn payload<'input>(
    version: u8,
    flags: u8,
    unsync: bool,
    data: &'input [u8],
    limit: usize,
    remaining: &mut usize,
) -> Option<Cow<'input, [u8]>> {
    // Decode the version's flag bits into whether compression is present and how many prefix bytes to skip.
    let (compressed, skip) = match version {
        // v2.3: compression is 0x80, encryption 0x40, grouping 0x20; encrypted frames are refused.
        3 if flags & 0x40 == 0 => (
            flags & 0x80 != 0,
            4 * usize::from(flags & 0x80 != 0) + usize::from(flags & 0x20 != 0),
        ),
        // v2.4: compression is 0x08, encryption 0x04, grouping 0x40, data length indicator 0x01.
        4 if flags & 0x04 == 0 => (
            flags & 0x08 != 0,
            4 * usize::from(flags & 1 != 0) + usize::from(flags & 0x40 != 0),
        ),
        // v2.2 has no per-frame flag bits.
        2 => (false, 0),
        // An encrypted frame or an unknown revision cannot be read here.
        _ => return None,
    };
    // Cut off the group ID and length prefix; a frame shorter than its own prefix is malformed.
    let body = data.get(skip..)?;
    // Refuse a declared payload larger than this frame kind allows before any copy or decompression.
    if body.len() > limit {
        return None;
    }
    // v2.4 unsynchronisation is applied per frame when either the tag or the frame flag says so.
    let original = if version == 4 && (unsync || flags & 2 != 0) {
        // Remove stuffing zeros; this borrows when no stuff bytes exist.
        resynchronise(body)
    } else {
        // Other frames borrow their bytes directly.
        Cow::Borrowed(body)
    };
    // Uncompressed frames are ready after the possible unsynchronisation step.
    if !compressed {
        return Some(original);
    }
    // Spend the same allowance on successes,
    // oversize frames and malformed streams.
    // A bad checksum after decompression has already cost the work.
    if *remaining == 0 {
        return None;
    }
    // The frame may use at most its own limit and the shared remaining budget.
    let available = limit.min(*remaining);
    // Start an empty owned buffer for the decompressed bytes.
    let mut output = Vec::new();
    // Wrap the original bytes in a zlib decoder, stop after one byte past the allowance, and read to the end.
    let result = flate2::read::ZlibDecoder::new(original.as_ref())
        .take(available as u64 + 1)
        .read_to_end(&mut output);
    // Charge the bytes actually produced even if the stream later fails its checksum.
    *remaining = remaining.saturating_sub(output.len());
    // A damaged compressed frame is dropped instead of failing the whole tag,
    // so a zlib error returns None here.
    result.ok()?;
    // Accept only output within the allowance, wrapped as owned copy-on-write bytes.
    return (output.len() <= available).then_some(Cow::Owned(output));
}

/// What:
///     `frames` parses consecutive frame headers from one tag body or chapter subframe block.
///     `version: u8` selects the six-byte v2.2 header or the ten-byte v2.3 and v2.4 header.
///     `mut bytes: &[u8]` is the remaining borrowed body slice.
///     `unsync: bool` tells `payload` whether the tag-level unsynchronisation flag is set.
///     `remaining: &mut usize` is the shared decompression budget.
///     `context: &mut C` is the caller's mutable state passed through unchanged.
///     `emit: impl FnMut(&mut C, &str, &[u8], &mut usize)` is a named function called for each readable frame with the context,
///     the frame key,
///     decoded bytes and the budget.
///     It returns nothing,
///     and it is not a closure.
///     The caller's named function inlines into this loop.
///     Its siblings are a function pointer and a boxed trait object;
///     this bound keeps the call direct and avoids a heap allocation.
/// Why:
///     One framing loop serves both whole-tag frames and the nested frames inside a CHAP chapter,
///     while the two callers do different things with each frame.
///     Passing state and a named function lets them share this parser without duplicating its bounds checks or writing a closure.
///     `C` is the one generic type parameter naming the caller's context type.
///     A malformed ID,
///     size or truncated body ends the tag here.
///     Frame data never extends into a following packet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function frames<C>(version: number, bytes: Uint8Array, unsync: boolean, budget: { remaining: number }, context: C, emit: (context: C, key: string, body: Uint8Array) => void): void {
///   const [idBytes, header] = version === 2 ? [3, 6] : [4, 10];
///   while (bytes.length >= header) {
///     const head = bytes.subarray(0, header);
///     const id = decodeAscii(head.subarray(0, idBytes));
///     if (!isFrameId(id)) break;
///     const length = size(head.subarray(version === 2 ? 3 : 4, version === 2 ? 6 : 8), version === 4);
///     if (length === undefined || length > bytes.length - header) break;
///     const data = bytes.subarray(header, header + length);
///     bytes = bytes.subarray(header + length);
///     const flags = version === 2 ? 0 : head[9];
///     const limit = id === 'APIC' || id === 'PIC' ? MAX_BODY : TAG_BYTES_LIMIT;
///     const original = data.length > 0 ? payload(version, flags, unsync, data, limit, budget) : undefined;
///     if (original) emit(context, id, original);
///   }
/// }
/// ```
fn frames<C>(
    version: u8,
    mut bytes: &[u8],
    unsync: bool,
    remaining: &mut usize,
    context: &mut C,
    mut emit: impl FnMut(&mut C, &str, &[u8], &mut usize),
) {
    // v2.2 uses a three-byte ID and six-byte header; v2.3 and v2.4 use four and ten.
    let (id_bytes, header) = if version == 2 { (3, 6) } else { (4, 10) };
    // `split_at_checked` returns None when fewer than a full header remains, ending the frame walk.
    while let Some((head, body)) = bytes.split_at_checked(header) {
        // Borrow the frame ID from the header.
        let id = &head[..id_bytes];
        // A frame ID contains only uppercase ASCII letters and digits; anything else ends the tag.
        let mut valid_id = true;
        for byte in id {
            // Any byte that is neither an uppercase letter nor a digit makes the whole ID invalid.
            if !byte.is_ascii_uppercase() && !byte.is_ascii_digit() {
                valid_id = false;
                break;
            }
        }
        // An invalid ID ends the frame walk.
        if !valid_id {
            break;
        }
        // The size field sits after the ID; v2.2 uses three bytes and later versions four.
        let size_field = if version == 2 {
            &head[3..6]
        } else {
            &head[4..8]
        };
        // Decode the size with v2.4 syncsafe bits or the older eight-bit form; a bad size ends the tag.
        let Some(length) = size(size_field, version == 4) else {
            break;
        };
        // Split off the declared body; a frame longer than the remaining bytes is truncated and ends the tag.
        let Some((data, rest)) = body.split_at_checked(length) else {
            break;
        };
        // Advance the cursor to the next frame before processing this one.
        bytes = rest;
        // The ID was already checked as ASCII, so UTF-8 conversion cannot fail.
        let key = std::str::from_utf8(id).expect("ASCII frame name");
        // v2.2 has no flag byte; later versions carry format flags in the second flag byte.
        let flags = if version == 2 { 0 } else { head[9] };
        // Pictures may fill the whole tag cap while other text frames use the smaller tag text cap.
        let limit = if matches!(key, "APIC" | "PIC") {
            MAX_BODY
        } else {
            TAG_BYTES_LIMIT
        };
        // An empty frame has no payload to interpret; a readable payload is passed to the caller's consumer.
        if !data.is_empty()
            && let Some(original) = payload(version, flags, unsync, data, limit, remaining)
        {
            // Hand the context, frame key, decoded bytes and shared budget to the named consumer.
            emit(context, key, &original, remaining);
        }
    }
}

/// What:
///     `collect_field` hands one decoded frame to the field interpreter.
///     `context: &mut (u8, &mut AudioFileFacts)` carries the tag revision and the mutable facts record.
///     `name: &str` is the borrowed frame ID.
///     `value: &[u8]` is the borrowed decoded payload.
///     `budget: &mut usize` is the shared decompression budget.
/// Why:
///     `frames` calls a named function with its context instead of a closure.
///     This function unpacks the context tuple back into the two values `fields::collect` needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectField(context: [number, AudioFileFacts], name: string, value: Uint8Array, budget: { remaining: number }): void {
///   collectFields(context[0], name, value, context[1], budget);
/// }
/// ```
fn collect_field(
    context: &mut (u8, &mut AudioFileFacts),
    name: &str,
    value: &[u8],
    budget: &mut usize,
) {
    // Read the tag revision from the first tuple slot.
    let version = context.0;
    // Reborrow the mutable facts reference from the second slot and pass it to the field interpreter.
    fields::collect(version, name, value, &mut *context.1, budget);
}

/// What:
///     `unpack` removes the tag-level byte stuffing and optional extended header,
///     then walks the body's frames into the facts record.
///     `version: u8` is the tag's major version.
///     `flags: u8` is the ten-byte tag header's flags byte.
///     `data: &[u8]` is the borrowed tag body.
///     `facts: &mut AudioFileFacts` receives every field through `fields::collect`.
///     `remaining: &mut usize` is the shared decompression budget.
/// Why:
///     v2.3 applies unsynchronisation to the whole tag body before frame parsing,
///     while v2.4 applies it per frame inside `payload`.
///     The extended header flag 0x40 is present in v2.3 and v2.4,
///     but in v2.2 the same bit means whole-tag compression,
///     which this reader does not support and drops.
///     The v2.3 extended header size excludes its own four bytes,
///     while the v2.4 size includes them,
///     so the skip length differs by four for v2.3.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unpack(version: number, flags: number, data: Uint8Array, facts: AudioFileFacts, budget: { remaining: number }): void {
///   const unsync = (flags & 0x80) !== 0;
///   let bytes = version < 4 && unsync ? resynchronise(data) : data;
///   if ((flags & 0x40) !== 0) {
///     if (version === 2) return;
///     const length = size(bytes.slice(0, 4), version === 4);
///     if (length === undefined) return;
///     bytes = bytes.subarray(length + (version === 3 ? 4 : 0));
///   }
///   frames(version, bytes, unsync, budget, (name, value) => collectFields(version, name, value, facts, budget));
/// }
/// ```
fn unpack(
    version: u8,
    flags: u8,
    data: &[u8],
    facts: &mut AudioFileFacts,
    remaining: &mut usize,
) {
    // The tag header's top flag bit marks unsynchronisation for the whole tag.
    let unsync = flags & 0x80 != 0;
    // v2.3 and v2.2 apply that flag to the whole body before frame headers; v2.4 applies it per frame.
    let body = if version < 4 && unsync {
        // Remove stuffing zeros from the whole body.
        resynchronise(data)
    } else {
        // v2.4 and non-unsynced tags borrow their bytes.
        Cow::Borrowed(data)
    };
    // Borrow the bytes to walk; `as_ref` yields a `&[u8]` from the copy-on-write value.
    let mut bytes = body.as_ref();
    // The extended header flag skips a block of header bytes before the first frame.
    if flags & 0x40 != 0 {
        // v2.2's same flag means whole-tag compression, which this reader cannot expand.
        if version == 2 {
            return;
        }
        // Read the four-byte extended header size, syncsafe in v2.4 and plain big-endian in v2.3.
        let Some(size_bytes) = bytes.get(..4) else {
            return;
        };
        // Decode those bytes with the revision's size rules; a bad size ends this tag.
        let Some(length) = size(size_bytes, version == 4) else {
            return;
        };
        // v2.3's size excludes its own four-byte field while v2.4 includes it.
        let offset = length + if version == 3 { 4 } else { 0 };
        // `get(offset..)` returns None when the claimed extended header is longer than the body.
        let Some(rest) = bytes.get(offset..) else {
            return;
        };
        // Continue frame walking after the extended header.
        bytes = rest;
    }
    // Walk the frames and hand each payload to the field interpreter with the shared budget.
    frames(
        version,
        bytes,
        unsync,
        remaining,
        &mut (version, facts),
        collect_field,
    );
}

/// What:
///     `read` reads consecutive complete ID3v2 tags from the current position and collects their fields.
///     `input` is the readable and seekable source.
///     `facts: &mut AudioFileFacts` is the facts record that receives every tag field.
///     It returns `io::Result<()>`:
///     `Ok(())` covers reaching a non-ID3 byte or the end of input,
///     and `Err` carries a drive failure or an invalid tag length.
///     On return the cursor stands at the first byte after the last complete tag,
///     which is the first non-ID3 byte for the format reader.
/// Why:
///     A file can start with several ID3v2 tags before its sound.
///     Only complete tags are read,
///     and the first non-ID3 bytes are left untouched for the format probe.
///     Compressed frames across all revisions share one allowance for one picture plus one text block,
///     including nested chapter titles.
///     A tag over the cap or with an unknown version is skipped by seeking,
///     which avoids allocating for it,
///     and a v2.4 footer is skipped so the loop can find a following tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(input: ReadSeek, facts: AudioFileFacts): void {
///   let remaining = MAX_BODY;
///   for (;;) {
///     const start = input.position();
///     const header = tryReadExactly(input, 10);
///     if (header === undefined) { input.seek(Start(start)); return; }
///     if (!startsWith(header, 'ID3')) { input.seek(Start(start)); return; }
///     const length = size(header.subarray(6), true);
///     if (length === undefined) throw invalidData('invalid ID3 tag length');
///     const v = header[3], flags = header[5];
///     if (length <= MAX_BODY && v >= 2 && v <= 4) {
///       const body = readExactly(input, length);
///       unpack(v, flags, body, facts, budget);
///     } else {
///       input.seek(Current(length));
///     }
///     if (v === 4 && (flags & 0x10) !== 0) input.seek(Current(HEADER));
///   }
/// }
/// ```
pub(crate) fn read(
    input: &mut (impl Read + Seek),
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    // Compressed frames across all revisions share the existing allowance for one picture plus one text block,
    // including nested chapter titles.
    let mut remaining = MAX_BODY;
    // A fixed stack buffer for each ten-byte header read.
    let mut header = [0; HEADER];
    // Loop over consecutive tags starting at the current cursor.
    loop {
        // Remember where this candidate tag starts so a non-tag can be rewound exactly.
        let start = input.stream_position()?;
        // A short read at the end of input ends the tag scan without an error.
        if let Err(err) = input.read_exact(&mut header) {
            // Any error other than end of file is a real drive failure and is returned.
            if err.kind() != io::ErrorKind::UnexpectedEof {
                return Err(err);
            }
            // Rewind to the start of the short read so the caller's cursor is unchanged.
            input.seek(SeekFrom::Start(start))?;
            return Ok(());
        }
        // The first three bytes must spell ID3; otherwise leave all ten bytes for the format reader.
        if !header.starts_with(b"ID3") {
            input.seek(SeekFrom::Start(start))?;
            return Ok(());
        }
        // Decode the syncsafe tag size from the last four header bytes; a bad size is an invalid-data error.
        let Some(length) = size(&header[6..], true) else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid ID3 tag length",
            ));
        };
        // Major version and flags are the fourth and sixth header bytes.
        let v = header[3];
        let flags = header[5];
        // Read only supported tags within the size cap into a bounded allocated body.
        if length <= MAX_BODY && (2..=4).contains(&v) {
            // Allocate exactly the declared bounded tag body and read it.
            let mut body = vec![0; length];
            input.read_exact(&mut body)?;
            // Unpack and interpret the body's frames with the shared budget.
            unpack(v, flags, &body, facts, &mut remaining);
        } else {
            // An oversized or unknown-version tag is skipped without allocating its body.
            // `as i64` is safe because a four-byte syncsafe integer is far below i64::MAX.
            input.seek(SeekFrom::Current(length as i64))?;
        }
        // In v2.4 the footer flag is 0x10 and adds a ten-byte footer after the body.
        if v == 4 && flags & 0x10 != 0 {
            input.seek(SeekFrom::Current(HEADER as i64))?;
        }
    }
}
