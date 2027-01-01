// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Walk the chunks of a Core Audio Format file and collect the fields playback needs:
//!     the audio description,
//!     the optional magic cookie,
//!     the optional packet table and the audio data range.
//!     Each CAF chunk is a four-byte tag,
//!     a big-endian eight-byte length and a body;
//!     the `data` length may be -1 meaning "to the end of the file".
//! Why:
//!     The packet table may follow the audio chunk,
//!     so playback must walk the headers to collect all three before it can index packets.
//!     File details needs only the description's counts and may stop at truncated indexes.
//!     The port follows FFmpeg n9.1 `libavformat/cafdec.c`,
//!     copyright 2007 Justin Ruggles and 2009 Peter Ross.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Sections = { format: Format; cookie?: Uint8Array; table?: Uint8Array; start: number; length: number; valid?: number };
//! export function scan<R>(input: R, origin: number, complete: boolean, summary: boolean): Sections;
//! ```

/// What:
///     `Format` is the parsed CAF audio description from `caf_format.rs`,
///     and `invalid` is the invalid-data error builder the parent `caf` module defines.
/// Why:
///     The walker reads the description through the shared parser
///     and reports a bad chunk layout with the same error shape as the rest of the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Format, invalid } from './caf_format.ts';
/// ```
use super::{
    Format,
    invalid,
};
/// What:
///     `METADATA_LIMIT` and `PACKET_LIMIT` are the MP4 reader's byte allowances for
///     retained metadata tables and one compressed packet,
///     shared so both containers accept the same largest file parts.
///     `METADATA_LIMIT` is 16 MiB and `PACKET_LIMIT` is 8 MiB.
/// Why:
///     Both transports feed the same AAC and ALAC decoders,
///     and a crafted CAF length must not make the reader allocate beyond those bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { METADATA_LIMIT, PACKET_LIMIT } from './mp4_playback.ts';
/// ```
use crate::mp4_playback::{
    METADATA_LIMIT,
    PACKET_LIMIT,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result`,
///     and `Read`,
///     `Seek` and `SeekFrom` are the traits and seek instruction for reading and skipping bytes.
/// Why:
///     Skipped chunk bodies are sought over instead of read,
///     so an unrelated chunk never allocates its payload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a source with read() and seek(), and an Error type.
/// ```
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `section` reads one twelve-byte CAF chunk header and returns its four-byte tag
///     and length as a signed 64-bit integer.
///     `i64` is the signed 64-bit integer (its siblings `u32` and `u64` are unsigned),
///     chosen because CAF writes -1 for a `data` chunk of unknown length.
/// Why:
///     The chunk length decides which bytes belong to a chunk and where the next header starts,
///     and the EOF-terminated audio length is the one negative value the format uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function section(input: ReadSeek): [tag: Uint8Array, length: bigint] {
///   const header = new Uint8Array(12);
///   input.readExactly(header);
///   return [header.subarray(0, 4), new DataView(header.buffer).getBigInt64(4, false)];
/// }
/// ```
fn section(input: &mut impl Read) -> io::Result<([u8; 4], i64)> {
    // What:
    //     `let mut header = [0; 12];` is a twelve-byte zeroed array for the tag and length.
    // Why:
    //     A fixed read fills the whole chunk header without allocating.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = new Uint8Array(12);
    // ```
    let mut header = [0; 12];
    // Read exactly the twelve header bytes; a short chunk returns its error.
    input.read_exact(&mut header)?;
    // What:
    //     `Ok((*header.first_chunk()..., i64::from_be_bytes(*header.last_chunk()...)))`
    //     copies the first four bytes as the tag and reads the last eight as a big-endian signed length.
    //     `first_chunk()` and `last_chunk()` return fixed-size views when the array is long enough,
    //     `*` copies the array out of the view,
    //     `expect(...)` states the twelve-byte array guarantees the length.
    // Why:
    //     One header holds both the tag and the length the caller needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [header.slice(0, 4), new DataView(header.buffer).getBigInt64(4, false)];
    // ```
    return Ok((
        *header.first_chunk().expect("chunk tag"),
        i64::from_be_bytes(*header.last_chunk().expect("chunk size")),
    ));
}

/// What:
///     `metadata` reads `size` bytes of a chunk into a new heap buffer after checking the metadata allowance.
///     `input` is the byte source and `size: u64` the declared chunk length.
/// Why:
///     A metadata length comes straight from the file,
///     so it must never become an unchecked allocation request.
///     `Vec<u8>` is the growable owned byte list (its siblings `&[u8]` and `[u8; N]` borrow or fix the size).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function metadata(input: ReadSeek, size: number): Uint8Array {
///   if (size > METADATA_LIMIT) throw invalid("CAF metadata exceeds the audio metadata allowance");
///   const bytes = new Uint8Array(size);
///   input.readExactly(bytes);
///   return bytes;
/// }
/// ```
fn metadata(
    input: &mut impl Read,
    size: u64,
) -> io::Result<Vec<u8>> {
    // What:
    //     The comparison rejects a length above the shared metadata allowance.
    //     `METADATA_LIMIT as u64` widens the `usize` constant for comparison with the 64-bit length.
    // Why:
    //     The reader keeps metadata buffers only up to the allowance MP4 also uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (size > METADATA_LIMIT) throw invalid("CAF metadata exceeds the audio metadata allowance");
    // ```
    if size > METADATA_LIMIT as u64 {
        return Err(invalid("CAF metadata exceeds the audio metadata allowance"));
    }
    // What:
    //     `vec![0; size as usize]` allocates a zero-filled buffer of the checked length.
    //     `vec![value; count]` is the repeat macro for a growable list,
    //     and `as usize` narrows the length for allocation.
    // Why:
    //     The buffer receives the chunk's bytes in one exact read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new Uint8Array(size);
    // ```
    let mut bytes = vec![0; size as usize];
    // Read exactly the declared bytes into the buffer.
    input.read_exact(&mut bytes)?;
    // The owned copy outlives `input`'s borrow, so the caller keeps it beside its table cursor.
    return Ok(bytes);
}

/// What:
///     `size` reads one compressed packet length from a packet table.
///     CAF encodes lengths as a variable-length number with seven data bits per byte
///     and the top bit set while more bytes follow.
///     `bytes: &mut &[u8]` is a mutable borrow of a borrowed slice cursor:
///     the outer `&mut` lets this function advance the caller's view,
///     while the inner `&[u8]` is the remaining table bytes.
/// Why:
///     AAC and ALAC packet tables store every packet's byte length this way,
///     and a crafted length must not exceed the shared packet allowance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function size(cursor: { bytes: Uint8Array }): number {
///   let value = 0;
///   while (true) {
///     if (cursor.bytes.length === 0) throw invalid("truncated CAF packet size");
///     const next = cursor.bytes[0]; cursor.bytes = cursor.bytes.subarray(1);
///     value = (value << 7) | (next & 127);
///     if (value > PACKET_LIMIT) throw invalid("CAF audio packet exceeds the compressed packet allowance");
///     if ((next & 128) === 0) return value;
///   }
/// }
/// ```
pub(super) fn size(bytes: &mut &[u8]) -> io::Result<u64> {
    // What:
    //     `let mut value = 0_u64;` is the running length, accumulating seven bits per table byte.
    //     `0_u64` is a typed literal whose `_u64` suffix picks unsigned 64-bit.
    // Why:
    //     A packet length needs accumulation across the variable-length bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let value = 0n;
    // ```
    let mut value = 0_u64;
    // Read one byte at a time until a byte's continuation bit is clear.
    loop {
        // What:
        //     `let Some((&next, rest)) = bytes.split_first() else { return Err(...); }`
        //     reads the next byte by value and the rest of the slice,
        //     returning an invalid-data error when the table ends mid-length.
        //     `split_first()` returns `Some((&byte, rest))` or `None` on an empty slice,
        //     and the pattern destructures it.
        // Why:
        //     A packet table that ends inside a length cannot describe a packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cursor.bytes.length === 0) throw invalid("truncated CAF packet size");
        // const next = cursor.bytes[0], rest = cursor.bytes.subarray(1);
        // ```
        let Some((&next, rest)) = bytes.split_first() else {
            return Err(invalid("truncated CAF packet size"));
        };
        // Advance the caller's cursor past the byte just read.
        *bytes = rest;
        // What:
        //     `(value << 7) | u64::from(next & 127)` shifts the accumulated length up seven bits
        //     and ORs in this byte's low seven data bits.
        //     `<<` is a left shift,
        //     `|` is bitwise OR,
        //     `& 127` masks off the continuation bit,
        //     and `u64::from` widens the byte.
        // Why:
        //     Seven data bits per byte is the base-128 encoding CAF lengths use.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // value = (value << 7n) | BigInt(next & 127);
        // ```
        value = (value << 7) | u64::from(next & 127);
        // What:
        //     The comparison rejects an accumulated length above the shared packet allowance.
        // Why:
        //     The decoder later reserves that many bytes,
        //     and the allowance bounds the largest accepted packet.
        if value > PACKET_LIMIT as u64 {
            return Err(invalid(
                "CAF audio packet exceeds the compressed packet allowance",
            ));
        }
        // What:
        //     `if next & 128 == 0 { return Ok(value); }` ends the length when the continuation bit is clear.
        //     `128` is the top bit (`0x80`) that marks another byte follows.
        // Why:
        //     The last byte of a length has its continuation bit clear.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((next & 128) === 0) return value;
        // ```
        if next & 128 == 0 {
            return Ok(value);
        }
    }
}

/// What:
///     `Sections` is the fields one pass over CAF chunk headers gathered.
///     `cookie` and `table` are optional buffers:
///     a chunk absent from the file is `None`,
///     and an empty `Vec` means the walk skipped the bytes deliberately.
/// Why:
///     The description parser and packet index need these values,
///     and keeping them in one record lets the walk return them together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sections = { format: Format; cookie?: Uint8Array; table?: Uint8Array; start: number; length: number; valid?: number };
/// ```
pub(super) struct Sections {
    /// What:
    ///     `format` is the checked audio description from the `desc` chunk.
    /// Why:
    ///     Every later check and decode reads the stream's format from it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// format: Format;
    /// ```
    pub(super) format: Format,
    /// What:
    ///     `cookie: Option<Vec<u8>>` holds the `kuki` chunk body when the file has one.
    ///     `Option<T>` is Rust's `T | undefined`;
    ///     its sibling `Result` carries an error instead of absence.
    /// Why:
    ///     Compressed formats need a cookie,
    ///     while PCM and G.711 files may have none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cookie?: Uint8Array;
    /// ```
    pub(super) cookie: Option<Vec<u8>>,
    /// What:
    ///     `table: Option<Vec<u8>>` holds the `pakt` packet table body when the file has one.
    /// Why:
    ///     Compressed packets store their lengths there,
    ///     while fixed-size PCM needs no table.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// table?: Uint8Array;
    /// ```
    pub(super) table: Option<Vec<u8>>,
    /// What:
    ///     `start: u64` is the absolute byte address of the first packet,
    ///     after the four-byte edit count at the front of the `data` chunk.
    ///     `u64` holds byte addresses of large files (its siblings `u32` and `usize` are narrower or machine-sized).
    /// Why:
    ///     Packet offsets are relative to this address.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// start: number;
    /// ```
    pub(super) start: u64,
    /// What:
    ///     `length: u64` is the byte length of the audio data after the edit count.
    /// Why:
    ///     The packet lengths must add up to this length,
    ///     and fixed-size files derive their duration from it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// length: number;
    /// ```
    pub(super) length: u64,
    /// What:
    ///     `valid: Option<u64>` holds the valid frame count a summary read got from the packet table.
    /// Why:
    ///     File details needs only this count to report duration without building the index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// valid?: number;
    /// ```
    pub(super) valid: Option<u64>,
}

/// What:
///     `scan` reads the CAF descriptor and skips unrelated chunks,
///     stopping once the audio and the fields playback needs are known.
///     `input` is the byte source,
///     `origin: u64` its starting offset,
///     `complete: bool` says whether a `data` chunk of length -1 can be measured to the file end,
///     and `summary: bool` makes it read only the counts file details needs.
/// Why:
///     File details uses just the fixed count fields,
///     while playback needs all compressed lengths,
///     and seeking over skipped chunks keeps a large metadata chunk out of memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scan(input: ReadSeek, origin: number, complete: boolean, summary: boolean): Sections { ... }
/// ```
pub(super) fn scan<R: Read + Seek>(
    input: &mut R,
    origin: u64,
    complete: bool,
    summary: bool,
) -> io::Result<Sections> {
    // What:
    //     `let mut prefix = [0; 52]; input.read_exact(&mut prefix)?;` reads the file header and description chunk together.
    //     The first six bytes are the `caff` signature and version,
    //     then two flag bytes,
    //     then a `desc` chunk header of eight bytes and a thirty-two-byte description.
    //     `52` is the sum of those fixed widths.
    // Why:
    //     One read verifies the signature and the description before any chunk walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = new Uint8Array(52);
    // input.readExactly(prefix);
    // ```
    let mut prefix = [0; 52];
    input.read_exact(&mut prefix)?;
    // What:
    //     The condition requires the `caff\0\x01` signature,
    //     a `desc` tag right after the eight-byte file header and a description length of exactly 32 bytes.
    //     `b"caff\x00\x01"` is a byte string literal holding the four signature letters and version 1.
    // Why:
    //     This reader supports CAF version 1 with a 32-byte audio description.
    //     Any other layout needs a different reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!startsWith(prefix, "caff\0\x01") || !equals(prefix.subarray(8, 12), "desc") || readU64BE(prefix, 12) !== 32n) {
    //   throw invalid("missing CAF version or audio description");
    // }
    // ```
    if &prefix[..6] != b"caff\x00\x01"
        || &prefix[8..12] != b"desc"
        || prefix[12..20] != 32_u64.to_be_bytes()
    {
        return Err(invalid("missing CAF version or audio description"));
    }
    // What:
    //     `Format::read(prefix.last_chunk().expect("CAF descriptor"))?` parses the thirty-two description bytes.
    //     `prefix.last_chunk()` is the last 32-byte chunk of the 52-byte array,
    //     and `?` returns a layout error early.
    // Why:
    //     The format is needed before the walk can decide which chunks matter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const format = Format.read(prefix.subarray(20, 52));
    // ```
    let format = Format::read(prefix.last_chunk().expect("CAF descriptor"))?;
    // `valid` will hold the summary frame count from the packet table; `None` until then.
    let mut valid = None;
    // What:
    //     `let Some(mut cursor) = origin.checked_add(52) else { return Err(...); }` computes the absolute offset after the description.
    //     `checked_add` returns `Some(sum)` unless the addition overflows,
    //     and `cursor` is mutable so the walk can move it.
    // Why:
    //     Chunk lengths are added to this offset,
    //     and a wrapped address would read the wrong bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cursor = origin + 52;
    // if (!Number.isSafeInteger(cursor)) throw invalid("CAF description position overflow");
    // ```
    let Some(mut cursor) = origin.checked_add(52) else {
        return Err(invalid("CAF description position overflow"));
    };
    // These optional values hold the chunks as they are found during the walk.
    let mut cookie = None;
    let mut table = None;
    let mut audio = None;
    // What:
    //     `let (start, length) = loop { ... };` walks chunk headers until a `break value` returns the audio start and length.
    //     `loop` repeats until a `break` inside leaves the loop with a value.
    // Why:
    //     The chunks may come in any order,
    //     and the walk ends only when the audio and the fields the caller needs have arrived.
    let (start, length) = loop {
        // Read the next chunk's tag and declared length.
        let (tag, raw_size) = section(input)?;
        // What:
        //     `let Some(body) = cursor.checked_add(12) else { ... }` is the absolute offset of this chunk's body.
        //     Every chunk header is twelve bytes.
        // Why:
        //     `data` and `kuki` addresses are computed from the body offset.
        let Some(body) = cursor.checked_add(12) else {
            return Err(invalid("CAF chunk position overflow"));
        };
        // What:
        //     `let len = if raw_size == -1 && tag == *b"data" && complete { ... } else { ... };`
        //     resolves the chunk length.
        //     A `data` chunk of length -1 in a complete file is measured to the file end by seeking there and back;
        //     any other negative length is an invalid-data error.
        //     `raw_size == -1` tests the signed length for the EOF marker,
        //     `*b"data"` copies the four-byte tag out for comparison,
        //     and `SeekFrom::End(0)` is an absolute seek to the file end.
        // Why:
        //     A growing recording can omit the final `data` length until it is complete,
        //     and only a complete file can measure it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const len = rawSize === -1n && equals(tag, 'data') && complete
        //   ? input.seekToEnd() - body
        //   : rawSize < 0n ? throw invalid("negative CAF chunk size") : rawSize;
        // ```
        let len = if raw_size == -1 && tag == *b"data" && complete {
            let end = input.seek(SeekFrom::End(0))?;
            input.seek(SeekFrom::Start(body))?;
            let Some(length) = end.checked_sub(body) else {
                return Err(invalid("CAF audio beyond EOF"));
            };
            length
        } else {
            match u64::try_from(raw_size) {
                Ok(length) => length,
                Err(_) => return Err(invalid("negative CAF chunk size")),
            }
        };
        // What:
        //     `let Some(end) = body.checked_add(len) else { ... }` is the absolute offset just past this chunk's body.
        // Why:
        //     The next chunk header starts there,
        //     and the walk seeks to it when the chunk is skipped.
        let Some(end) = body.checked_add(len) else {
            return Err(invalid("CAF chunk end overflow"));
        };
        // What:
        //     `match &tag { ... }` acts on the chunk tags this reader reads,
        //     with `_ => {}` skipping every other chunk.
        //     `&tag` borrows the tag for matching as a byte-string pattern.
        // Why:
        //     Only `desc`,
        //     `data`,
        //     `kuki` and `pakt` affect playback;
        //     all other chunks are sought over.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (tagText) { case 'desc': ...; case 'data': ...; case 'kuki': ...; case 'pakt': ...; }
        // ```
        match &tag {
            // A second description chunk is a malformed file.
            b"desc" => return Err(invalid("duplicate CAF description")),
            // The data chunk holds an edit count followed by the audio bytes.
            b"data" => {
                // A repeated data chunk or one with only its edit count is invalid.
                if audio.is_some() || len <= 4 {
                    return Err(invalid("invalid CAF audio range"));
                }
                // What:
                //     `audio = Some((body + 4, len - 4));` records the audio start after the four-byte edit count and its remaining length.
                //     `Some((...))` wraps the pair,
                //     `body + 4` skips the edit count,
                //     and `len - 4` is the audio bytes.
                // Why:
                //     CAF keeps a count of edit operations in the first four bytes of `data`,
                //     and sample bytes start after it.
                audio = Some((body + 4, len - 4));
            }
            // A magic cookie matters only for compressed descriptions, which have no fixed bytes per packet.
            b"kuki" if format.bytes == 0 => {
                // A second cookie is a malformed file.
                if cookie.is_some() {
                    return Err(invalid("duplicate CAF magic cookie"));
                }
                // What:
                //     `cookie = Some(if summary && format.tag == *b"aac " { ... } else { ... });`
                //     stores the cookie body or a deliberate empty marker.
                //     A summary read of an AAC file needs no cookie because rate,
                //     channels and presentation length are container fields;
                //     other summaries keep at most the first fifty bytes (the FLAC or ALAC fixed header),
                //     and playback reads the whole chunk via `metadata`.
                //     `Vec::new()` is an empty owned byte list,
                //     and `len.min(50)` is the smaller of the chunk length and the fixed header size.
                // Why:
                //     File details must not allocate a large cookie it will not parse.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // cookie = summary && equals(format.tag, 'aac ') ? new Uint8Array(0)
                //   : metadata(input, summary ? Math.min(len, 50) : len);
                // ```
                cookie = Some(if summary && format.tag == *b"aac " {
                    Vec::new()
                } else {
                    let size = if summary { len.min(50) } else { len };
                    metadata(input, size)?
                });
            }
            // A packet table matters only for compressed descriptions.
            b"pakt" if format.bytes == 0 => {
                // A second packet table is a malformed file.
                if table.is_some() {
                    return Err(invalid("duplicate CAF packet table"));
                }
                // What:
                //     `table = Some(if summary { ... } else { metadata(input, len)? });` stores the packet table.
                //     A summary reads only the first sixteen bytes of counts to learn the valid frame count:
                //     the packet count and the valid frame count,
                //     checked against the table length and the fixed frames per packet if there are any.
                //     Otherwise playback reads the whole table into memory.
                // Why:
                //     File details reports duration from the valid frame count
                //     without building the packet index.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // table = summary ? readCountsOnly(input, len) : metadata(input, len);
                // ```
                table = Some(if summary {
                    // A summary needs at least the twenty-four fixed bytes of a packet table.
                    if len < 24 {
                        return Err(invalid("short CAF packet table"));
                    }
                    // What:
                    //     `let mut counts = [0; 16]; input.read_exact(&mut counts)?;` reads the two 64-bit counts.
                    //     The first eight bytes are the packet count and the next eight the valid frame count;
                    //     the priming and remainder fields after them are not needed for a summary.
                    // Why:
                    //     Both counts bound whether the table can describe the stream.
                    let mut counts = [0; 16];
                    input.read_exact(&mut counts)?;
                    // What:
                    //     `u64::from_be_bytes(*counts.first_chunk()...)` reads the packet count,
                    //     and the same on `last_chunk` reads the valid frame count.
                    // Why:
                    //     The packet count must fit the bytes of the table,
                    //     and the valid frame count must fit the coded packets.
                    let count = u64::from_be_bytes(*counts.first_chunk().expect("packet count"));
                    let frames =
                        u64::from_be_bytes(*counts.last_chunk().expect("valid frame count"));
                    // What:
                    //     The condition rejects a zero count,
                    //     a count above the bytes the table could hold,
                    //     a zero valid frame count,
                    //     or a valid count needing more packets than the table has.
                    //     `frames.div_ceil(u64::from(format.frames))` rounds the frame count up to whole packets
                    //     when the format declares a fixed frames-per-packet value.
                    // Why:
                    //     A table that fails these bounds cannot describe a complete stream.
                    if count == 0
                        || count > len - 24
                        || frames == 0
                        || (format.frames != 0 && frames.div_ceil(u64::from(format.frames)) > count)
                    {
                        return Err(invalid("invalid CAF table counts"));
                    }
                    // Record the valid frame count for file details.
                    valid = Some(frames);
                    // Nothing more of the table is needed; store a deliberate empty marker.
                    Vec::new()
                } else {
                    // Playback reads the whole table so it can index every packet.
                    metadata(input, len)?
                });
            }
            // Any other chunk (peak,
            // information,
            // free space and so on) is skipped by seeking to its end below.
            _ => {}
        }
        // What:
        //     `if let Some(range) = audio && (format.bytes != 0 || (table.is_some() && (cookie.is_some() || format.tag == *b"flac"))) { break range; }`
        //     leaves the walk once the audio and the fields this format needs are all present.
        //     A fixed-width PCM or G.711 description needs no cookie or table;
        //     a compressed one needs its table,
        //     and its cookie unless it is FLAC,
        //     whose first frame may carry its configuration.
        //     `if let Some(...) = ... && ...` is a let-chain testing both at once.
        // Why:
        //     Stopping early lets a held source finish without reading trailing peak or metadata chunks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (audio !== undefined && (format.bytes !== 0 || (table !== undefined && (cookie !== undefined || equals(format.tag, 'flac'))))) {
        //   break audio;
        // }
        // ```
        if let Some(range) = audio
            && (format.bytes != 0
                || (table.is_some() && (cookie.is_some() || format.tag == *b"flac")))
        {
            break range;
        }
        // Skip the rest of this chunk's body to reach the next chunk header.
        input.seek(SeekFrom::Start(end))?;
        // Record the next chunk's header offset for the loop.
        cursor = end;
    };
    // What:
    //     `Ok(Sections { ... })` wraps the collected fields as the walk's success result.
    //     `format`,
    //     `cookie`,
    //     `table`,
    //     `start`,
    //     `length` and `valid` are shorthand field initialisation from the locals.
    // Why:
    //     The caller receives every field one pass over the headers could gather.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { format, cookie, table, start, length, valid };
    // ```
    return Ok(Sections {
        format,
        cookie,
        table,
        start,
        length,
        valid,
    });
}
