// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Walk the child chunks of an AIFF FORM and find the COMM format and the SSND sound block.
//!     AIFF is chunked in the IFF style:
//!     each chunk is a four-byte identifier,
//!     a big-endian four-byte byte count and a payload padded to an even length.
//! Why:
//!     Playback needs the format before the samples,
//!     but the two chunks may come in either order,
//!     and a held source must not read past what it needs.
//!     The port follows FFmpeg n9.1 `libavformat/aiffdec.c` `aiff_read_header`,
//!     copyright 2006 Patrick Guimond (LGPL 2.1 or later).
//!     Apple AIFF-C section 3 recommends recognizing the required chunks directly,
//!     and a version chunk is only needed to diagnose missing fields.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Header = { format: Format; start: number };
//! export function read(source: ReadSeek, origin: number, complete: boolean): Header;
//! ```

/// What:
///     `Format` is the parsed COMM record from `aiff_format.rs`,
///     and `invalid` builds the invalid-data error that file defines.
/// Why:
///     The walker parses COMM through the shared format code and reports bad layouts with one error shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Format, invalid } from './aiff_format.ts';
/// ```
use super::format::{
    Format,
    invalid,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result`,
///     `Error` is the shared error type,
///     `ErrorKind` names the broad category,
///     and `Read` and `Seek` are the traits a source implements.
/// Why:
///     Skipping a chunk seeks instead of reading its payload,
///     so a metadata chunk never allocates or reads its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an Error with a kind, and a source with read() and seek().
/// ```
use std::io::{
    self,
    Error,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `HEADER_BYTES: u64 = 2 * size_of::<u32>() as u64` is the eight-byte size of an IFF chunk header:
///     four identifier bytes and four count bytes.
///     `size_of::<u32>()` asks the compiler for four,
///     `as u64` widens it for offset arithmetic,
///     and `u64` is the offset type (its siblings `u32` and `usize` are narrower or machine-sized).
/// Why:
///     Every chunk header and the fixed fields of SSND are the same eight bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEADER_BYTES = 8;
/// ```
const HEADER_BYTES: u64 = 2 * size_of::<u32>() as u64;

/// What:
///     `Header` is a validated AIFF format and the absolute byte offset of its first sample frame.
/// Why:
///     Playback reads every sample from `start` with the checked widths in `format`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Header = { format: Format; start: number };
/// ```
pub(super) struct Header {
    /// What:
    ///     `format` is the parsed COMM record:
    ///     channel count,
    ///     frame count,
    ///     sample rate and the selected sample encoding.
    /// Why:
    ///     Every later read decodes with this record and computes offsets from its stored width.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// format: Format;
    /// ```
    pub(super) format: Format,
    /// What:
    ///     `start: u64` is the absolute byte address of the first sample frame in the source.
    ///     `u64` holds addresses in large files (its siblings `u32` and `usize` are narrower or machine-sized).
    /// Why:
    ///     The FORM may start at a nonzero origin and SSND may carry an alignment offset,
    ///     and seeks use this absolute address.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// start: number;
    /// ```
    pub(super) start: u64,
}

/// What:
///     `chunk` reads one IFF chunk header and returns its four-byte identifier and big-endian length.
/// Why:
///     Reads the header once,
///     including the alignment padding bytes that follow an odd payload.
///     The returned length excludes both the header and the pad byte.
///     A chunk header near the end of the file must not wrap the byte arithmetic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chunk(source: ReadSeek): [id: Uint8Array, length: number] {
///   const header = new Uint8Array(8);
///   source.readExactly(header);
///   return [header.subarray(0, 4), new DataView(header.buffer).getUint32(4, false)];
/// }
/// ```
fn chunk(source: &mut impl Read) -> io::Result<([u8; 4], u64)> {
    // What:
    //     `let mut bytes = [0; HEADER_BYTES as usize];` makes an eight-byte zeroed array for the header.
    //     `as usize` narrows the constant for the array length.
    // Why:
    //     One fixed read fills the whole header without allocating.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new Uint8Array(8);
    // ```
    let mut bytes = [0; HEADER_BYTES as usize];
    // Read exactly the eight header bytes; a short read returns its error.
    source.read_exact(&mut bytes)?;
    // What:
    //     `[bytes[0], bytes[1], bytes[2], bytes[3]]` copies the first four bytes into the identifier array.
    //     Square brackets index the array by byte.
    // Why:
    //     The identifier is compared as four bytes against `FORM`,
    //     `COMM` and `SSND`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const id = bytes.slice(0, 4);
    // ```
    let id = [bytes[0], bytes[1], bytes[2], bytes[3]];
    // What:
    //     `u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]])` reads the chunk length big-endian,
    //     and `u64::from(length)` widens it for offset arithmetic.
    // Why:
    //     IFF counts are unsigned 32-bit bytes,
    //     and file offsets are 64-bit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = new DataView(bytes.buffer).getUint32(4, false);
    // ```
    let length = u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    // What:
    //     `Ok((id, u64::from(length)))` wraps the identifier and widened length as a success pair.
    // Why:
    //     The caller needs both to skip or parse the chunk body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [id, length];
    // ```
    return Ok((id, u64::from(length)));
}

/// What:
///     `read` scans through COMM and SSND only and returns the validated header.
///     `source` is the seekable byte source,
///     `origin` its starting offset,
///     and `complete` says whether the whole file is available.
/// Why:
///     A held source need not supply any trailing metadata,
///     and scanning stops as soon as both required chunks are checked.
///     An unsupported form or a sound block before its format on a held source is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(source: ReadSeek, origin: number, complete: boolean): Header {
///   // walk FORM children until COMM and SSND are both found
/// }
/// ```
pub(super) fn read(
    source: &mut (impl Read + Seek),
    origin: u64,
    complete: bool,
) -> io::Result<Header> {
    // Read the eight-byte FORM chunk header.
    let (id, size) = chunk(source)?;
    // What:
    //     The condition rejects a file that does not start with `FORM` or whose declared size is too small for the form type.
    //     `&id != b"FORM"` compares the identifier bytes against the four FORM bytes,
    //     and `size < 4` requires room for the four-byte AIFF or AIFC type that follows.
    // Why:
    //     AIFF always starts with a FORM chunk,
    //     and a smaller size cannot hold the type field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!equals(id, 'FORM') || size < 4) throw invalid("missing AIFF FORM");
    // ```
    if &id != b"FORM" || size < 4 {
        return Err(invalid("missing AIFF FORM"));
    }
    // What:
    //     `origin.checked_add(HEADER_BYTES + size)` computes the absolute end of the FORM chunk,
    //     returning `Some(end)` only when the sum fits in `u64`.
    //     The `let Some(...) = ... else` returns an invalid-data error on overflow.
    // Why:
    //     Chunk walking must stay inside the FORM,
    //     and a declared size near the integer limit must not wrap around the source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const limit = origin + 8 + size;
    // if (!Number.isSafeInteger(limit)) throw invalid("AIFF FORM offset overflow");
    // ```
    let Some(limit) = origin.checked_add(HEADER_BYTES + size) else {
        return Err(invalid("AIFF FORM offset overflow"));
    };
    // What:
    //     `let mut kind = [0; 4]; source.read_exact(&mut kind)?;` reads the four-byte form type after the FORM header.
    // Why:
    //     `AIFF` is uncompressed and `AIFC` carries a compression tag in COMM.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = new Uint8Array(4);
    // source.readExactly(kind);
    // ```
    let mut kind = [0; 4];
    source.read_exact(&mut kind)?;
    // What:
    //     `match &kind { b"AIFF" => false, b"AIFC" => true, _ => return Err(...) }` sets the compressed flag.
    //     `&kind` borrows the array for the comparison,
    //     and `Error::new(ErrorKind::Unsupported, "unsupported IFF form")` marks a well-formed file this reader does not support.
    // Why:
    //     The form type decides whether COMM needs a compression tag,
    //     and another IFF form needs a different reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compressed = equals(kind, 'AIFC');
    // if (!equals(kind, 'AIFF') && !compressed) throw unsupported("unsupported IFF form");
    // ```
    let compressed = match &kind {
        b"AIFF" => false,
        b"AIFC" => true,
        _ => return Err(Error::new(ErrorKind::Unsupported, "unsupported IFF form")),
    };
    // What:
    //     `let mut at = origin + HEADER_BYTES + kind.len() as u64;` is the byte offset of the first child chunk header.
    //     `kind.len()` is 4, widened by `as u64`.
    //     `at` moves forward as chunks are walked and `mut` lets the loop update it.
    // Why:
    //     The walker compares each child's end against `limit` and seeks the source to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let at = origin + 8 + kind.length;
    // ```
    let mut at = origin + HEADER_BYTES + kind.len() as u64;
    // `common` holds the parsed COMM record once seen; `sound` holds the sample start and available bytes.
    let mut common = None;
    let mut sound = None;
    // Walk child chunks while at least one header fits before the FORM end.
    while limit - at >= HEADER_BYTES {
        // Read the next child's identifier and declared length.
        let (tag, length) = chunk(source)?;
        // Account for the header just read.
        at += HEADER_BYTES;
        // What:
        //     `let padded = length + (length & 1);` rounds an odd payload up to the next even length.
        //     `length & 1` is 1 for an odd length and 0 for an even one (bitwise AND).
        // Why:
        //     IFF pads odd payloads with one unused byte,
        //     so the next chunk starts at the padded end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const padded = length + (length % 2);
        // ```
        let padded = length + (length & 1);
        // What:
        //     `if padded > limit - at { return Err(invalid("AIFF chunk extends past FORM")); }`
        //     rejects a child chunk whose padded body would end past the FORM.
        // Why:
        //     Walking past the FORM could read another file's bytes or the end of the source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (padded > limit - at) throw invalid("AIFF chunk extends past FORM");
        // ```
        if padded > limit - at {
            return Err(invalid("AIFF chunk extends past FORM"));
        }
        // The byte offset of the next child chunk header.
        let next = at + padded;
        // What:
        //     `match &tag { ... }` acts on the chunk identifiers this reader cares about,
        //     with `_ => {}` doing nothing for the others.
        // Why:
        //     Only COMM and SSND are needed;
        //     every other chunk is skipped by seeking to its end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (equals(tag, 'COMM')) { ... } else if (equals(tag, 'SSND')) { ... }
        // ```
        match &tag {
            // The COMM chunk holds channel count, frames, bit depth, rate and compression.
            b"COMM" => {
                // What:
                //     `let mut fields = [0; 22];` makes a twenty-two-byte zeroed array:
                //     eighteen fixed AIFF bytes plus four AIFF-C compression bytes.
                //     `let required = if compressed { 22 } else { 18 };` picks how many bytes this form requires.
                // Why:
                //     Fixing the array size keeps the read bounded by the chunk's known fields;
                //     the optional display name after them is skipped by seeking to `next`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const fields = new Uint8Array(22);
                // const required = compressed ? 22 : 18;
                // ```
                let mut fields = [0; 22];
                let required = if compressed { 22 } else { 18 };
                // Reject a COMM that is too short or repeats one already parsed.
                if length < required as u64 || common.is_some() {
                    return Err(invalid("short or repeated AIFF COMM"));
                }
                // Read exactly the fixed prefix of COMM.
                source.read_exact(&mut fields[..required])?;
                // Advance the position by the bytes just read; the rest of the chunk is skipped below.
                at += required as u64;
                // What:
                //     `common = Some(Format::from_comm(&fields[..required], compressed)?);` parses the fixed prefix.
                //     `&fields[..required]` borrows the read bytes,
                //     `?` returns a format error early,
                //     and `Some(...)` stores the parsed record for the loop's exit check.
                // Why:
                //     The format must be checked once,
                //     and the walker waits for SSND to combine both.
                common = Some(Format::from_comm(&fields[..required], compressed)?);
            }
            // The SSND chunk holds the sample bytes after an offset and block-size pair.
            b"SSND" => {
                // Reject an SSND chunk too short for its fixed fields or repeated.
                if sound.is_some() || length < HEADER_BYTES {
                    return Err(invalid("short or repeated AIFF SSND"));
                }
                // What:
                //     A held source cannot wait for a later COMM after SSND,
                //     so the walker refuses when the format is still unknown and the file is incomplete.
                //     `common.is_none()` is true before COMM was parsed,
                //     and `!complete` is true for held files.
                //     `Error::new(ErrorKind::Unsupported, ...)` marks the held-source limitation as unsupported.
                // Why:
                //     The two chunks may come in either order in complete files,
                //     but a held file's SSND bytes would have to be buffered until COMM arrived.
                if common.is_none() && !complete {
                    return Err(Error::new(
                        ErrorKind::Unsupported,
                        "AIFF sound precedes its format on a held source",
                    ));
                }
                // What:
                //     `let mut fields = [0; HEADER_BYTES as usize]; source.read_exact(&mut fields)?;`
                //     reads SSND's eight fixed bytes:
                //     a big-endian offset to the first sample and a big-endian block size.
                // Why:
                //     Alignment can leave unused bytes at both ends of SSND,
                //     and only the declared frames after the offset contain audio.
                let mut fields = [0; HEADER_BYTES as usize];
                source.read_exact(&mut fields)?;
                // Account for the eight fixed SSND bytes.
                at += HEADER_BYTES;
                // What:
                //     `u64::from(u32::from_be_bytes([fields[0], fields[1], fields[2], fields[3]]))`
                //     reads the big-endian offset to the first sample and widens it to 64 bits.
                // Why:
                //     The offset can be up to 4 GiB and is added to a 64-bit file address.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const offset = new DataView(fields.buffer).getUint32(0, false);
                // ```
                let offset = u64::from(u32::from_be_bytes([
                    fields[0], fields[1], fields[2], fields[3],
                ]));
                // The bytes of SSND after its eight fixed fields.
                let payload = length - HEADER_BYTES;
                // An offset past the payload would place the samples outside the chunk.
                if offset > payload {
                    return Err(invalid("AIFF audio offset exceeds SSND"));
                }
                // What:
                //     `sound = Some((at + offset, payload - offset));` records the absolute sample start
                //     and how many bytes of audio remain.
                //     `Some((...))` wraps the pair, `at + offset` skips the alignment bytes,
                //     and `payload - offset` is the available audio length.
                // Why:
                //     Both numbers are needed once COMM arrives to check the declared frame count fits.
                sound = Some((at + offset, payload - offset));
            }
            // Every other chunk (version, name, annotation and so on) is skipped below.
            _ => {}
        }
        // What:
        //     `if let Some((start, available)) = sound && let Some(format) = common.take() { ... }`
        //     combines the two optional halves with a let-chain:
        //     `sound` is copied out by its `Some` pattern,
        //     and `common.take()` moves the format out of its `Option`.
        //     Both must be present to leave the walker.
        // Why:
        //     The header is complete only once both required chunks are known.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sound !== undefined && common !== undefined) { ... }
        // ```
        if let Some((start, available)) = sound
            && let Some(format) = common.take()
        {
            // What:
            //     `let bytes = u64::from(format.frame_bytes) * u64::from(format.frames);`
            //     is how many sample bytes COMM declares.
            //     Both operands widen to `u64` so the product cannot overflow.
            // Why:
            //     A declared frame count must fit inside the bytes SSND actually offers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const bytes = format.frameBytes * format.frames;
            // ```
            let bytes = u64::from(format.frame_bytes) * u64::from(format.frames);
            // Reject an empty frame count or one whose bytes exceed the SSND payload.
            if bytes == 0 || bytes > available {
                return Err(invalid("AIFF sample count is empty or exceeds SSND"));
            }
            // What:
            //     `if at != start` seeks to the sample start only when the cursor is not already there.
            //     `SeekFrom::Start(start)` is the absolute seek instruction;
            //     the offset relative to the current position is computed by the source.
            // Why:
            //     Reading COMM or SSND fixed fields leaves the cursor at a different byte than the samples.
            if at != start {
                source.seek(SeekFrom::Start(start))?;
            }
            // What:
            //     `Ok(Header { format, start })` wraps the checked format and sample offset as the success value.
            // Why:
            //     Playback starts reading samples at `start` with the parsed format.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { format, start };
            // ```
            return Ok(Header {
                format,
                start,
            });
        }
        // Skip the rest of this chunk, including any padding byte, to reach the next child header.
        if at != next {
            source.seek(SeekFrom::Start(next))?;
        }
        // Record the next child's header offset for the loop condition.
        at = next;
    }
    // The FORM ended without both required chunks, so the file is not a complete AIFF stream.
    return Err(invalid("AIFF requires both COMM and SSND"));
}
