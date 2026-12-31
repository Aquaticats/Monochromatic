// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Locate MP3 audio after ID3v2 tags and recover gapless timing from Xing,
//!     Info and VBRI metadata.
//!     The reader skips metadata payloads,
//!     validates the optional LAME tag checksum,
//!     and works in sample frames instead of converting through a shared container clock.
//! Why:
//!     MP3 files commonly begin with an ID3v2 metadata tag,
//!     and encoders record encoder delay and trailing padding in a Xing or Info header frame or a VBRI header.
//!     Removing that delay and padding gives gapless playback and a duration that matches the encoded audio.
//!     Ported on 2026-12-31 from FFmpeg n9.1 `libavformat/id3v2.c` and `libavformat/mp3dec.c`,
//!     copyright (c) 2003 Fabrice Bellard.
//!     The relevant FFmpeg functions are `ff_id3v2_match`,
//!     `ff_id3v2_tag_len`,
//!     `mp3_parse_info_tag` and `mp3_parse_vbri_tag`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function firstHeader(input: FileHandle, offset: bigint): [bigint, Uint8Array] {}
//! export function metadata(data: Uint8Array, header: FrameHeader): Timing | undefined {}
//! type Timing = { delay: bigint; end?: bigint };
//! ```

/// What:
///     `rusty_mp3::header::FrameHeader` is the imported Layer III header parser and description.
///     It exposes the version,
///     sample rate,
///     channel mode,
///     CRC-protected flag,
///     side-information length and per-frame sample count.
///     Its sibling `Layer12Header` in the packet reader describes the other MPEG layers.
/// Why:
///     The Xing or Info signature position depends on the MPEG version and channel mode,
///     and the gapless frame count needs the version's samples-per-frame value.
///     Importing the validated header avoids reimplementing the frame field bit layout here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node module parses MP3 headers; the Rust crate in src/vendor/rusty-mp3-decoder supplies it.
/// type FrameHeader = {
///   crcProtected: boolean;
///   sideInfoLen(): number;
///   version: { samplesPerFrame(): number };
/// };
/// ```
use rusty_mp3::header::FrameHeader;

/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module itself,
///     used as `io::Result` and `io::Error`;
///     `ErrorKind` selects `InvalidData` for malformed ID3 headers;
///     `Read` provides exact byte reads;
///     `Seek` and `SeekFrom` move to the byte after a tag or seek’s start.
/// Why:
///     The caller’s source may be a file,
///     memory cursor or held handle,
///     so tag skipping uses only the shared `Read + Seek` interface.
///     Seeking past a tag lets cover art be skipped without allocating the large declared ID3 payload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: FileHandle supplies read, seek and position.
/// // A thrown Error carries a `kind` such as "InvalidData".
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `ID3_HEADER: usize` is the ten-byte size of an ID3v2 header:
///     three signature bytes,
///     one version byte,
///     one revision byte,
///     one flags byte and four synchsafe size bytes.
///     `usize` indexes and sizes byte arrays;
///     its siblings `u32`,
///     `u64` and `isize` would need casts at array operations or are signed.
/// Why:
///     The tag skipper reads four marker bytes first and then this many minus four,
///     and adds the header size (plus an optional footer of the same size) to the tag length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ID3_HEADER = 10;
/// ```
const ID3_HEADER: usize = 10;

/// What:
///     `SYNTHESIS_DELAY: u64` is the combined MPEG Layer III synthesis delay and one sample of alignment,
///     529 samples.
///     `u64` matches sample positions in `Timing`;
///     its siblings `u32`,
///     `usize` and `i64` are narrower,
///     platform-sized or signed.
/// Why:
///     FFmpeg's `mp3_parse_info_tag` adds the MPEG synthesis delay and one sample of alignment.
///     The LAME encoder's delay field excludes this decoder delay,
///     and its padding includes it.
///     Adding this constant to the stored delay and subtracting it from padding converts LAME fields to output trims.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SYNTHESIS_DELAY = 528n + 1n;
/// ```
const SYNTHESIS_DELAY: u64 = 528 + 1;

/// What:
///     `HEADER: usize` is the four-byte MPEG Layer III frame header size.
///     `usize` sizes and offsets arrays;
///     its siblings `u32`,
///     `u64` and `isize` would need casts or are signed.
/// Why:
///     The first four bytes are checked for ID3 markers or a header,
///     and the Xing side-information offset and CRC offset both start after this header.
///     It is public within the parent `mp3` module so `mp3_frames` can share it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const HEADER = 4;
/// ```
pub(super) const HEADER: usize = 4;

/// What:
///     `first_header` seeks past any number of leading ID3v2 tags and returns the resulting byte offset
///     with the first four bytes at that position.
///     `input: &mut R` is a mutable borrow of a source implementing read and seek,
///     and `offset` starts at the current probe position.
///     The returned tuple `(u64, [u8; HEADER])` pairs the new offset with a four-byte array.
/// Why:
///     The caller checks whether a Layer III or other MPEG header starts after the tags.
///     An ID3 prefix can also belong to FLAC or another format,
///     so a non-header result leaves the position at the checked bytes for the next reader.
///     Seeking avoids reading a tag’s declared cover-art payload.
///
/// # Errors
///
/// Returns storage errors unchanged,
/// and `InvalidData` for an invalid ID3 version,
/// a size byte with its top bit set,
/// or an offset addition overflow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstHeader(input: FileHandle, offset: bigint): [bigint, Uint8Array] {
///   while (true) {
///     const prefix = readExactly(input, 4);
///     if (!prefix.startsWith("ID3")) return [offset, prefix];
///     const rest = readExactly(input, 6);
///     if (prefix[3] === 0xff || rest[0] === 0xff) throw invalid("invalid ID3v2 version");
///     const length = readSynchsafe(rest.slice(2));
///     const overhead = rest[1] & 0x10 ? 20 : 10;
///     offset += length + overhead;
///     input.seek(offset);
///   }
/// }
/// ```
pub(crate) fn first_header<R: Read + Seek>(
    input: &mut R,
    mut offset: u64,
) -> io::Result<(u64, [u8; HEADER])> {
    // What:
    //     `prefix` is a zero-initialised four-byte array that each iteration fills with the next marker candidate.
    // Why:
    //     A shared stack array avoids allocating a vector for every tag loop iteration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let prefix = new Uint8Array(4);
    // ```
    let mut prefix = [0; HEADER];
    // What:
    //     This loop reads a four-byte prefix at the current offset and processes each leading ID3v2 tag until the first non-ID3 bytes.
    // Why:
    //     Files can carry more than one ID3v2 tag before the audio frames.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) {
    // ```
    loop {
        // What:
        //     `input.read_exact(&mut prefix)?` fills all four bytes of the borrowed prefix array,
        //     and `?` returns a storage or short-read error early.
        //     `&mut prefix` lends the array for mutation while the call runs.
        // Why:
        //     A partial read may split the ID3 marker itself,
        //     and a storage error must reach the caller unchanged rather than be treated as another format.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await input.readExactly(prefix);
        // ```
        input.read_exact(&mut prefix)?;
        // What:
        //     `prefix.starts_with(b"ID3")` checks whether the four bytes begin with the three-byte ID3 marker,
        //     where `b"ID3"` is a borrowed byte-string literal.
        //     When false, `Ok((offset, prefix))` returns the current offset and those four bytes.
        // Why:
        //     Any non-ID3 bytes are the first candidate audio header or another format’s bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!prefix.subarray(0, 3).every((b, i) => b === "ID3".charCodeAt(i))) return [offset, prefix];
        // ```
        if !prefix.starts_with(b"ID3") {
            return Ok((offset, prefix));
        }
        // What:
        //     `rest` is a six-byte array for the bytes after the first four ID3 header bytes:
        //     one revision byte,
        //     one flags byte and four synchsafe length bytes.
        //     `&mut rest` lends it to `read_exact`.
        // Why:
        //     The remaining header fields are needed to validate the version and compute the tag length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let rest = new Uint8Array(6);
        // await input.readExactly(rest);
        // ```
        let mut rest = [0; ID3_HEADER - HEADER];
        input.read_exact(&mut rest)?;
        // What:
        //     This guard rejects version or revision byte `u8::MAX` (0xff).
        //     FFmpeg's `ff_id3v2_match` rejects those values before accepting a tag.
        // Why:
        //     A 0xff version or revision is not a valid ID3v2 marker and likely a damaged or unrelated prefix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (prefix[3] === 0xff || rest[0] === 0xff) throw invalid("invalid ID3v2 version");
        // ```
        if prefix[3] == u8::MAX || rest[0] == u8::MAX {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "invalid ID3v2 version",
            ));
        }
        // What:
        //     `length: u64 = 0` accumulates the four synchsafe size bytes from `rest[2..]`.
        //     `for &byte in &rest[2..]` iterates the borrowed subslice by copying each byte.
        // Why:
        //     A synchsafe length stores seven useful bits per byte,
        //     so the loop shifts the accumulator left seven and ORs the next low seven bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let length = 0n;
        // for (const byte of rest.subarray(2)) {
        //   if ((byte & 0x80) !== 0) throw invalid("invalid ID3v2 size");
        //   length = (length << 7n) | BigInt(byte);
        // }
        // ```
        let mut length = 0_u64;
        for &byte in &rest[2..] {
            // What:
            //     `byte & 0x80 != 0` tests the top bit of a synchsafe size byte.
            // Why:
            //     A set top bit means the tag size is not synchsafe and cannot be trusted to seek safely.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if ((byte & 0x80) !== 0) throw invalid("invalid ID3v2 size");
            // ```
            if byte & 0x80 != 0 {
                return Err(io::Error::new(ErrorKind::InvalidData, "invalid ID3v2 size"));
            }
            // What:
            //     `(length << 7) | u64::from(byte)` shifts in seven bits and adds this byte’s low bits.
            // Why:
            //     This is the synchsafe base-128 length decoding from the ID3v2 header.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // length = (length << 7n) | BigInt(byte);
            // ```
            length = (length << 7) | u64::from(byte);
        }
        // What:
        //     `overhead` is the header size plus a possible footer of the same size.
        //     The `if rest[1] & 0x10 == 0` expression chooses `ID3_HEADER` without a footer or `ID3_HEADER * 2` with one.
        // Why:
        //     The optional ID3v2.4 footer flag (0x10) is as long as its header and is excluded from the declared tag size.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const overhead = (rest[1] & 0x10) === 0 ? 10n : 20n;
        // ```
        let overhead = if rest[1] & 0x10 == 0 {
            ID3_HEADER
        } else {
            ID3_HEADER * 2
        };
        // What:
        //     `offset.checked_add(length + overhead as u64)` computes the byte position after this tag,
        //     returning `None` on `u64` overflow.
        //     `let Some(next) = ... else` returns the fixed overflow error before seeking.
        //     `as u64` widens the small header overhead after the addition is known to fit.
        // Why:
        //     A malformed tag size large enough to overflow must not wrap the file position to a small offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = offset + length + overhead;
        // if (next > 0xFFFFFFFFFFFFFFFFn) throw invalid("ID3v2 offset overflow");
        // offset = next;
        // ```
        let Some(next) = offset.checked_add(length + overhead as u64) else {
            // `Err(...)` returns the fixed invalid-data error for the overflowing tag length.
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "ID3v2 offset overflow",
            ));
        };
        // `offset = next` stores the checked position after the current ID3 tag.
        offset = next;
        // What:
        //     `input.seek(SeekFrom::Start(offset))?` moves the source to the first byte after the tag.
        // Why:
        //     Seeking skips the tag payload without allocating or reading cover art,
        //     and a storage error propagates unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await input.seek(offset);
        // ```
        input.seek(SeekFrom::Start(offset))?;
    }
}

/// What:
///     `Timing` is the gapless presentation interval in sample frames per channel,
///     measured from the first audio frame after the tags.
///     `delay` is the encoder priming and decoder filter delay to discard at the beginning,
///     and `end` is one past the last audible frame including the initial delay,
///     or `None` when unknown.
///     `Option<u64>` is `bigint | undefined`;
///     its sibling `Result` would make an unknown end an error.
///     `#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]` generates copying,
///     printing,
///     zero-delay/unknown-end default construction and equality for tests.
/// Why:
///     Using sample frames for duration,
///     seeks and packet clipping avoids double-trimming and keeps all readers on one unit.
///     The default record represents an untagged file with no delay and unknown end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Timing = { delay: bigint; end?: bigint };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Timing {
    /// What:
    ///     `delay: u64` is the number of sample frames per channel to discard from the beginning,
    ///     including LAME's encoder delay and the decoder filter delay.
    ///     `u64` matches sample positions;
    ///     its siblings `u32`,
    ///     `usize` and `i64` are narrower,
    ///     platform-sized or signed.
    /// Why:
    ///     The playback clock starts at this offset so priming samples never reach the player.
    pub delay: u64,
    /// What:
    ///     `end: Option<u64>` is one past the last audible frame including the initial delay,
    ///     or `None` when the file supplies no frame count.
    ///     `Option` is explained on `Timing`;
    ///     `Some` carries a frame position and `None` keeps unknown as a normal state.
    /// Why:
    ///     A declared frame count and padding define the exact stop point,
    ///     while untagged files need playback to continue to physical EOF instead.
    pub end: Option<u64>,
}

/// What:
///     `field` reads a big-endian 32-bit integer at a byte offset in a borrowed slice,
///     returning `None` when fewer than four bytes remain.
///     `bytes: &[u8]` borrows the packet or tag bytes read-only,
///     and `offset: usize` is the byte index to decode from.
///     `Option<u32>` is `number | undefined` because a short tag has no such field.
/// Why:
///     Tag fields are four-byte network-order words at unaligned offsets,
///     and gathering four bytes into an array avoids an unaligned pointer read.
///     One helper serves the Xing flags,
///     frame count,
///     VBRI count and the packed LAME delay word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function field(bytes: Uint8Array, offset: number): number | undefined {
///   if (offset + 4 > bytes.length) return undefined;
///   return new DataView(bytes.buffer, bytes.byteOffset + offset, 4).getUint32(0, false);
/// }
/// ```
fn field(
    bytes: &[u8],
    offset: usize,
) -> Option<u32> {
    // What:
    //     `bytes.get(offset..)?.first_chunk::<4>()?` slices from `offset`,
    //     returns early with `None` when out of range,
    //     then asks for exactly four bytes and returns early with `None` when fewer remain.
    //     `raw` borrows a `&[u8; 4]` view of those bytes, and `*raw` copies the array out.
    //     `?` on `Option` is Rust's early return for an absent value.
    // Why:
    //     Reading only through bounds-checked slices keeps a truncated tag from panicking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = bytes.subarray(offset, offset + 4);
    // if (raw.length < 4) return undefined;
    // return (raw[0] << 24) | (raw[1] << 16) | (raw[2] << 8) | raw[3];
    // ```
    let raw = bytes.get(offset..)?.first_chunk::<4>()?;
    // `u32::from_be_bytes(*raw)` decodes the copied four-byte array as big-endian and wraps it in `Some`.
    return Some(u32::from_be_bytes(*raw));
}

/// What:
///     `tag_checksum` computes CRC-16/ARC over the bytes of a LAME tag and the frame prefix before its stored checksum.
///     `prefix: &[u8]` borrows the bytes read-only,
///     and the returned `u16` is the 16-bit checksum.
///     `u16` is an unsigned 16-bit integer matching the stored checksum width;
///     its siblings `u32`,
///     `u64` and `usize` are wider than the two-byte field.
/// Why:
///     A LAME tag can protect its delay and padding fields with this checksum.
///     The reflected form of the standard 0x8005 polynomial is 0xa001,
///     and the written checksum is compared against this result before trusting the trim fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tagChecksum(prefix: Uint8Array): number {
///   let crc = 0;
///   for (const byte of prefix) {
///     crc ^= byte;
///     for (let bit = 0; bit < 8; bit++) {
///       crc = (crc >>> 1) ^ ((crc & 1) ? 0xa001 : 0);
///     }
///   }
///   return crc & 0xffff;
/// }
/// ```
fn tag_checksum(prefix: &[u8]) -> u16 {
    // What:
    //     `crc: u16 = 0` starts the reflected CRC register at zero.
    // Why:
    //     FFmpeg initializes its `ff_crcA001_update` checksum to zero before reading the tag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let crc = 0;
    // ```
    let mut crc = 0_u16;
    // What:
    //     `for &byte in prefix` walks the borrowed byte slice by copying each byte.
    // Why:
    //     Every byte of the frame prefix and LAME fields contributes to the checksum in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const byte of prefix) {
    // ```
    for &byte in prefix {
        // What:
        //     `crc ^= u16::from(byte)` XORs the next byte into the low bits of the checksum register.
        // Why:
        //     This is the input step of the byte-at-a-time CRC-16/ARC algorithm.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // crc ^= byte;
        // ```
        crc ^= u16::from(byte);
        // What:
        //     `for _ in 0..u8::BITS` runs eight bit steps, one per bit of the byte just mixed in.
        //     `u8::BITS` is the constant eight for an unsigned 8-bit byte.
        // Why:
        //     The reflected CRC shifts its register one bit per iteration for each input byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let bit = 0; bit < 8; bit++) {
        // ```
        for _ in 0..u8::BITS {
            // What:
            //     `feedback` is `0xa001` when the low bit of `crc` is set and zero otherwise;
            //     the `if crc & 1 != 0` expression chooses the reflected polynomial constant.
            // Why:
            //     A set low bit calls for XORing the reflected 0x8005 polynomial after the shift.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const feedback = (crc & 1) !== 0 ? 0xa001 : 0;
            // ```
            let feedback = if crc & 1 != 0 { 0xa001 } else { 0 };
            // What:
            //     `(crc >> 1) ^ feedback` shifts the register right one bit and XORs the polynomial when needed.
            // Why:
            //     This is the reflected CRC-16/ARC update step.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // crc = (crc >>> 1) ^ feedback;
            // ```
            crc = (crc >> 1) ^ feedback;
        }
    }
    // `crc` is returned as the completed 16-bit checksum.
    return crc;
}

/// What:
///     `is_nonzero` reports whether a borrowed byte is not zero.
///     `byte: &u8` borrows one byte from a slice iterator so the predicate matches the iterator item type.
///     Its sibling `is_zero` tests the opposite value for the VBRI zero-gap check.
/// Why:
///     Naming the test keeps the side-information and VBRI scans as iterator methods without an avoidable closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNonzero(byte: number): boolean { return byte !== 0; }
/// ```
fn is_nonzero(byte: &u8) -> bool {
    // `*byte != 0` reads the borrowed byte and compares it with zero.
    return *byte != 0;
}

/// What:
///     `is_zero` reports whether a borrowed byte equals zero.
///     `byte: &u8` borrows one byte from a slice iterator so the predicate matches the iterator item type.
///     Its sibling `is_nonzero` tests the opposite value for the side-information zero check.
/// Why:
///     Naming the test keeps the VBRI gap scan as an iterator method without an avoidable closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isZero(byte: number): boolean { return byte === 0; }
/// ```
fn is_zero(byte: &u8) -> bool {
    // `*byte == 0` reads the borrowed byte and compares it with zero.
    return *byte == 0;
}

/// What:
///     `trims` reads the two 12-bit LAME priming and padding fields from a recognized encoder’s tag.
///     `data: &[u8]` borrows the whole metadata frame,
///     `offset: usize` is where the LAME extension starts,
///     and `protected` says whether the MPEG frame carries a CRC.
///     The returned `Option<(u64, u64)>` pairs `(delay, padding)` in output samples,
///     with `None` for an unknown vendor or a failed checksum.
///     `Option` is explained on `Timing`;
///     the tuple is a plain two-number pair with no named record.
/// Why:
///     An unknown vendor’s ancillary bytes cannot safely determine where the music begins,
///     so only `LAME`,
///     `Lavc` and `Lavf` tags contribute trims.
///     A LAME or CRC-protected tag can carry a CRC-16 checksum,
///     and an invalid checksum must not remove samples on the basis of damaged fields,
///     as the `lame_tag_crc_controls_the_audible_interval` test verifies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trims(data: Uint8Array, offset: number, protected: boolean): [bigint, bigint] | undefined {
///   const extension = data.subarray(offset);
///   if (extension.length < 4) return undefined;
///   const vendor = extension.subarray(0, 4);
///   if (!["LAME", "Lavc", "Lavf"].some((v) => bytesEqual(vendor, v))) return undefined;
///   if ((protected || vendor === "LAME") && extension.length >= 36) {
///     const expected = readU16(extension, 34);
///     if (expected !== 0 && expected !== tagChecksum(data.subarray(0, offset + 34))) return undefined;
///   }
///   const value = field(extension, 20) & 0xffffff;
///   return [BigInt(value >>> 12) + SYNTHESIS_DELAY, max(0n, BigInt(value & 0xfff) - SYNTHESIS_DELAY)];
/// }
/// ```
fn trims(
    data: &[u8],
    offset: usize,
    protected: bool,
) -> Option<(u64, u64)> {
    // What:
    //     `data.get(offset..)?` borrows the bytes from the LAME extension start or returns `None` if out of range.
    //     `first_chunk::<4>()?` then borrows the four-byte vendor signature or returns `None` when short.
    // Why:
    //     The extension holds the vendor string first,
    //     and a tag shorter than four bytes cannot identify its vendor safely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extension = data.subarray(offset);
    // if (extension.length < 4) return undefined;
    // const vendor = extension.subarray(0, 4);
    // ```
    let extension = data.get(offset..)?;
    let vendor = extension.first_chunk::<4>()?;
    // What:
    //     `matches!(vendor, b"LAME" | b"Lavc" | b"Lavf")` checks whether the borrowed four-byte vendor signature equals one of the three recognized byte strings.
    // Why:
    //     Only those encoder tags are known to store delay and padding in the fields read below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!["LAME", "Lavc", "Lavf"].some((v) => bytesEqual(vendor, v))) return undefined;
    // ```
    if !matches!(vendor, b"LAME" | b"Lavc" | b"Lavf") {
        return None;
    }
    // What:
    //     This `if` with a `&& let` chain first tests whether the frame is CRC-protected or the vendor is LAME,
    //     then borrows bytes 34 through 35 of the extension when they exist.
    //     `bytes` borrows the two stored tag-checksum bytes.
    // Why:
    //     Those cases may carry the optional LAME tag CRC,
    //     and reading it when present lets a damaged tag fall back to no trims.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((protected || vendor === "LAME") && extension.length >= 36) {
    //   const bytes = extension.subarray(34, 36);
    // ```
    if (protected || vendor == b"LAME")
        && let Some(bytes) = extension.get(34..36)
    {
        // What:
        //     `u16::from_be_bytes([bytes[0], bytes[1]])` combines the two checksum bytes into a big-endian 16-bit number.
        //     `expected` is the checksum stored in the tag.
        // Why:
        //     A written zero asks the reader to ignore the tag CRC,
        //     while any other value must match the recomputed prefix checksum.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = (bytes[0] << 8) | bytes[1];
        // ```
        let expected = u16::from_be_bytes([bytes[0], bytes[1]]);
        // What:
        //     This guard returns `None` when the stored checksum is nonzero and differs from `tag_checksum(&data[..offset + 34])`.
        //     `&data[..offset + 34]` borrows the frame prefix through the music CRC before the stored tag CRC.
        // Why:
        //     A mismatched checksum means the delay and padding fields are not trustworthy,
        //     and the test `lame_tag_crc_controls_the_audible_interval` expects the untrimmed interval in that case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (expected !== 0 && expected !== tagChecksum(data.subarray(0, offset + 34))) return undefined;
        // ```
        if expected != 0 && expected != tag_checksum(&data[..offset + 34]) {
            return None;
        }
    }
    // What:
    //     `value` reads four bytes at extension offset 20 with `field`,
    //     propagates a short-tag `None` with `?`,
    //     and masks with `0x00ff_ffff` to keep the low 24 bits.
    //     The three bytes starting at extension offset 21 hold the 12-bit delay followed by the 12-bit padding;
    //     reading one preceding byte lets a four-byte read cover them.
    // Why:
    //     The LAME tag packs both 12-bit trim fields into one 24-bit word at extension offset 21.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = field(extension, 20) & 0xffffff;
    // ```
    let value = field(extension, 20)? & 0x00ff_ffff;
    // What:
    //     `delay` is the high 12 bits of `value` plus `SYNTHESIS_DELAY`,
    //     widened to `u64`.
    // Why:
    //     The encoder delay field excludes the decoder’s synthesis delay,
    //     so the stored count must gain that constant to become an output sample trim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delay = BigInt(value >>> 12) + SYNTHESIS_DELAY;
    // ```
    let delay = u64::from(value >> 12) + SYNTHESIS_DELAY;
    // What:
    //     `padding` is the low 12 bits of `value` with `SYNTHESIS_DELAY` subtracted using `saturating_sub`,
    //     which floors at zero when padding is shorter than the decoder delay.
    // Why:
    //     The LAME padding field includes the decoder delay,
    //     so subtracting the constant gives the trailing output frames to drop;
    //     a tiny zero-clamped padding prevents underflow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const padding = max(0n, BigInt(value & 0xfff) - SYNTHESIS_DELAY);
    // ```
    let padding = u64::from(value & 0xfff).saturating_sub(SYNTHESIS_DELAY);
    // `Some((delay, padding))` wraps the two trims in the present optional variant and returns them.
    return Some((delay, padding));
}

/// What:
///     `timing` builds a `Timing` from a frame count,
///     delay and padding.
///     `header: &FrameHeader` borrows the validated frame header for the version’s samples-per-frame,
///     `packets: u32` is the declared number of MPEG audio frames,
///     and `delay` and `padding` are in sample frames.
/// Why:
///     It uses the declared number of MPEG audio frames only when it is nonzero,
///     because a zero count leaves the end unknown and lets playback continue to physical EOF.
///     A `u32` frame count times at most 1152 samples fits in `u64`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function timing(header: FrameHeader, packets: number, delay: bigint, padding: bigint): Timing {
///   const frames = BigInt(packets) * BigInt(header.version.samplesPerFrame());
///   const end = packets !== 0 ? max(0n, frames - padding) : undefined;
///   return { delay, end };
/// }
/// ```
fn timing(
    header: &FrameHeader,
    packets: u32,
    delay: u64,
    padding: u64,
) -> Timing {
    // What:
    //     `frames` multiplies the declared packet count by the header version’s samples per frame,
    //     widening both operands to `u64`.
    // Why:
    //     The total untrimmed sample count is the base from which end padding is subtracted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const frames = BigInt(packets) * BigInt(header.version.samplesPerFrame());
    // ```
    let frames = u64::from(packets) * header.version.samples_per_frame() as u64;
    // What:
    //     `end` is `Some(frames.saturating_sub(padding))` when `packets` is nonzero,
    //     or `None` when it is zero.
    //     `(packets != 0).then_some(...)` builds the option from the boolean in one expression.
    // Why:
    //     A zero count in a Xing header means no frame total was declared,
    //     and `saturating_sub` prevents padding from wrapping the end below zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = packets !== 0 ? max(0n, frames - padding) : undefined;
    // ```
    let end = (packets != 0).then_some(frames.saturating_sub(padding));
    // What:
    //     `Timing { delay, end }` assembles the two fields into the returned record.
    // Why:
    //     All callers need the same delay and one-past-end representation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { delay, end };
    // ```
    return Timing {
        delay,
        end,
    };
}

/// What:
///     `metadata` recognizes a Xing or Info tag,
///     or a Fraunhofer VBRI version-one tag,
///     inside a metadata frame that occupies bytes but contributes no decoded samples.
///     `data: &[u8]` borrows the complete frame bytes and `header: &FrameHeader` describes its layout.
///     The returned `Option<Timing>` is `Timing | undefined` because most audio frames carry no timing tag.
/// Why:
///     A zeroed side-information area distinguishes a tag frame from incidental text in an audio payload.
///     The timing packet must be skipped during playback and its declared counts applied to the gapless clock.
///     The Xing fields and TOC layout follow FFmpeg’s `mp3_parse_info_tag`;
///     the VBRI version-one signature follows `mp3_parse_vbri_tag`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function metadata(data: Uint8Array, header: FrameHeader): Timing | undefined {
///   const side = 4 + (header.crcProtected ? 2 : 0);
///   const offset = 4 + header.sideInfoLen();
///   if (data.subarray(side, offset).some((b) => b !== 0)) return undefined;
///   if (data.subarray(offset, offset + 4) is "Xing" or "Info") return parseXing(data, offset, header);
///   const vbri = 4 + 32;
///   if (data.subarray(vbri, vbri + 6) is "VBRI\0\1" && data.subarray(offset, vbri).every((b) => b === 0)) {
///     return timing(header, field(data, vbri + 14), 0n, 0n);
///   }
///   return undefined;
/// }
/// ```
pub(super) fn metadata(
    data: &[u8],
    header: &FrameHeader,
) -> Option<Timing> {
    // What:
    //     `side` is the first byte after the MPEG header and optional two-byte CRC.
    //     The `if header.crc_protected` expression adds two only for a CRC-protected frame.
    // Why:
    //     The zero side-information check starts at this byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const side = 4 + (header.crcProtected ? 2 : 0);
    // ```
    let side = HEADER + if header.crc_protected { 2 } else { 0 };
    // What:
    //     `offset` is the signature position after the four-byte header and the header’s side information.
    //     The signature position excludes the CRC even on a protected frame,
    //     matching FFmpeg’s `xing_offtbl` offsets for MPEG version and channel mode.
    // Why:
    //     Both the Xing/Info signature and the zeroed side-information check use this position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const offset = 4 + header.sideInfoLen();
    // ```
    let offset = HEADER + header.side_info_len();
    // What:
    //     `data.get(side..offset)?` borrows the side-information area between header/CRC and signature.
    //     `.iter().any(is_nonzero)` returns true when any byte there is nonzero;
    //     that makes this function return `None`.
    // Why:
    //     A zeroed side-information area distinguishes a metadata frame from incidental text in audio data.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (data.subarray(side, offset).some(isNonzero)) return undefined;
    // ```
    if data.get(side..offset)?.iter().any(is_nonzero) {
        // A nonzero side-information byte means this frame is ordinary audio, not a metadata tag.
        return None;
    }
    // What:
    //     `if matches!(data.get(offset..)?.first_chunk::<4>()?, b"Xing" | b"Info")` checks the four signature bytes at `offset`.
    //     `matches!` compares them against either Xing or Info byte strings.
    // Why:
    //     Xing marks a variable-bitrate tag frame and Info marks a constant-bitrate tag frame,
    //     and both use the same field layout for frame count and delay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (data.subarray(offset, offset + 4) is "Xing" or "Info") {
    // ```
    if matches!(data.get(offset..)?.first_chunk::<4>()?, b"Xing" | b"Info") {
        // What:
        //     `flags` is the four-byte field after the signature; its low bits say which optional fields follow.
        //     `next` starts at `offset + 8`, just after the signature and flags.
        // Why:
        //     The optional fields follow the flags in fixed order:
        //     frame count,
        //     byte count,
        //     a 100-byte table of contents and quality.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const flags = field(data, offset + 4)!;
        // let next = offset + 8;
        // ```
        let flags = field(data, offset + 4)?;
        let mut next = offset + 8;
        // What:
        //     `packets` is the frame count field when flag bit 1 is set,
        //     read and advancing `next` by four bytes,
        //     or zero when the flag is absent.
        //     The `if flags & 1 != 0` expression chooses between the read count and zero.
        // Why:
        //     A tag without a frame-count field leaves the total unknown rather than pretending it is zero packets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let packets = 0;
        // if ((flags & 1) !== 0) { packets = field(data, next)!; next += 4; }
        // ```
        let packets = if flags & 1 != 0 {
            // `count` reads the declared frame count from the field at `next`.
            let count = field(data, next)?;
            // `next += 4` moves past the frame-count field for the fields that follow.
            next += 4;
            // The `if` branch produces the declared count as `packets`.
            count
        } else {
            // `0` marks the absent frame-count field so the end stays unknown.
            0
        };
        // What:
        //     The three following guards advance `next` past optional fields when their flags are set:
        //     bit 2 skips the four-byte byte count,
        //     bit 4 skips the 100-byte table of contents,
        //     and bit 8 skips the four-byte quality field.
        // Why:
        //     The LAME extension starts after whichever optional fields are present,
        //     so the offset must advance by the exact field widths.
        //     The TOC provides approximate byte positions and cannot establish exact sample positions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((flags & 2) !== 0) next += 4;
        // if ((flags & 4) !== 0) next += 100;
        // if ((flags & 8) !== 0) next += 4;
        // ```
        if flags & 2 != 0 {
            next += 4;
        }
        if flags & 4 != 0 {
            next += 100;
        }
        if flags & 8 != 0 {
            next += 4;
        }
        // What:
        //     `trims(data, next, header.crc_protected).unwrap_or_default()` reads delay and padding at the extension start,
        //     or substitutes `(0, 0)` when the vendor is unknown or the checksum fails.
        //     `unwrap_or_default()` unwraps `Some` or uses the tuple type's default on `None`;
        //     its sibling `unwrap_or(value)` would take an explicit fallback instead.
        // Why:
        //     A tag without valid LAME trims still contributes a frame count and duration,
        //     so missing trims fall back to no delay or padding instead of discarding the timing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [delay, padding] = trims(data, next, header.crcProtected) ?? [0n, 0n];
        // ```
        let (delay, padding) = trims(data, next, header.crc_protected).unwrap_or_default();
        // What:
        //     `Some(timing(header, packets, delay, padding))` builds the timing record and wraps it as present.
        // Why:
        //     The caller treats any `Some` timing as a metadata frame to skip and apply to the clock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return timing(header, packets, delay, padding);
        // ```
        return Some(timing(header, packets, delay, padding));
    }
    /// What:
    ///     `VBRI: usize = HEADER + 32` is the byte offset where Fraunhofer’s VBRI version-one tag starts,
    ///     always 32 bytes after the MPEG header.
    ///     `usize` indexes bytes;
    ///     its siblings `u32`,
    ///     `u64` and `isize` would need casts or are signed.
    /// Why:
    ///     The VBRI signature and frame-count field are at fixed offsets from that position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const VBRI = 4 + 32;
    /// ```
    const VBRI: usize = HEADER + 32;
    // What:
    //     The first check compares six bytes at `VBRI` with `b"VBRI\x00\x01"`;
    //     the second check ensures every byte between the signature offset and `VBRI` is zero.
    //     The `if ... && ...` requires both conditions:
    //     a version-one VBRI signature and a zeroed area before it.
    // Why:
    //     VBRI version one is the layout this reader understands,
    //     and requiring zero bytes before it prevents incidental audio payload text from claiming the tag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytesEqual(data.subarray(VBRI, VBRI + 6), "VBRI\\0\\1") && data.subarray(offset, VBRI).every((b) => b === 0)) {
    // ```
    if data.get(VBRI..VBRI + 6)? == b"VBRI\x00\x01" {
        // What:
        //     `data.get(offset..VBRI)?` borrows the bytes between the side-information offset and the VBRI signature,
        //     and `.iter().all(is_zero)` is true only when every one of them is zero.
        // Why:
        //     Only a completely zeroed gap before the signature counts as a metadata frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!data.subarray(offset, VBRI).every(isZero)) return undefined;
        // ```
        if !data.get(offset..VBRI)?.iter().all(is_zero) {
            return None;
        }
        // What:
        //     `Some(timing(header, field(data, VBRI + 14)?, 0, 0))` reads the frame count at VBRI offset 14
        //     and builds timing with zero delay and zero padding.
        // Why:
        //     VBRI declares a frame count but no LAME-style delay or padding fields here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return timing(header, field(data, VBRI + 14)!, 0n, 0n);
        // ```
        return Some(timing(header, field(data, VBRI + 14)?, 0, 0));
    }
    // `None` returns the absent optional value when the frame is neither Xing/Info nor VBRI.
    return None;
}
