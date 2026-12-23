//! Byte layout,
//! escaping,
//! checksums,
//! and payload encoding for one appended-record file.

/// Import the shared cache-identity byte encoding,
/// What:
///     `identity_bytes` serializes a `CacheIdentity` into its fixed 28 little-endian bytes.
/// Why:
///     Reusing the cache's own identity layout keeps both formats byte-identical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { identityBytes } from "../cache_derive";
/// ```
use crate::cache_derive::identity_bytes;
/// Import the decision vocabulary encoded into fact records.
/// What:
///     `DecisionKind` is the three-way tag for a full short scan,
///     a probe estimate,
///     or a full exact scan.
/// Why:
///     Mapping its variants to one-byte codes ties the record to the shared enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DecisionKind } from "../decision";
/// ```
use crate::decision::DecisionKind;
/// Import the cache identity type and its constructors.
/// What:
///     `CacheIdentity` is the four-part identity tuple,
///     `default_policy` builds the shipped policy,
///     and `stack_id` hashes one decoder-stack description.
/// Why:
///     `cache_identity_for_facts` makes the shared identity from a platform decoder description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheIdentity, defaultPolicy, stackId } from "../policy";
/// ```
use crate::policy::{
    CacheIdentity,
    default_policy,
    stack_id,
};
/// Import the standard I/O result and error types.
/// What:
///     `io::Result` and `io::Error` carry encoding failures,
///     such as a record above the greatest allowed length.
/// Why:
///     The public writing functions already return `io::Result`,
///     so encoding failures travel in the same channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Result } from "node:io";
/// ```
use std::io;
/// Import the streaming XXH3-64 hasher and its one-shot helper.
/// What:
///     `XxHash3_64` is the 64-bit XXH3 hash from `twox-hash`,
///     and `Hasher` is the standard trait that provides `write` and `finish`.
/// Why:
///     The checksum covers the mark,
///     length,
///     and payload,
///     and the reader streams it chunk by chunk without holding a whole record twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { XxHash3_64 } from "twox-hash";
/// ```
/// Import the XXH3-64 hasher type.
/// What:
///     `XxHash3_64` itself is the concrete hasher struct used by the writer and reader.
/// Why:
///     Both sides must use the same hash implementation and default seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const xxh3_64 = ...;
/// ```
use twox_hash::XxHash3_64;

/// Import the record content type encoded here.
/// What:
///     `Record` is the enum whose fact and listening-state payloads this module encodes.
/// Why:
///     This module is the one owner of their byte layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Record } from "./types";
/// ```
use super::types::Record;

/// The eight magic bytes at the start of every file of this format.
pub const FORMAT_MAGIC: [u8; 8] = *b"MONOAPND";
/// The only format version this crate reads and writes.
pub const FORMAT_VERSION: u32 = 1;
/// Width of `FORMAT_MAGIC` plus the little-endian `u32` version.
pub const HEADER_LEN: usize = 12;
/// The fixed mark that starts every record:
/// `0xFF` followed by `MONOARC` so no encoded payload can contain it.
pub const MARK: [u8; 8] = [0xFF, b'M', b'O', b'N', b'O', b'A', b'R', b'C'];
/// Width of `MARK`.
pub const MARK_LEN: usize = 8;
/// Width of the little-endian `u32` encoded-payload length after the mark.
pub const LENGTH_LEN: usize = 4;
/// Width of the trailing little-endian `u64` XXH3-64 checksum.
pub const CHECKSUM_LEN: usize = 8;
/// Greatest decoded payload length in bytes.
/// What:
///     `128 KiB` rests on the Windows maximum path of 32767 UTF-16 code units
///     (at most 98301 UTF-8 bytes) plus the fixed fields and slack,
///     and bounds every record buffer the reader allocates.
pub const MAX_RECORD_PAYLOAD_BYTES: usize = 128 * 1024;
/// Greatest encoded payload length after byte stuffing can double every byte.
pub const MAX_ENCODED_PAYLOAD_BYTES: usize = MAX_RECORD_PAYLOAD_BYTES * 2;
/// Greatest wire length of one complete record,
/// including mark,
/// length,
/// stuffed payload,
/// and checksum.
pub const MAX_FRAME_BYTES: usize =
    MARK_LEN + LENGTH_LEN + MAX_ENCODED_PAYLOAD_BYTES + CHECKSUM_LEN;

/// The byte that escapes `0xFF` and itself inside encoded payloads.
const ESCAPE: u8 = 0xFE;
/// The escape second byte that stands for `0xFF`.
const ESCAPE_FOR_FF: u8 = 0x01;
/// The escape second byte that stands for `0xFE`.
const ESCAPE_FOR_FE: u8 = 0x00;
/// The first byte of `MARK`,
/// searched directly while resynchronizing.
pub(super) const MARK_START: u8 = 0xFF;
/// Record tag for a track fact.
pub(super) const TAG_FACT: u8 = 0;
/// Record tag for a listening state.
pub(super) const TAG_LISTENING_STATE: u8 = 1;
/// Fact flag bit saying `duration_secs` is present.
pub(super) const FLAG_DURATION: u8 = 1 << 0;
/// Fact flag bit saying `gain` is present.
pub(super) const FLAG_GAIN: u8 = 1 << 1;
/// Fact flag bit saying `measured_peak` is present.
pub(super) const FLAG_PEAK: u8 = 1 << 2;
/// Fact flag bit saying `decision_kind` is present.
pub(super) const FLAG_KIND: u8 = 1 << 3;
/// Fact flag bit saying `measured_by` is present.
pub(super) const FLAG_IDENTITY: u8 = 1 << 4;
/// Fact flag bit saying `content_id` is present.
pub(super) const FLAG_CONTENT_ID: u8 = 1 << 5;
/// Fact flag bit saying `gone_since_day` is present.
pub(super) const FLAG_GONE: u8 = 1 << 6;
/// The value all seven present bits occupy.
pub(super) const ALL_FLAGS: u8 = FLAG_DURATION
    | FLAG_GAIN
    | FLAG_PEAK
    | FLAG_KIND
    | FLAG_IDENTITY
    | FLAG_CONTENT_ID
    | FLAG_GONE;

/// What the first header bytes say about the file.
/// What:
///     `StartStatus` classifies a file start as current,
///     newer,
///     or unrecognized.
/// Why:
///     The reader and the append guard share one version decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartStatus = { kind: "current" } | { kind: "newer"; found: number } | { kind: "unrecognized" };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StartStatus {
    /// The header magic and current version match.
    Current,
    /// The header magic matched and the version is greater than `FORMAT_VERSION`.
    Newer {
        /// The version read from the header.
        found: u32,
    },
    /// The header is short,
    /// has another magic,
    /// or names an older or unknown version.
    Unrecognized,
}

/// What:
///     `pub fn cache_identity_for_facts(...) -> CacheIdentity` makes the identity stored in facts.
/// Why:
///     The facts use the decoder stack description without the `desktop:` or `android:` word
///     so both apps produce one identity for the same decoders.
///     A description with neither known word is hashed unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cacheIdentityForFacts(decoderStackDescription: string): CacheIdentity {
///   const withoutPlatform = stripDesktopOrAndroidPrefix(decoderStackDescription);
///   return defaultPolicy().cacheIdentity(stackId(withoutPlatform));
/// }
/// ```
pub fn cache_identity_for_facts(decoder_stack_description: &str) -> CacheIdentity {
    // What:     `let normalized = ...`. Strip one known platform word when present,
    //           otherwise keep the description as the caller supplied it.
    // Why:      Desktop and Android differ only by that leading word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const normalized = decoderStackDescription.replace(/^(desktop|android):/, "");
    // ```
    let normalized = decoder_stack_description
        .strip_prefix("desktop:")
        .or_else(|| return decoder_stack_description.strip_prefix("android:"))
        .unwrap_or(decoder_stack_description);
    // What:     `default_policy().cache_identity(stack_id(normalized))`. Tail -> return.
    // Why:      Build the full shared identity from the platform-free decoder description.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return defaultPolicy().cacheIdentity(stackId(normalized));
    // ```
    return default_policy().cache_identity(stack_id(normalized));
}

/// What:
///     `pub(super) fn encode_header() -> [u8; HEADER_LEN]` builds the fixed file start.
/// Why:
///     Every newly written file begins with the magic and the little-endian format version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeHeader(): Uint8Array { /* magic + u32le(FORMAT_VERSION) */ }
/// ```
pub(super) fn encode_header() -> [u8; HEADER_LEN] {
    // What:     `let mut header = [0_u8; HEADER_LEN]`. A fixed zeroed header buffer.
    // Why:      Its twelve bytes are filled completely before returning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = new Uint8Array(12);
    // ```
    let mut header: [u8; HEADER_LEN] = [0_u8; HEADER_LEN];
    // What:     `header[..FORMAT_MAGIC.len()].copy_from_slice(&FORMAT_MAGIC);`.
    // Why:      The magic tells this format apart from any other file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // header.set(FORMAT_MAGIC, 0);
    // ```
    header[..FORMAT_MAGIC.len()].copy_from_slice(&FORMAT_MAGIC);
    // What:     Copy the version's four little-endian bytes after the magic.
    // Why:      The version comes next in the file start for every reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // header.set(u32le(FORMAT_VERSION), 8);
    // ```
    header[8..12].copy_from_slice(&FORMAT_VERSION.to_le_bytes());
    // What:     `header`. Tail -> return.
    // Why:      Hand back the complete twelve-byte start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return header;
    // ```
    return header;
}

/// What:
///     `pub(super) fn parse_header(bytes: &[u8]) -> StartStatus` classifies file-start bytes.
/// Why:
///     A newer version must be reported separately from a damaged or foreign start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseHeader(bytes: Uint8Array): StartStatus { ... }
/// ```
pub(super) fn parse_header(bytes: &[u8]) -> StartStatus {
    // What:     Reject a start shorter than the twelve-byte header.
    // Why:      No magic or version can be trusted from fewer bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.length < HEADER_LEN) return { kind: "unrecognized" };
    // ```
    if bytes.len() < HEADER_LEN {
        return StartStatus::Unrecognized;
    }
    // What:     Compare the first eight bytes with `FORMAT_MAGIC`.
    // Why:      A different file must not be treated as this format.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!bytes.subarray(0, 8).equals(FORMAT_MAGIC)) return { kind: "unrecognized" };
    // ```
    if bytes[..FORMAT_MAGIC.len()] != FORMAT_MAGIC {
        return StartStatus::Unrecognized;
    }
    // What:     `let version = u32::from_le_bytes([...])`. Decode bytes eight to eleven.
    // Why:      The format version decides whether this crate may read on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = u32le(bytes.subarray(8, 12));
    // ```
    let version = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
    // What:     `if version > FORMAT_VERSION` reports the newer version as such.
    // Why:      A newer file is not an error of the file and must be left alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (version > FORMAT_VERSION) return { kind: "newer", found: version };
    // ```
    if version > FORMAT_VERSION {
        return StartStatus::Newer {
            found: version,
        };
    }
    // What:     Any version other than the current one is unrecognized.
    // Why:      Version zero or another older value has no reader in this crate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (version !== FORMAT_VERSION) return { kind: "unrecognized" };
    // ```
    if version != FORMAT_VERSION {
        return StartStatus::Unrecognized;
    }
    // What:     `StartStatus::Current`. Tail -> return.
    // Why:      Magic and current version both matched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: "current" };
    // ```
    return StartStatus::Current;
}

/// What:
///     `pub(super) fn stuff(payload: &[u8]) -> Vec<u8>` escapes `0xFF` and `0xFE` bytes.
/// Why:
///     Encoded payloads contain no `0xFF`,
///     so the reader can reject an overlapped or forged record and find the next mark in linear time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stuff(payload: Uint8Array): Uint8Array {
///   const out = [];
///   for (const b of payload) {
///     if (b === 0xff) out.push(0xfe, 0x01);
///     else if (b === 0xfe) out.push(0xfe, 0x00);
///     else out.push(b);
///   }
///   return new Uint8Array(out);
/// }
/// ```
pub(super) fn stuff(payload: &[u8]) -> Vec<u8> {
    // What:     `let mut out = Vec::with_capacity(payload.len())`. A growable byte buffer.
    // Why:      Most bytes are unescaped, so the payload length is the usual output size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out: number[] = [];
    // ```
    let mut out: Vec<u8> = Vec::with_capacity(payload.len());
    // What:     `for &byte in payload`. Visit every input byte by value.
    // Why:      Each byte decides whether it is copied or escaped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const byte of payload) { ... }
    // ```
    for &byte in payload {
        // What:     `if byte == MARK_START` writes `ESCAPE` then `ESCAPE_FOR_FF`.
        // Why:      No encoded payload may contain the mark's first byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (byte === MARK_START) { out.push(ESCAPE, ESCAPE_FOR_FF); continue; }
        // ```
        if byte == MARK_START {
            out.push(ESCAPE);
            out.push(ESCAPE_FOR_FF);
            continue;
        }
        // What:     `if byte == ESCAPE` writes `ESCAPE` then `ESCAPE_FOR_FE`.
        // Why:      Escaping the escape byte keeps the encoding unambiguous.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (byte === ESCAPE) { out.push(ESCAPE, ESCAPE_FOR_FE); continue; }
        // ```
        if byte == ESCAPE {
            out.push(ESCAPE);
            out.push(ESCAPE_FOR_FE);
            continue;
        }
        // What:     Push every other byte unchanged.
        // Why:      Only the two special bytes need escaping.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.push(byte);
        // ```
        out.push(byte);
    }
    // What:     `out`. Tail -> return.
    // Why:      Hand the escaped bytes to the frame encoder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Uint8Array(out);
    // ```
    return out;
}

/// What:
///     `pub(super) fn unstuff(encoded: &[u8]) -> Option<Vec<u8>>` reverses byte stuffing.
/// Why:
///     A malformed escape pair or raw `0xFF` makes the record invalid without panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unstuff(encoded: Uint8Array): Uint8Array | undefined { ... }
/// ```
pub(super) fn unstuff(encoded: &[u8]) -> Option<Vec<u8>> {
    // What:     `let mut out = Vec::with_capacity(encoded.len())`. A reusable output buffer.
    // Why:      Decoded bytes never exceed encoded bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out: number[] = [];
    // ```
    let mut out: Vec<u8> = Vec::with_capacity(encoded.len());
    // What:     `let mut index = 0usize`. Index into the encoded slice.
    // Why:      Escape pairs consume two bytes at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = 0;
    // ```
    let mut index: usize = 0;
    // What:     `while index < encoded.len()`. Walk the slice without recursion.
    // Why:      One linear pass keeps the stack bounded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (index < encoded.length) { ... }
    // ```
    while index < encoded.len() {
        // What:     `let byte = encoded[index]`. Copy the next byte by value.
        // Why:      The escape decision reads it once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const byte = encoded[index];
        // ```
        let byte = encoded[index];
        // What:     `if byte == MARK_START` rejects raw `0xFF`.
        // Why:      A valid encoded payload never contains it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (byte === 0xff) return undefined;
        // ```
        if byte == MARK_START {
            return None;
        }
        // What:     `if byte == ESCAPE` reads the second escape byte.
        // Why:      The pair decides whether `0xFF` or `0xFE` was encoded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (byte === 0xfe) { ... }
        // ```
        if byte == ESCAPE {
            // What:     `index + 1` must stay inside the slice.
            // Why:      A dangling escape byte makes the record invalid.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (index + 1 >= encoded.length) return undefined;
            // ```
            if index + 1 >= encoded.len() {
                return None;
            }
            // What:     `let second = encoded[index + 1]`. Read the escape code.
            // Why:      It selects the original byte.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const second = encoded[index + 1];
            // ```
            let second = encoded[index + 1];
            // What:     `if second == ESCAPE_FOR_FF` restores `0xFF`.
            // Why:      That was the mark's first byte.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (second === 0x01) out.push(0xff);
            // ```
            if second == ESCAPE_FOR_FF {
                out.push(MARK_START);
            } else if second == ESCAPE_FOR_FE {
                // What:     `else if second == ESCAPE_FOR_FE` restores `0xFE`.
                // Why:      That was the escape byte itself.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // else if (second === 0x00) out.push(0xfe);
                // ```
                out.push(ESCAPE);
            } else {
                // What:     Any other escape code rejects the payload.
                // Why:      The encoding has only two valid pairs.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // else return undefined;
                // ```
                return None;
            }
            // What:     `index += 2` consumes the pair.
            // Why:      Both encoded bytes belong to one original byte.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // index += 2;
            // ```
            index += 2;
            continue;
        }
        // What:     Push an unescaped byte unchanged.
        // Why:      Every other byte stands for itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.push(byte);
        // ```
        out.push(byte);
        // What:     `index += 1` advances one byte.
        // Why:      One encoded byte produced one output byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // index += 1;
        // ```
        index += 1;
    }
    // What:     `Some(out)`. Tail -> return.
    // Why:      The whole escape stream was valid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Uint8Array(out);
    // ```
    return Some(out);
}

/// What:
///     `pub(super) fn encode_frame(record: &Record) -> io::Result<Vec<u8>>` builds one complete record.
/// Why:
///     The mark,
///     length,
///     escaped payload,
///     and XXH3-64 checksum are written in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeFrame(record: Record): Uint8Array { ... }
/// ```
pub(super) fn encode_frame(record: &Record) -> io::Result<Vec<u8>> {
    // What:     `let payload = encode_payload(record)?`. Serialize the plain record content.
    // Why:      The payload must be complete before it is escaped and framed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const payload = encodePayload(record);
    // ```
    let payload = encode_payload(record)?;
    // What:     `let stuffed = stuff(&payload)`. Escape the payload bytes.
    // Why:      The record body must contain no `0xFF` mark byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stuffed = stuff(payload);
    // ```
    let stuffed = stuff(&payload);
    // What:     Reject an encoded payload above the wire bound.
    // Why:      The reader rejects larger lengths before reading them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stuffed.length > MAX_ENCODED_PAYLOAD_BYTES) throw new Error("record too long");
    // ```
    if stuffed.len() > MAX_ENCODED_PAYLOAD_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "encoded record payload exceeds the maximum record length",
        ));
    }
    // What:     `let mut frame = Vec::with_capacity(...)`. One buffer for the whole frame.
    // Why:      The checksum covers the mark,
    //           length,
    //           and payload together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const frame: number[] = [];
    // ```
    let mut frame: Vec<u8> = Vec::with_capacity(MARK_LEN + LENGTH_LEN + stuffed.len() + CHECKSUM_LEN);
    // What:     Append the fixed mark.
    // Why:      The reader searches for its first byte and verifies all eight.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // frame.push(...MARK);
    // ```
    frame.extend_from_slice(&MARK);
    // What:     `(stuffed.len() as u32).to_le_bytes()` as the length field.
    // Why:      The length is the escaped byte count the reader must read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // frame.push(...u32le(stuffed.length));
    // ```
    frame.extend_from_slice(&(stuffed.len() as u32).to_le_bytes());
    // What:     Append the escaped payload.
    // Why:      It holds the encoded record content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // frame.push(...stuffed);
    // ```
    frame.extend_from_slice(&stuffed);
    // What:     `let checksum = XxHash3_64::oneshot(&frame)`. Hash every byte before the checksum.
    // Why:      Damage to mark,
    //           length,
    //           or payload makes the trailing check fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checksum = xxh3_64(frame);
    // ```
    let checksum = XxHash3_64::oneshot(&frame);
    // What:     Append the checksum as eight little-endian bytes.
    // Why:      The reader can compare it in one integer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // frame.push(...u64le(checksum));
    // ```
    frame.extend_from_slice(&checksum.to_le_bytes());
    // What:     `frame`. Tail -> return.
    // Why:      Hand the complete record bytes to the writer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Uint8Array(frame);
    // ```
    return Ok(frame);
}

/// What:
///     `fn encode_payload(record: &Record) -> io::Result<Vec<u8>>` serializes one record's fields.
/// Why:
///     Keeping the field layout in one function lets decode mirror it byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodePayload(record: Record): Uint8Array { ... }
/// ```
fn encode_payload(record: &Record) -> io::Result<Vec<u8>> {
    // What:     `let mut payload = Vec::new()`. The decoded payload buffer.
    // Why:      Fields are appended in their fixed order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const payload: number[] = [];
    // ```
    let mut payload: Vec<u8> = Vec::new();
    match record {
        Record::Fact(fact) => {
            // What:     `payload.push(TAG_FACT)` marks a track fact.
            // Why:      The decoder dispatches on the first payload byte.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // payload.push(0);
            // ```
            payload.push(TAG_FACT);
            push_path(&mut payload, &fact.path)?;
            // What:     Append size as eight little-endian bytes.
            // Why:      Size is a `u64` field.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // payload.push(...u64le(fact.size));
            // ```
            payload.extend_from_slice(&fact.size.to_le_bytes());
            // What:     Append time in nanoseconds as sixteen little-endian bytes.
            // Why:      Time is an `i128` field that can precede the epoch.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // payload.push(...i128le(fact.timeNanos));
            // ```
            payload.extend_from_slice(&fact.time_nanos.to_le_bytes());
            // What:     `let mut flags = 0_u8`. Presence bits for optional fields.
            // Why:      One byte tells which optional fields follow.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let flags = 0;
            // ```
            let mut flags: u8 = 0;
            if fact.duration_secs.is_some() {
                flags |= FLAG_DURATION;
            }
            if fact.gain.is_some() {
                flags |= FLAG_GAIN;
            }
            if fact.measured_peak.is_some() {
                flags |= FLAG_PEAK;
            }
            if fact.decision_kind.is_some() {
                flags |= FLAG_KIND;
            }
            if fact.measured_by.is_some() {
                flags |= FLAG_IDENTITY;
            }
            if fact.content_id.is_some() {
                flags |= FLAG_CONTENT_ID;
            }
            if fact.gone_since_day.is_some() {
                flags |= FLAG_GONE;
            }
            // What:     Append the presence-byte flags.
            // Why:      The decoder reads this before the optional values.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // payload.push(flags);
            // ```
            payload.push(flags);
            if let Some(value) = fact.duration_secs {
                payload.extend_from_slice(&value.to_le_bytes());
            }
            if let Some(value) = fact.gain {
                payload.extend_from_slice(&value.to_le_bytes());
            }
            if let Some(value) = fact.measured_peak {
                payload.extend_from_slice(&value.to_le_bytes());
            }
            if let Some(kind) = fact.decision_kind {
                payload.push(encode_decision_kind(kind));
            }
            if let Some(identity) = fact.measured_by {
                payload.extend_from_slice(&identity_bytes(identity));
            }
            if let Some(value) = fact.content_id {
                payload.extend_from_slice(&value.to_le_bytes());
            }
            if let Some(day) = fact.gone_since_day {
                payload.extend_from_slice(&day.to_le_bytes());
            }
        }
        Record::ListeningState(state) => {
            // What:     `payload.push(TAG_LISTENING_STATE)` marks a listening state.
            // Why:      The decoder dispatches on the first payload byte.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // payload.push(1);
            // ```
            payload.push(TAG_LISTENING_STATE);
            push_path(&mut payload, &state.path)?;
            // What:     Append position in seconds as eight little-endian bytes.
            // Why:      Position is an `f64` field.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // payload.push(...f64le(state.positionSecs));
            // ```
            payload.extend_from_slice(&state.position_secs.to_le_bytes());
            // What:     Append writing time as sixteen little-endian bytes.
            // Why:      The time is an `i128` field.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // payload.push(...i128le(state.writtenAtNanos));
            // ```
            payload.extend_from_slice(&state.written_at_nanos.to_le_bytes());
        }
    }
    // What:     Reject a decoded payload above the greatest record payload length.
    // Why:      The bound keeps every reader buffer fixed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (payload.length > MAX_RECORD_PAYLOAD_BYTES) throw new Error("record too long");
    // ```
    if payload.len() > MAX_RECORD_PAYLOAD_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "record payload exceeds the maximum record length",
        ));
    }
    // What:     `Ok(payload)`. Tail -> return.
    // Why:      Hand the serialized fields to the frame encoder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Uint8Array(payload);
    // ```
    return Ok(payload);
}

/// What:
///     `fn push_path(payload: &mut Vec<u8>, path: &[u8]) -> io::Result<()>` appends a length-prefixed path.
/// Why:
///     Both record kinds begin with the same path field,
///     and one helper rejects an overlong path before copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushPath(payload: number[], path: Uint8Array): void { ... }
/// ```
fn push_path(
    payload: &mut Vec<u8>,
    path: &[u8],
) -> io::Result<()> {
    // What:     Reject a path longer than the record payload bound.
    // Why:      Its `u32` length prefix and the bound keep frame lengths bounded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (path.length > MAX_RECORD_PAYLOAD_BYTES) throw new Error("path too long");
    // ```
    if path.len() > MAX_RECORD_PAYLOAD_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "track path exceeds the maximum record length",
        ));
    }
    // What:     Append path length as four little-endian bytes.
    // Why:      The decoder needs the exact path byte count before the path bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // payload.push(...u32le(path.length));
    // ```
    payload.extend_from_slice(&(path.len() as u32).to_le_bytes());
    // What:     Append the raw path bytes.
    // Why:      The path is opaque bytes and loses nothing on non-UTF-8 names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // payload.push(...path);
    // ```
    payload.extend_from_slice(path);
    return Ok(());
}

/// What:
///     `fn encode_decision_kind(kind: DecisionKind) -> u8` maps a decision kind to its byte.
/// Why:
///     The on-disk code stays stable while the Rust enum can be renamed or reordered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeDecisionKind(kind: DecisionKind): number { ... }
/// ```
fn encode_decision_kind(kind: DecisionKind) -> u8 {
    match kind {
        DecisionKind::ShortFullScan => return 0,
        DecisionKind::ProbeEstimate => return 1,
        DecisionKind::FullScanExact => return 2,
    }
}
