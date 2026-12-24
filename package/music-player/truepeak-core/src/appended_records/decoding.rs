//! Payload decoding and the bounds-checked cursor for the appended-record file.

/// Import the decision vocabulary decoded from fact records.
/// What:
///     `DecisionKind` is the three-way tag for a full short scan,
///     a probe estimate,
///     or a full exact scan.
/// Why:
///     The stored kind byte maps back to the shared enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DecisionKind } from "../decision";
/// ```
use crate::decision::DecisionKind;
/// Import the cache identity stored beside a measurement.
/// What:
///     `CacheIdentity` is the four-part measurement identity decoded from 28 bytes.
/// Why:
///     A fact yields the same identity type the private cache uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CacheIdentity } from "../policy";
/// ```
use crate::policy::CacheIdentity;
/// Import the payload bound checked before path allocation.
/// What:
///     `MAX_RECORD_PAYLOAD_BYTES` is the greatest decoded payload and path length.
/// Why:
///     A damaged length prefix cannot request an unbounded path buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_RECORD_PAYLOAD_BYTES } from "./encoding";
/// ```
use super::encoding::{
    ALL_FLAGS,
    FLAG_CONTENT_ID,
    FLAG_DURATION,
    FLAG_GAIN,
    FLAG_GONE,
    FLAG_IDENTITY,
    FLAG_KIND,
    FLAG_PEAK,
    MAX_RECORD_PAYLOAD_BYTES,
    TAG_FACT,
    TAG_LISTENING_STATE,
};
/// Import the plain record content types.
/// What:
///     `ListeningState`,
///     `Record`,
///     and `TrackFact` are constructed by the payload decoders.
/// Why:
///     The reader hands these types to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ListeningState, Record, TrackFact } from "./types";
/// ```
use super::types::{
    ListeningState,
    Record,
    TrackFact,
};

/// What:
///     `fn decode_decision_kind(code: u8) -> Option<DecisionKind>` reads the stored kind byte.
/// Why:
///     An unknown byte makes the record invalid instead of guessing a decision kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeDecisionKind(code: number): DecisionKind | undefined { ... }
/// ```
fn decode_decision_kind(code: u8) -> Option<DecisionKind> {
    match code {
        0 => return Some(DecisionKind::ShortFullScan),
        1 => return Some(DecisionKind::ProbeEstimate),
        2 => return Some(DecisionKind::FullScanExact),
        _ => return None,
    }
}

/// What:
///     `pub(super) fn decode_payload(payload: &[u8]) -> Option<Record>` decodes one unstuffed payload.
/// Why:
///     The reader turns verified payload bytes into the plain record types with bounds checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodePayload(payload: Uint8Array): Record | undefined { ... }
/// ```
pub(super) fn decode_payload(payload: &[u8]) -> Option<Record> {
    // What:     `let mut cursor = Cursor::new(payload)`. A bounds-checked reading position.
    // Why:      Every field read advances one cursor and cannot panic on short input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = new ByteCursor(payload);
    // ```
    let mut cursor = Cursor::new(payload);
    // What:     Read the first payload byte as the record tag.
    // Why:      It selects fact or listening-state field order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tag = reader.u8();
    // ```
    let tag = cursor.read_u8()?;
    // What:     `let record = match tag { ... }`. Dispatch on the tag.
    // Why:      Each content type has its own fixed field order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = tag === TAG_FACT ? decodeFact(reader) : tag === TAG_LISTENING_STATE ? decodeState(reader) : undefined;
    // ```
    let record = match tag {
        TAG_FACT => decode_fact(&mut cursor)?,
        TAG_LISTENING_STATE => decode_listening_state(&mut cursor)?,
        _ => return None,
    };
    // What:     Reject trailing bytes after the record content.
    // Why:      A known record length must equal its decoded field width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!reader.atEnd()) return undefined;
    // ```
    if !cursor.at_end() {
        return None;
    }
    // What:     `Some(record)`. Tail -> return.
    // Why:      The payload decoded completely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return record;
    // ```
    return Some(record);
}

/// What:
///     `fn decode_fact(cursor: &mut Cursor<'_>) -> Option<Record>` reads one fact payload.
/// Why:
///     Fact fields and optional flags stay in one place mirroring `encode_payload`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeFact(reader: ByteCursor): Record { ... }
/// ```
fn decode_fact(cursor: &mut Cursor<'_>) -> Option<Record> {
    let path = cursor.read_path()?;
    let size = cursor.read_u64()?;
    let time_nanos = cursor.read_i128()?;
    let flags = cursor.read_u8()?;
    // What:     Reject unknown presence bits.
    // Why:      A later format that adds fields must raise the format version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((flags & ~ALL_FLAGS) !== 0) return undefined;
    // ```
    if (flags & !ALL_FLAGS) != 0 {
        return None;
    }
    // What:     `let duration_secs = ...`. Read the duration only when its bit is set.
    // Why:      Optional fields appear in fixed order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const durationSecs = flags & FLAG_DURATION ? reader.f64() : undefined;
    // ```
    let duration_secs = if (flags & FLAG_DURATION) != 0 {
        Some(cursor.read_f64()?)
    } else {
        None
    };
    let gain = if (flags & FLAG_GAIN) != 0 {
        Some(cursor.read_f32()?)
    } else {
        None
    };
    let measured_peak = if (flags & FLAG_PEAK) != 0 {
        Some(cursor.read_f32()?)
    } else {
        None
    };
    let decision_kind = if (flags & FLAG_KIND) != 0 {
        Some(decode_decision_kind(cursor.read_u8()?)?)
    } else {
        None
    };
    let measured_by = if (flags & FLAG_IDENTITY) != 0 {
        Some(cursor.read_identity()?)
    } else {
        None
    };
    let content_id = if (flags & FLAG_CONTENT_ID) != 0 {
        Some(cursor.read_u128()?)
    } else {
        None
    };
    let gone_since_day = if (flags & FLAG_GONE) != 0 {
        Some(cursor.read_u32()?)
    } else {
        None
    };
    // What:     `Some(Record::Fact(TrackFact { ... }))`. Tail -> return.
    // Why:      Hand the decoded plain fact to the reader callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: "fact", fact: { path, size, timeNanos, ... } };
    // ```
    return Some(Record::Fact(TrackFact {
        path,
        size,
        time_nanos,
        duration_secs,
        gain,
        measured_peak,
        decision_kind,
        measured_by,
        content_id,
        gone_since_day,
    }));
}

/// What:
///     `fn decode_listening_state(cursor: &mut Cursor<'_>) -> Option<Record>` reads one listening state.
/// Why:
///     Its field order mirrors the listening-state branch of `encode_payload`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeListeningState(reader: ByteCursor): Record { ... }
/// ```
fn decode_listening_state(cursor: &mut Cursor<'_>) -> Option<Record> {
    let path = cursor.read_path()?;
    let position_secs = cursor.read_f64()?;
    let written_at_nanos = cursor.read_i128()?;
    // What:     `Some(Record::ListeningState(...))`. Tail -> return.
    // Why:      Hand the decoded listening state to the reader callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: "listeningState", state: { path, positionSecs, writtenAtNanos } };
    // ```
    return Some(Record::ListeningState(ListeningState {
        path,
        position_secs,
        written_at_nanos,
    }));
}

/// A bounds-checked reading position over one decoded payload slice.
/// What:
///     `Cursor` holds borrowed payload bytes and the next byte index.
/// Why:
///     Small checked readers keep malformed payloads from panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ByteCursor { constructor(private bytes: Uint8Array, private pos = 0) {} }
/// ```
struct Cursor<'a> {
    /// The decoded payload bytes being read.
    bytes: &'a [u8],
    /// Next byte offset to read.
    position: usize,
}

/// Bounds-checked field readers for one payload cursor.
impl<'a> Cursor<'a> {
    /// What:
    ///     `fn new(bytes: &'a [u8]) -> Cursor<'a>` starts at the first byte.
    /// Why:
    ///     Every decode begins at payload offset zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new ByteCursor(bytes) { this.pos = 0; }
    /// ```
    fn new(bytes: &'a [u8]) -> Cursor<'a> {
        return Cursor {
            bytes,
            position: 0,
        };
    }

    /// What:
    ///     `fn read_bytes(&mut self, len: usize) -> Option<&[u8]>` borrows the next `len` bytes.
    /// Why:
    ///     All wider reads share one bounds check.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readBytes(len: number): Uint8Array | undefined { ... }
    /// ```
    fn read_bytes(
        &mut self,
        len: usize,
    ) -> Option<&'a [u8]> {
        let end = self.position.checked_add(len)?;
        if end > self.bytes.len() {
            return None;
        }
        let slice = &self.bytes[self.position..end];
        self.position = end;
        return Some(slice);
    }

    /// What:
    ///     `fn read_u8(&mut self) -> Option<u8>` reads one byte.
    /// Why:
    ///     Tags,
    ///     flags,
    ///     and decision-kind codes are one byte each.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readU8(): number | undefined { ... }
    /// ```
    fn read_u8(&mut self) -> Option<u8> {
        let bytes = self.read_bytes(1)?;
        return Some(bytes[0]);
    }

    /// What:
    ///     `fn read_u32(&mut self) -> Option<u32>` reads four little-endian bytes.
    /// Why:
    ///     Gone days and the path length use this width.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readU32(): number | undefined { ... }
    /// ```
    fn read_u32(&mut self) -> Option<u32> {
        let bytes = self.read_bytes(4)?;
        return Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
    }

    /// What:
    ///     `fn read_u64(&mut self) -> Option<u64>` reads eight little-endian bytes.
    /// Why:
    ///     File size uses this width.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readU64(): bigint | undefined { ... }
    /// ```
    fn read_u64(&mut self) -> Option<u64> {
        let bytes = self.read_bytes(8)?;
        return Some(u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]));
    }

    /// What:
    ///     `fn read_u128(&mut self) -> Option<u128>` reads sixteen little-endian bytes.
    /// Why:
    ///     Content IDs use this width.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readU128(): bigint | undefined { ... }
    /// ```
    fn read_u128(&mut self) -> Option<u128> {
        let bytes = self.read_bytes(16)?;
        let mut array: [u8; 16] = [0_u8; 16];
        array.copy_from_slice(bytes);
        return Some(u128::from_le_bytes(array));
    }

    /// What:
    ///     `fn read_i128(&mut self) -> Option<i128>` reads sixteen little-endian bytes signed.
    /// Why:
    ///     Times in nanoseconds use this width.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readI128(): bigint | undefined { ... }
    /// ```
    fn read_i128(&mut self) -> Option<i128> {
        let bytes = self.read_bytes(16)?;
        let mut array: [u8; 16] = [0_u8; 16];
        array.copy_from_slice(bytes);
        return Some(i128::from_le_bytes(array));
    }

    /// What:
    ///     `fn read_f32(&mut self) -> Option<f32>` reads four little-endian bytes as a float.
    /// Why:
    ///     Gain and measured peak use `f32`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readF32(): number | undefined { ... }
    /// ```
    fn read_f32(&mut self) -> Option<f32> {
        let bytes = self.read_bytes(4)?;
        return Some(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
    }

    /// What:
    ///     `fn read_f64(&mut self) -> Option<f64>` reads eight little-endian bytes as a float.
    /// Why:
    ///     Duration and position use `f64`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readF64(): number | undefined { ... }
    /// ```
    fn read_f64(&mut self) -> Option<f64> {
        let bytes = self.read_bytes(8)?;
        return Some(f64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]));
    }

    /// What:
    ///     `fn read_path(&mut self) -> Option<Vec<u8>>` reads a `u32` length and that many bytes.
    /// Why:
    ///     Paths are opaque bytes,
    ///     so this is the one length-prefixed field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readPath(): Uint8Array | undefined { ... }
    /// ```
    fn read_path(&mut self) -> Option<Vec<u8>> {
        let len = self.read_u32()? as usize;
        // What:     Reject a path length above the record payload bound before allocating.
        // Why:      A damaged length cannot request an unbounded allocation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (len > MAX_RECORD_PAYLOAD_BYTES) return undefined;
        // ```
        if len > MAX_RECORD_PAYLOAD_BYTES {
            return None;
        }
        let bytes = self.read_bytes(len)?;
        return Some(bytes.to_vec());
    }

    /// What:
    ///     `fn read_identity(&mut self) -> Option<CacheIdentity>` reads the fixed 28-byte identity.
    /// Why:
    ///     Its byte order matches `identity_bytes` in the private cache.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readIdentity(): CacheIdentity | undefined { ... }
    /// ```
    fn read_identity(&mut self) -> Option<CacheIdentity> {
        let bytes = self.read_bytes(28)?;
        let policy_id = u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]);
        let meter_id = u64::from_le_bytes([
            bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15],
        ]);
        let decoder_stack_id = u64::from_le_bytes([
            bytes[16], bytes[17], bytes[18], bytes[19], bytes[20], bytes[21], bytes[22], bytes[23],
        ]);
        let schema_version = u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]);
        return Some(CacheIdentity {
            policy_id,
            meter_id,
            decoder_stack_id,
            schema_version,
        });
    }

    /// What:
    ///     `fn at_end(&self) -> bool` says whether every payload byte was consumed.
    /// Why:
    ///     A valid record has no trailing bytes after its last field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// atEnd(): boolean { return this.pos === this.bytes.length; }
    /// ```
    fn at_end(&self) -> bool {
        return self.position == self.bytes.len();
    }
}
