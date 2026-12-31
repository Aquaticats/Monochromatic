// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     APEv2 header and footer lengths,
//!     with an optional ID3v1 trailer.
//!     An APEv2 tag is a 32-byte record at each end of its item data,
//!     and its declared size measures the payload and footer but not the optional header.
//! Why:
//!     Playback and container readers must skip a tag without loading its artwork into memory,
//!     and a trailing tag must not hide the last audio frame.
//!     Adapted from FFmpeg n9.1 `libavformat/apetag.c`,
//!     copyright 2007 Benjamin Zores,
//!     and the ID3v1 marker recognized by the player's file details reader.
//!     This module checks packet boundaries only;
//!     the facts reader interprets fields.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readApeHeader(input: ReadSeek, start: bigint): Promise<ApeHeader | undefined>;
//! export function readApeFooter(input: ReadSeek, end: bigint): Promise<ApeHeader | undefined>;
//! export function trailingStart(input: ReadSeek, origin: bigint, end: bigint): Promise<bigint>;
//! ```

/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`,
///     `Read` and `Seek` are the source traits,
///     and `SeekFrom` names an absolute or relative cursor target.
/// Why:
///     Every record probe works on a file or a memory source,
///     and must restore the caller's cursor after reading a tag at an arbitrary offset.
///     In TS a function would throw an `Error` while seeking and reading a file handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a thrown Error and a file handle with seek() and readExact().
/// ```
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `RECORD: usize` is the fixed 32-byte size of one APE header or footer record.
///     Its siblings `u32` and `u64` would need casts at slice indexing;
///     `usize` is the slice length type.
/// Why:
///     Both ends of an APEv2 tag have the same fixed record shape,
///     and the declared tag size excludes the optional opening record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORD = 32;
/// ```
const RECORD: usize = 32;
/// What:
///     `CONTAINS_HEADER: u32` is bit 31 of the APEv2 flags word,
///     set when the tag has an opening header record as well as its footer.
///     Its sibling `IS_HEADER` marks a header record itself,
///     and `LACKS_FOOTER` marks a tag with no footer.
/// Why:
///     A paired tag's total size includes both records,
///     while a footer-only tag's size covers only payload and footer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTAINS_HEADER = 1 << 31;
/// ```
const CONTAINS_HEADER: u32 = 1 << 31;
/// What:
///     `LACKS_FOOTER: u32` is bit 30 of the APEv2 flags word,
///     set when the tag has no footer record.
/// Why:
///     This reader locates tags from a header/footer pair or a footer,
///     so a footerless tag is rejected by `record` below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LACKS_FOOTER = 1 << 30;
/// ```
const LACKS_FOOTER: u32 = 1 << 30;
/// What:
///     `IS_HEADER: u32` is bit 29 of the APEv2 flags word,
///     set on the opening header record and clear on the footer.
/// Why:
///     The same 32-byte parser reads both records,
///     and this bit tells which end the caller expected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IS_HEADER = 1 << 29;
/// ```
const IS_HEADER: u32 = 1 << 29;
/// What:
///     `MAX_BODY: u32` is the largest APEv2 field-data size this reader accepts.
/// Why:
///     FFmpeg's `ff_ape_parse_tag` bounds the field data to 16 MiB,
///     so a corrupt size word cannot make a reader trust an absurd extent.
///     `u32` matches the 32-bit size field being compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_BODY = 16 * 1024 * 1024;
/// ```
const MAX_BODY: u32 = 16 * 1024 * 1024;
/// What:
///     `ID3V1: usize` is the fixed 128-byte ID3v1 trailer length.
/// Why:
///     A trailing ID3v1 tag has no size field and always occupies 128 bytes beginning with `TAG`,
///     so removing it from a byte range uses one constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ID3V1 = 128;
/// ```
const ID3V1: usize = 128;
/// What:
///     `APE: &[u8; 8]` is the eight-byte `APETAGEX` preamble shared by header and footer.
///     `&[u8; 8]` borrows the static byte string without copying;
///     its sibling `[u8; 8]` would own an array and `&[u8]` would forget the fixed width.
/// Why:
///     Both record parser and the prefix scanner compare against this one marker,
///     and borrowing a byte literal needs no allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const APE = new Uint8Array([65, 80, 69, 84, 65, 71, 69, 88]); // 'APETAGEX'
/// ```
pub(super) const APE: &[u8; 8] = b"APETAGEX";

/// What:
///     `ApeHeader` is the checked extent and metadata of one APEv2 tag,
///     including any opening header.
///     `#[derive(Clone, Copy, Debug, PartialEq, Eq)]` generates copying,
///     test printing and value equality so two ends can be compared field by field.
/// Why:
///     The file details reader needs the item count and payload length,
///     while playback only needs `bytes` and the footer check,
///     and `Copy` lets the checked value travel out of the parser without cloning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ApeHeader = Readonly<{
///   bytes: bigint;
///   items: number;
///   payloadBytes: number;
///   hasHeader: boolean;
/// }>;
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApeHeader {
    /// What:
    ///     `bytes: u64` is the total number of bytes occupied by the tag including its optional header.
    /// Why:
    ///     The prefix scanner skips a leading tag in one jump and a trailer lookup subtracts it from the end.
    ///     `u64` matches file offsets and can cover a payload near `MAX_BODY`;
    ///     `u32` would overflow when adding the header and footer and `usize` varies by platform.
    pub bytes: u64,
    /// What:
    ///     `items: u32` is the stored count of fields in the tag payload.
    /// Why:
    ///     File details uses it while validating the item table,
    ///     and `u32` matches the four-byte little-endian field.
    pub items: u32,
    /// What:
    ///     `payload_bytes: u32` is the number of field-data bytes between header and footer.
    /// Why:
    ///     The item-count check compares against this size,
    ///     and `u32` matches the declared size word after subtracting the footer.
    pub payload_bytes: u32,
    /// What:
    ///     `has_header: bool` says whether the tag has an opening header record.
    /// Why:
    ///     A footer can occur either with or without an opening record,
    ///     and the header check must be repeated only when one is advertised.
    pub has_header: bool,
    /// What:
    ///     `read_only: bool` is the low flag bit marking a read-only tag;
    ///     both records of a paired tag must agree on it.
    /// Why:
    ///     The partial equality check on public fields would miss a disagreement in this bit,
    ///     and keeping it private makes the derived `PartialEq` compare both ends fully.
    read_only: bool,
}

/// What:
///     `little_endian_word` reads one four-byte little-endian field of a fixed APE record.
///     `fixed` borrows the 32-byte record,
///     and `from` is the field's byte offset.
/// Why:
///     Version,
///     size,
///     item count and flags are four adjacent little-endian words,
///     and one helper keeps the slice conversion out of each field read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const littleEndianWord = (fixed: Uint8Array, from: number): number =>
///   new DataView(fixed.buffer).getUint32(from, true);
/// ```
fn little_endian_word(
    fixed: &[u8; RECORD],
    from: usize,
) -> u32 {
    // What:
    //     `fixed[from..from + 4]` is a four-byte slice,
    //     `.try_into()` converts it to a `[u8; 4]` array and returns `Result`,
    //     and `.expect("fixed APE field")` panics with that message only if the slice length were wrong.
    // Why:
    //     `u32::from_le_bytes` requires exactly four bytes,
    //     and all four call sites use offsets inside the 32-byte record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return u32FromLeBytes(fixed.slice(from, from + 4)); // four bytes are always present
    // ```
    return u32::from_le_bytes(fixed[from..from + 4].try_into().expect("fixed APE field"));
}

/// What:
///     `record` parses one 32-byte APEv2 record slice into an `ApeHeader` extent,
///     checking the marker,
///     reserved bytes,
///     version,
///     flags and declared sizes.
///     `header` says whether this record must be an opening header (`true`) or a footer (`false`).
/// Why:
///     Both ends of a tag use the same layout,
///     so one parser checks header and footer and returns `None` for any record that cannot be trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function record(bytes: Uint8Array, header: boolean): ApeHeader | undefined;
/// ```
fn record(
    bytes: &[u8],
    header: bool,
) -> Option<ApeHeader> {
    // What:
    //     `bytes.first_chunk::<RECORD>()?` returns the first 32 bytes as an array of fixed size 32,
    //     or `None` when the slice is shorter.
    //     The trailing `?` propagates `None` from this function.
    // Why:
    //     Every field offset below indexes the fixed record,
    //     and a short buffer cannot hold a complete header or footer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.length < RECORD) return undefined;
    // const fixed = bytes.subarray(0, RECORD);
    // ```
    let fixed = bytes.first_chunk::<RECORD>()?;
    if !fixed.starts_with(APE) || fixed[24..] != [0; 8] {
        // What:
        //     `fixed.starts_with(APE)` compares the preamble,
        //     and `fixed[24..] != [0; 8]` requires the eight reserved bytes to be zero.
        // Why:
        //     A marker without zero reserved bytes is not a well-formed APEv2 record.
        return None;
    }
    let version = little_endian_word(fixed, 8);
    let size = little_endian_word(fixed, 12);
    let items = little_endian_word(fixed, 16);
    let flags = little_endian_word(fixed, 20);
    // Bit 31 says a matching header accompanies the footer.
    let paired = flags & CONTAINS_HEADER != 0;
    // What:
    //     The long condition rejects a wrong version,
    //     a record whose header bit disagrees with the caller's expectation,
    //     a header without the paired bit,
    //     a footerless tag,
    //     and any reserved flag bit.
    //     `|` combines masks and `!` inverts a mask.
    // Why:
    //     APEv2 version 2000 is the only layout this reader understands,
    //     and unknown flags could change the extent or meaning of the payload.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (version !== 2000
    //   || ((flags & IS_HEADER) !== 0) !== header
    //   || (header && !paired)
    //   || (flags & LACKS_FOOTER) !== 0
    //   || (flags & ~(CONTAINS_HEADER | IS_HEADER | 1)) !== 0)
    //   return undefined;
    // ```
    if version != 2000
        || (flags & IS_HEADER != 0) != header
        || (header && !paired)
        || flags & LACKS_FOOTER != 0
        || flags & !(CONTAINS_HEADER | IS_HEADER | 1) != 0
    {
        return None;
    }
    // The declared size includes the 32-byte footer but excludes an optional header.
    let payload_bytes = size.checked_sub(RECORD as u32)?;
    // Each item starts with a length and flags,
    // a key of at least two bytes and a NUL.
    if payload_bytes > MAX_BODY || items > payload_bytes / 11 || (items == 0 && payload_bytes != 0)
    {
        return None;
    }
    // Add the opening record when the tag is paired.
    let extent = u64::from(size) + if paired { RECORD as u64 } else { 0 };
    // What:
    //     `Some(ApeHeader { ... })` wraps the checked record in the present `Option` variant.
    //     The `read_only` flag stores whether bit zero is set.
    // Why:
    //     The caller receives the total extent and the validation facts without rereading the bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { bytes: BigInt(extent), items, payloadBytes, hasHeader: paired, readOnly: (flags & 1) !== 0 };
    // ```
    return Some(ApeHeader {
        bytes: extent,
        items,
        payload_bytes,
        has_header: paired,
        read_only: flags & 1 != 0,
    });
}

/// What:
///     `ape_header` interprets an APEv2 header record only.
///     A footer alone cannot introduce a stream.
/// Why:
///     The prefix scanner needs to know a leading tag's total size before skipping it,
///     and only an opening header advertises that pairing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function apeHeader(bytes: Uint8Array): ApeHeader | undefined {
///   return record(bytes, true);
/// }
/// ```
pub fn ape_header(bytes: &[u8]) -> Option<ApeHeader> {
    return record(bytes, true);
}

/// What:
///     `checked` reads the record at `position` (a header start when `header` is true,
///     or an exclusive tag end when false),
///     then seeks to the matching record at the other end and requires the parsed extents to agree.
///     A footer can introduce a tag without a corresponding header.
/// Why:
///     A corrupt size can point outside the file or into audio,
///     and comparing both records proves the declared extent matches a real pair without reading the payload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checked(input: ReadSeek, position: bigint, header: boolean): Promise<ApeHeader | undefined>;
/// ```
fn checked(
    input: &mut (impl Read + Seek),
    position: u64,
    header: bool,
) -> io::Result<Option<ApeHeader>> {
    // What:
    //     `[0; RECORD]` is a fixed 32-byte buffer on the stack,
    //     and `let mut fixed` lets each read replace its contents.
    // Why:
    //     Reading one header or footer record at a time needs exactly this many bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixed = new Uint8Array(32);
    // ```
    let mut fixed = [0; RECORD];
    // What:
    //     For a header the record starts at `position`;
    //     for a footer the record is the last 32 bytes before the exclusive `position`.
    //     `checked_sub(RECORD as u64)` returns `None` when a footer end is too small.
    //     The `let Some(at) = ... else { return Ok(None); }` refuses such an end.
    // Why:
    //     The two public entry points name opposite ends of the same tag,
    //     so converting both to a record start lets the same parser serve them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = header ? position : position >= 32n ? position - 32n : undefined;
    // if (at === undefined) return undefined;
    // ```
    let Some(at) = (if header {
        Some(position)
    } else {
        position.checked_sub(RECORD as u64)
    }) else {
        return Ok(None);
    };
    // Read the first record from its start.
    input.seek(SeekFrom::Start(at))?;
    input.read_exact(&mut fixed)?;
    let Some(layout) = record(&fixed, header) else {
        return Ok(None);
    };
    // Compute the other record's start from the declared extent.
    let other = if header {
        let Some(end) = position.checked_add(layout.bytes) else {
            return Ok(None);
        };
        end - RECORD as u64
    } else {
        let Some(start) = position.checked_sub(layout.bytes) else {
            return Ok(None);
        };
        if !layout.has_header {
            // A footer-only tag has no second record to compare.
            return Ok(Some(layout));
        }
        start
    };
    // Seek to the matching record and read it into the same fixed buffer.
    input.seek(SeekFrom::Start(other))?;
    input.read_exact(&mut fixed)?;
    if record(&fixed, !header) == Some(layout) {
        return Ok(Some(layout));
    }
    return Ok(None);
}

/// What:
///     `read_at` wraps `checked` with cursor save and restore,
///     and turns a truncated record into `Ok(None)`.
/// Why:
///     File details and playback inspect one tag at an arbitrary offset without losing their playback or metadata cursor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readAt(input, position, header): Promise<ApeHeader | undefined> {
///   const saved = await input.position();
///   const result = await checked(input, position, header);
///   await input.seek(saved);
///   return result;
/// }
/// ```
fn read_at(
    input: &mut (impl Read + Seek),
    position: u64,
    header: bool,
) -> io::Result<Option<ApeHeader>> {
    // Save the caller's cursor before any seek.
    let saved = input.stream_position()?;
    let result = checked(input, position, header);
    // Restore the caller's cursor even when the record check failed.
    input.seek(SeekFrom::Start(saved))?;
    // What:
    //     `match result` checks the error kind before returning it.
    //     `Err(error) if error.kind() == io::ErrorKind::UnexpectedEof` becomes `Ok(None)`,
    //     while every other result passes through.
    // Why:
    //     A short buffer at the end of a file is simply not a tag,
    //     whereas a disk or cancellation error must reach the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result.kind === 'error' && result.error.kind === 'UnexpectedEof' ? undefined : result;
    // ```
    return match result {
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => Ok(None),
        other => other,
    };
}

/// What:
///     `read_ape_header` validates an APEv2 header and its matching footer at an absolute starting offset,
///     restoring the stream position before returning.
/// Why:
///     File details reads a leading APEv2 tag at a known offset while its cursor is elsewhere.
///
/// # Errors
///
/// Returns drive errors when seeking or reading a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readApeHeader(input: ReadSeek, start: bigint): Promise<ApeHeader | undefined>;
/// ```
pub fn read_ape_header(
    input: &mut (impl Read + Seek),
    start: u64,
) -> io::Result<Option<ApeHeader>> {
    // Check the header at `start` and its partner at the declared footer offset.
    return read_at(input, start, true);
}

/// What:
///     `read_ape_footer` validates an APEv2 tag ending exactly at the given exclusive offset.
///     It verifies the preceding header if the footer advertises one,
///     then restores the cursor.
/// Why:
///     Playback strips a trailer at the physical end of a file or Ogg stream
///     without reading the payload and without moving the caller's cursor.
///
/// # Errors
///
/// Returns drive errors when seeking or reading a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readApeFooter(input: ReadSeek, end: bigint): Promise<ApeHeader | undefined>;
/// ```
pub fn read_ape_footer(
    input: &mut (impl Read + Seek),
    end: u64,
) -> io::Result<Option<ApeHeader>> {
    // Check the footer ending at `end` and its partner when present.
    return read_at(input, end, false);
}

/// What:
///     `after_header` finds both ends of a leading APEv2 tag before accepting it,
///     and returns the offset immediately after the tag.
/// Why:
///     A leading tag can be skipped in one seek by its declared extent,
///     and validating both records prevents a false marker from hiding audio.
///     The artwork is never read into memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function afterHeader(input: ReadSeek, offset: bigint): Promise<bigint | undefined>;
/// ```
pub(super) fn after_header(
    input: &mut (impl Read + Seek),
    offset: u64,
) -> io::Result<Option<u64>> {
    // A successful header check finishes immediately after the footer.
    let Some(layout) = checked(input, offset, true)? else {
        return Ok(None);
    };
    // What:
    //     `offset.checked_add(layout.bytes)` returns the byte after the whole tag,
    //     or `None` on overflow; the result is wrapped in the present `Option`.
    // Why:
    //     The prefix scanner reads its next eight-byte signature at this offset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = offset + BigInt(layout.bytes);
    // return end > 0xffffffffffffffffn ? undefined : end;
    // ```
    return Ok(offset.checked_add(layout.bytes));
}

/// What:
///     `scan` inspects a possible trailing ID3v1 block and an immediately preceding APE footer in one small read.
///     Only a paired tag needs an additional header read.
///     It returns the start of the complete recognized trailer,
///     or `before`,
///     the offset just after the ID3v1 block when no APE trailer is present.
/// Why:
///     Reading at most 160 bytes from the end finds both common trailers without seeking through a large file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function scan(input: ReadSeek, origin: bigint, end: bigint): Promise<bigint>;
/// ```
fn scan(
    input: &mut (impl Read + Seek),
    origin: u64,
    end: u64,
) -> io::Result<u64> {
    // At most one ID3v1 tag plus one APE record fit in this stack buffer.
    let mut tail = [0; ID3V1 + RECORD];
    // Which byte to start reading from:
    // never before `origin`, and at most the buffer length before `end`.
    let start = origin.max(end.saturating_sub(tail.len() as u64));
    if start >= end {
        return Ok(end);
    }
    // Convert the range length after the bounds check above.
    let n = (end - start) as usize;
    input.seek(SeekFrom::Start(start))?;
    input.read_exact(&mut tail[..n])?;
    // What:
    //     `&tail[..n]` borrows only the bytes that were read;
    //     `let mut data` lets the `TAG` block be sliced off below.
    // Why:
    //     The buffer has room for 160 bytes but the file's tail may be shorter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let data = tail.subarray(0, n);
    // ```
    let mut data = &tail[..n];
    if let Some(last) = data.last_chunk::<ID3V1>()
        && last.starts_with(b"TAG")
    {
        // Strip a complete 128-byte ID3v1 tag from the end of the inspected range.
        data = &data[..n - ID3V1];
    }
    // The offset just after the remaining data (and after any ID3v1 tag).
    let before = start + data.len() as u64;
    // Need at least one 32-byte record left to find an APE footer.
    let Some(last_record) = data.last_chunk::<RECORD>() else {
        return Ok(before);
    };
    let Some(footer) = record(last_record, false) else {
        return Ok(before);
    };
    // Subtract the tag extent to find its start; refuse one reaching outside the range.
    let Some(at) = before.checked_sub(footer.bytes) else {
        return Ok(before);
    };
    if at < origin {
        return Ok(before);
    }
    if footer.has_header {
        // Read the advertised opening header and require it to match the footer.
        input.seek(SeekFrom::Start(at))?;
        let mut header = [0; RECORD];
        input.read_exact(&mut header)?;
        if ape_header(&header) != Some(footer) {
            return Ok(before);
        }
    }
    // A complete recognized trailer starts at `at`.
    return Ok(at);
}

/// What:
///     `trailing_start` locates recognized trailers wholly inside an absolute byte range.
///     It returns the supplied `end` when no complete recognized trailer exists,
///     and leaves the input cursor unchanged on success or a recoverable read failure.
/// Why:
///     FLAC duration recovery and Ogg page scanning need the audio's real end when an APE or ID3v1 trailer follows it.
///
/// # Errors
///
/// Returns storage and seek errors from the backing source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function trailingStart(input: ReadSeek, origin: bigint, end: bigint): Promise<bigint> {
///   if (end - origin < 32n) return end;
///   const saved = await input.position();
///   const start = await scan(input, origin, end);
///   await input.seek(saved);
///   return start;
/// }
/// ```
pub fn trailing_start(
    input: &mut (impl Read + Seek),
    origin: u64,
    end: u64,
) -> io::Result<u64> {
    // A range shorter than one APE record cannot hold a complete recognized trailer.
    if end.saturating_sub(origin) < RECORD as u64 {
        return Ok(end);
    }
    // Save the cursor and restore it after the bounded tail read.
    let saved = input.stream_position()?;
    let result = scan(input, origin, end);
    input.seek(SeekFrom::Start(saved))?;
    // Return the scan's answer after the cursor is back.
    return result;
}
