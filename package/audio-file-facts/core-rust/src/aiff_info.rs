//! What:
//!     Walk AIFF and AIFF-C chunks by their declared extent for File details.
//!     An IFF file is a `FORM` chunk whose body is a four-byte form type followed by even-aligned chunks.
//!     This file reads COMM for the sound layout,
//!     keeps text chunks and an embedded ID3 chunk,
//!     and skips the sample bytes in SSND.
//! Why:
//!     The shared COMM reader is already used by playback,
//!     so File details reads the same rate,
//!     channel count,
//!     duration and precision.
//!     SSND can be skipped even when the recording carries an embedded ID3 tag after all of the sound,
//!     and a chunk's odd length is padded by one byte that belongs to the format.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function read(input: ReadSeek, signature: Uint8Array, facts: AudioFileFacts): void;
//! ```

/// What:
///     `crate` names this package's own library modules.
///     From it this file imports `id3v2` for an embedded `ID3 ` chunk,
///     `AudioFileFacts` for the result,
///     `VISUAL_BYTES_LIMIT` for the embedded tag size cap,
///     `add_text` to add text rows,
///     and `TAG_BYTES_LIMIT` for the other text chunk size cap.
/// Why:
///     AIFF text chunks map directly to tag rows,
///     and an ID3 chunk uses the same parser as an external ID3 tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as id3v2 from './id3v2.ts';
/// import { AudioFileFacts } from './public_types.ts';
/// import { VISUAL_BYTES_LIMIT } from './reading.ts';
/// import { addText } from './tags.ts';
/// import { TAG_BYTES_LIMIT } from './wave_info.ts';
/// ```
use crate::{
    id3v2,
    public_types::AudioFileFacts,
    reading::VISUAL_BYTES_LIMIT,
    tags::add_text,
    wave_info::TAG_BYTES_LIMIT,
};
/// What:
///     `monochromatic_audio_decode::aiff::Description` is the shared parser for the fixed COMM chunk.
///     It exposes the sound duration,
///     rate,
///     channels,
///     precision,
///     float flag and stored bit rate.
/// Why:
///     The player and File details must agree on AIFF-C compression tags,
///     80-bit sample rates and stored widths,
///     so this file reuses the playback parser instead of repeating it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Description } from '../../../audio-decode/core-rust/src/aiff.ts';
/// ```
use monochromatic_audio_decode::aiff::Description;
/// What:
///     `std::io` is Rust's standard input and output module,
///     providing `io::Result` and `io::Error`.
///     `Cursor` wraps a byte slice as a readable seekable source.
///     `ErrorKind` is the enum of broad error categories behind an `io::Error`.
///     `Read` yields bytes,
///     `Seek` moves the cursor,
///     and `SeekFrom` says how far to move.
/// Why:
///     The caller passes any readable seekable handle,
///     the embedded ID3 parser needs a cursor over the chunk bytes,
///     and a malformed chunk reports `InvalidData` while an unknown form reports `Unsupported`.
///     In TypeScript,
///     Node's `node:fs` handle plus a thrown `Error` does the same job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, readSync } from 'node:fs';
/// // Built in: throw Object.assign(new Error(message), { kind: 'InvalidData' });
/// ```
use std::io::{
    self,
    Cursor,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `read` walks the chunks after the `FORM` signature and fills the facts record.
///     `input` is a mutable borrow of the source,
///     `signature` is the twelve header bytes the dispatcher already read,
///     and `facts` is the mutable record to fill.
///     `impl Read + Seek` accepts any concrete source type that supports both traits.
/// Why:
///     The dispatcher has consumed the first twelve bytes,
///     which hold `FORM`,
///     the big-endian form size,
///     and the form type (`AIFF` or `AIFC`).
///     Chunks are walked by declared length,
///     and the sample data in SSND is skipped without being read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(input: ReadSeek, signature: Uint8Array, facts: AudioFileFacts): void {
///   // check form type, loop chunks, parse COMM, ID3 and text
/// }
/// ```
pub(crate) fn read(
    input: &mut (impl Read + Seek),
    signature: &[u8; 12],
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    // What:
    //     `signature[8..]` is the four form-type bytes after the size.
    //     `kind == b"AIFC"` is true for compressed and uncompressed AIFF-C,
    //     while plain AIFF has type `AIFF`.
    // Why:
    //     Both forms share the chunk walk,
    //     and only AIFF-C carries the extra four-byte compression tag in COMM.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kind = signature.subarray(8);
    // const compressed = equals(kind, 'AIFC');
    // ```
    let kind = &signature[8..];
    let compressed = kind == b"AIFC";
    // A form type other than AIFF or AIFC is not an AIFF file this reader understands.
    if !compressed && kind != b"AIFF" {
        // `io::Error::new` builds the error, and `Err(...)` wraps it in the failure variant of `io::Result`.
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            "unknown FORM content",
        ));
    }
    // What:
    //     `signature[4..8]` is the big-endian 32-bit FORM size,
    //     counting the four-byte form type and every chunk body plus padding.
    //     The array pattern copies those four bytes, `u32::from_be_bytes` reads them,
    //     `u64::from` widens to the offset type, and `saturating_sub(4)` removes the form type bytes.
    // Why:
    //     The remaining count bounds the chunk walk so a malformed size cannot make the reader run past the file's declared end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let remaining = Math.max(0, readU32BE(signature, 4) - 4);
    // ```
    let [_, _, _, _, s0, s1, s2, s3, _, _, _, _] = *signature;
    let mut remaining = u64::from(u32::from_be_bytes([s0, s1, s2, s3])).saturating_sub(4);
    // `input.seek(SeekFrom::Current(signature.len() as i64))?` moves past the twelve header bytes already in `signature`.
    // `signature.len()` is 12 and `as i64` converts it to the signed seek offset type.
    input.seek(SeekFrom::Current(signature.len() as i64))?;
    // A chunk needs at least eight bytes of header: four-byte chunk id and four-byte big-endian length.
    while remaining >= 8 {
        // `header` receives the next eight chunk-header bytes.
        let mut header = [0; 8];
        // `read_exact` fills all eight bytes or returns a read error; `?` propagates a truncated chunk header.
        input.read_exact(&mut header)?;
        // What:
        //     `header[4..]` is the chunk's big-endian 32-bit length.
        //     The array pattern copies the four bytes,
        //     `u32::from_be_bytes` reads them,
        //     and `as usize` widens for allocation and length comparison.
        // Why:
        //     Each chunk's declared length says how many bytes to read or skip,
        //     and odd lengths are followed by one pad byte in the file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const length = new DataView(header.buffer).getUint32(4, false);
        // ```
        let [_, _, _, _, l0, l1, l2, l3] = header;
        let length = u32::from_be_bytes([l0, l1, l2, l3]) as usize;
        // What:
        //     IFF pads every odd chunk length with one zero byte,
        //     and that pad belongs to the chunk's space in the FORM count.
        //     `length & 1` is one for an odd length and zero for an even one,
        //     so `padded` is the space this chunk occupies after its 8-byte header.
        // Why:
        //     Skipping only `length` bytes would make the next chunk header start one byte early after an odd chunk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const padded = length + (length & 1);
        // ```
        let padded = length as u64 + (length & 1) as u64;
        // What:
        //     `remaining.checked_sub(8 + padded)` returns `Some(after)` only when the chunk fits the FORM count.
        //     `let Some(after) else` breaks the walk when a declared chunk would run past the form.
        // Why:
        //     A malformed length must stop the metadata walk without reading outside the declared form.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const after = remaining - (8 + padded);
        // if (after < 0) break;
        // remaining = after;
        // ```
        let Some(after) = remaining.checked_sub(8 + padded) else {
            break;
        };
        // `remaining = after` subtracts this chunk before reading its body.
        remaining = after;
        // `code` borrows the four-byte chunk identifier from the header.
        let code = &header[..4];
        // What:
        //     `count` is how many bytes of this chunk body the reader keeps:
        //     COMM keeps only its fixed prefix,
        //     ID3 keeps the whole tag within the combined visual and tag limit,
        //     and NAME, AUTH, ANNO and `(c) ` keep the whole text within the tag limit.
        //     Every other chunk and every oversized field yields zero and is skipped.
        // Why:
        //     The walker must not load the sample bytes in SSND or an oversized metadata chunk into memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = code === 'COMM' ? Math.min(length, compressed ? 22 : 18)
        //   : code === 'ID3 ' && length <= VISUAL_BYTES_LIMIT + TAG_BYTES_LIMIT ? length
        //   : isTextChunk(code) && length <= TAG_BYTES_LIMIT ? length : 0;
        // ```
        let count = match code {
            // AIFF COMM has 18 fixed bytes; AIFF-C adds its four-byte compression tag.
            b"COMM" => length.min(if compressed { 22 } else { 18 }),
            // An embedded ID3 chunk may hold cover art plus text, bounded by both shared limits.
            b"ID3 " if length <= VISUAL_BYTES_LIMIT + TAG_BYTES_LIMIT => length,
            // The four AIFF text chunks map to tag rows and share the text size limit.
            b"NAME" | b"AUTH" | b"ANNO" | b"(c) " if length <= TAG_BYTES_LIMIT => length,
            // Every unread chunk is skipped by seeking its padded length.
            _ => 0,
        };
        if count > 0 {
            // `vec![0; count]` creates an owned buffer for the kept prefix of this chunk.
            let mut data = vec![0; count];
            // `read_exact` fills the buffer; a truncated chunk returns an error.
            input.read_exact(&mut data)?;
            if code == b"COMM" {
                // What:
                //     `Description::from_comm(&data, compressed)?` parses the fixed COMM bytes,
                //     with `&data` lending the buffer read-only and `?` propagating a malformed layout.
                //     The parser fills the format name and every sound field on the facts record.
                // Why:
                //     The same parser is used by playback,
                //     so File details shows exactly the rate,
                //     channels,
                //     precision and duration the player uses.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const audio = Description.fromComm(data, compressed);
                // facts.formatName = 'AIFF';
                // facts.durationSecs = audio.durationSecs;
                // facts.sampleRate = audio.rate;
                // facts.channels = audio.channels;
                // facts.bitsPerSample = audio.bitsPerSample;
                // facts.soundBitRateBps = audio.bitRateBps;
                // facts.floatBits = audio.isFloat;
                // ```
                let audio = Description::from_comm(&data, compressed)?;
                // Store the display format and the duration reported by COMM.
                facts.format_name = "AIFF".to_owned();
                facts.duration_secs = Some(audio.duration_secs());
                // Store the sample rate and widen the channel count for the facts record.
                facts.sample_rate = Some(audio.rate());
                facts.channels = Some(usize::from(audio.channels()));
                // Store the precision, bit rate and floating-point flag from the selected encoding.
                facts.bits_per_sample = audio.bits_per_sample();
                facts.sound_bit_rate_bps = Some(audio.bit_rate_bps());
                facts.float_bits = audio.is_float();
            } else if code == b"ID3 " {
                // What:
                //     `Cursor::new(&data)` borrows the chunk bytes as a seekable source,
                //     and `&mut Cursor::new(...)` lends that new cursor for the ID3 reader.
                //     `id3v2::read(...)?` fills tags and pictures in `facts` and propagates malformed tags.
                // Why:
                //     An embedded ID3 chunk uses the same layout as an external ID3v2 tag,
                //     so the shared reader parses it without a second implementation.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // id3v2.read(new Cursor(data), facts);
                // ```
                id3v2::read(&mut Cursor::new(&data), facts)?;
            } else {
                // What:
                //     `NAME`, `AUTH`, `(c) ` and `ANNO` map to the shared keys TITLE,
                //     ARTIST,
                //     COPYRIGHT and COMMENT.
                //     `String::from_utf8_lossy(&data)` turns the chunk bytes into text even when a byte is not valid UTF-8,
                //     and `add_text` appends the row.
                // Why:
                //     These four AIFF text chunks are the format's only plain text fields,
                //     and a non-UTF-8 name should stay readable rather than disappear.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const key = code === 'NAME' ? 'TITLE' : code === 'AUTH' ? 'ARTIST' : code === '(c) ' ? 'COPYRIGHT' : 'COMMENT';
                // addText(facts.tagRecords, key, new TextDecoder().decode(data));
                // ```
                let key = match code {
                    b"NAME" => "TITLE",
                    b"AUTH" => "ARTIST",
                    b"(c) " => "COPYRIGHT",
                    _ => "COMMENT",
                };
                // Decode the chunk bytes lossily and append the mapped text row.
                add_text(&mut facts.tag_records, key, &String::from_utf8_lossy(&data));
            }
        }
        // What:
        //     `padded > count as u64` is true whenever bytes of this chunk remain unread,
        //     either its padding byte or the tail of a capped field.
        //     `input.seek(SeekFrom::Current((padded - count as u64) as i64))?` skips exactly those remaining bytes.
        // Why:
        //     The next chunk header starts after the padded body,
        //     so the cursor must land there even when only a prefix was read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (padded > count) File.seek(input, padded - count, 'current');
        // ```
        if padded > count as u64 {
            input.seek(SeekFrom::Current((padded - count as u64) as i64))?;
        }
    }
    // What:
    //     `facts.sample_rate.is_none()` checks that a COMM chunk was read,
    //     since every COMM parser sets a rate and no other chunk does.
    //     `io::Error::new(ErrorKind::InvalidData, ...)` builds the error,
    //     and `Err(...)` wraps it in the failure variant of `io::Result`.
    // Why:
    //     An AIFF file without COMM has no sound layout,
    //     so it cannot produce a valid File details answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (facts.sampleRate === undefined) throw Object.assign(new Error('missing AIFF COMM'), { kind: 'InvalidData' });
    // ```
    if facts.sample_rate.is_none() {
        return Err(io::Error::new(ErrorKind::InvalidData, "missing AIFF COMM"));
    }
    // `Ok(())` wraps the empty success value in `io::Result`.
    return Ok(());
}
