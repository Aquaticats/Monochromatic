//! What:
//!     Read only the metadata blocks of a FLAC stream for File details.
//!     FLAC begins with `fLaC`,
//!     then a chain of metadata blocks whose first block is the 34-byte STREAMINFO.
//!     This file reads STREAMINFO,
//!     keeps the few blocks that File details uses,
//!     and skips the rest by their declared length.
//! Why:
//!     RFC 9639 sections 8.2 to 8.8 define the stream description,
//!     cue sheet,
//!     Vorbis comments and picture block layouts.
//!     The tag dialog must work without decoding even one audio frame or reading through the song,
//!     and a stream written without a sample count can recover its duration from its final frame header.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function read(input: ReadSeek, facts: AudioFileFacts): void;
//! ```

/// What:
///     `crate` names this package's own library modules.
///     From it this file imports `ChapterFacts` for cue chapters,
///     `AudioFileFacts` for the result,
///     `VISUAL_BYTES_LIMIT` for a picture size cap,
///     the sibling `vorbis_comments` parser,
///     and `TAG_BYTES_LIMIT` for a text tag size cap.
/// Why:
///     Cue sheets become chapter rows,
///     STREAMINFO fills the facts record,
///     and comments and pictures use the same size limits as the other containers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChapterFacts } from './chapter_facts.ts';
/// import { AudioFileFacts } from './public_types.ts';
/// import { VISUAL_BYTES_LIMIT } from './reading.ts';
/// import * as vorbisComments from './vorbis_comments.ts';
/// import { TAG_BYTES_LIMIT } from './wave_info.ts';
/// ```
use crate::{
    chapter_facts::ChapterFacts,
    public_types::AudioFileFacts,
    reading::VISUAL_BYTES_LIMIT,
    vorbis_comments,
    wave_info::TAG_BYTES_LIMIT,
};
/// What:
///     `monochromatic_audio_decode::flac::StreamInfo` is the playback decoder's parsed 34-byte FLAC STREAMINFO block.
///     It holds the sample rate,
///     channel count,
///     bit depth,
///     block sizes and total sample count,
///     and can find the last frame's sample count when the header left the total as zero.
/// Why:
///     Reusing the playback parser keeps header validation and duration recovery identical to what the player uses to play the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StreamInfo } from '../../../audio-decode/core-rust/src/flac.ts';
/// ```
use monochromatic_audio_decode::flac::StreamInfo;
/// What:
///     `std::io` is Rust's standard input and output module,
///     providing `io::Result` and `io::Error`.
///     `ErrorKind` is the enum of broad error categories behind an `io::Error`.
///     `Read` yields bytes,
///     `Seek` moves the cursor,
///     and `SeekFrom` says how far to move.
/// Why:
///     The caller passes any readable seekable handle,
///     and this file distinguishes a malformed first block as `InvalidData` while skipping unused blocks by seek.
///     In TypeScript,
///     Node's `node:fs` handle plus a thrown `Error` does the same job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, readSync, fstatSync } from 'node:fs';
/// // Built in: throw Object.assign(new Error(message), { kind: 'InvalidData' }).
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `cues` reads a FLAC cue sheet block and adds one chapter for each track with index points.
///     `data` is the block body,
///     `rate` is the STREAMINFO sample rate used to turn sample offsets into seconds,
///     and `facts` receives the chapter rows.
///     A cue sheet begins with a 128-byte catalog number,
///     an eight-byte lead-in,
///     a one-byte flag,
///     258 reserved bytes,
///     and a track count at byte 395,
///     for a 396-byte header.
/// Why:
///     FLAC cue sheets describe audio CD track boundaries in sample positions,
///     and File details shows them as chapters without titles.
///     The lead-out track has no index points and is skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cues(data: Uint8Array, rate: number, facts: AudioFileFacts): void {
///   // read the 396-byte header and each 36-byte track plus 12-byte index records
/// }
/// ```
fn cues(
    data: &[u8],
    rate: u32,
    facts: &mut AudioFileFacts,
) {
    // What:
    //     `data.split_first_chunk::<396>()` returns `Some((header, rest))` when at least 396 bytes exist.
    //     `header` is a borrowed `[u8; 396]`,
    //     and `mut bytes` is the remaining cursor for track records.
    // Why:
    //     A cue block shorter than its fixed header cannot describe any track,
    //     and the split proves the `header` indices stay in bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (data.length < 396) return;
    // const header = data.subarray(0, 396);
    // let bytes = data.subarray(396);
    // ```
    let Some((header, mut bytes)) = data.split_first_chunk::<396>() else {
        return;
    };
    // `header[395]` is the number of track records that follow the fixed header.
    for _ in 0..header[395] {
        // Each track record is 36 bytes: an eight-byte sample offset,
        // a one-byte number,
        // flags,
        // reserved bytes,
        // and a one-byte index-point count at byte 35.
        // A missing complete record ends the cue parse.
        let Some((track, indexes)) = bytes.split_first_chunk::<36>() else {
            return;
        };
        // `usize::from(track[35])` widens the one-byte count for the `split_at_checked` length.
        let count = usize::from(track[35]);
        // The index points follow the track record,
        // twelve bytes each:
        // an eight-byte sample offset,
        // one byte number,
        // and three reserved bytes.
        // A short index list ends the cue parse.
        let Some((entries, rest)) = indexes.split_at_checked(count * 12) else {
            return;
        };
        // `bytes = rest` moves the cursor to the next track record.
        bytes = rest;
        // The lead-out track has zero index points and is not a playable chapter.
        if count == 0 {
            continue;
        }
        // What:
        //     The first eight bytes of the track record are the track offset in samples,
        //     a big-endian unsigned 64-bit number.
        //     The array pattern copies those eight bytes into named positions,
        //     and `u64::from_be_bytes` reads them in big-endian order.
        // Why:
        //     The track start is where the chapter begins when no index point adds an offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const offset = new DataView(track.buffer, track.byteOffset, 8).getBigUint64(0, false);
        // ```
        let [b0, b1, b2, b3, b4, b5, b6, b7, ..] = *track;
        // Read the eight track offset bytes as one big-endian unsigned sample position.
        // Read the eight track offset bytes as one big-endian unsigned sample position.
        let offset = u64::from_be_bytes([b0, b1, b2, b3, b4, b5, b6, b7]);
        // What:
        //     Each index point's byte 8 is its index number;
        //     index number one is the start of the track's audio.
        //     This loop finds the first such point and remembers its eight-byte sample offset.
        // Why:
        //     A cue sheet can carry several index points per track,
        //     and only index one marks the start of the chapter.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let extra = 0n;
        // for (const point of chunksOf12(entries)) {
        //   if (point[8] === 1) { extra = readU64BE(point, 0); break; }
        // }
        // ```
        let mut extra = 0_u64;
        // Walk each complete twelve-byte index point in order.
        // Walk each complete twelve-byte index point in order.
        for point in entries.as_chunks::<12>().0 {
            if point[8] != 1 {
                continue;
            }
            // `point` is a borrowed `[u8; 12]`; the array pattern copies its first eight bytes.
            let [p0, p1, p2, p3, p4, p5, p6, p7, ..] = *point;
            // Read this index point's eight-byte sample offset and stop at index one.
            // Read this index point's eight-byte sample offset and stop at index one.
            extra = u64::from_be_bytes([p0, p1, p2, p3, p4, p5, p6, p7]);
            break;
        }
        // `offset.checked_add(extra)` returns `Some(sample)` unless the sum overflows `u64`.
        // A valid sample position becomes a chapter starting at its seconds from the stream start.
        if let Some(sample) = offset.checked_add(extra) {
            facts.chapters.push(ChapterFacts {
                start_secs: sample as f64 / f64::from(rate),
                title: None,
            });
        }
    }
}

/// What:
///     `read` walks a FLAC metadata block chain and fills the sound facts,
///     comments,
///     cue chapters and pictures.
///     `input` is a mutable borrow of any readable seekable source,
///     and `facts` is the mutable facts record to fill.
///     `io::Result<()>` is `Result` with `io::Error` as failure and `()` as success.
/// Why:
///     The shared dispatcher already checked the `fLaC` signature and calls this reader once.
///     Skipping irrelevant blocks by their declared length keeps File details away from the audio frames,
///     except when STREAMINFO carries no total sample count and the last frame header must be inspected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(input: ReadSeek, facts: AudioFileFacts): void {
///   // seek past fLaC, loop metadata blocks until the last-block flag, fill facts
/// }
/// ```
pub(crate) fn read(
    input: &mut (impl Read + Seek),
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    // What:
    //     `input.seek(SeekFrom::Current(4))?` moves the cursor past the four signature bytes `fLaC`,
    //     which the shared dispatcher already verified.
    //     `?` returns a seek error immediately, otherwise discards the new position.
    // Why:
    //     The metadata block chain starts right after the signature,
    //     and the caller's handle is positioned at the signature.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // File.seek(input, 4, 'current');
    // ```
    input.seek(SeekFrom::Current(4))?;
    // `pending` keeps the parsed STREAMINFO only when its total sample count is zero,
    // so the final frame scan can run after the last block.
    // `Option<StreamInfo>` is Rust's `StreamInfo | undefined`.
    let mut pending = None;
    // `first` marks the mandatory STREAMINFO block that must come before every other metadata block.
    let mut first = true;
    // `sample_rate` keeps the STREAMINFO rate for cue sheets without re-reading the facts record.
    let mut sample_rate = 0_u32;
    // The loop reads one four-byte metadata block header per iteration.
    loop {
        // `header` is a four-byte array:
        // the high bit is the last-block flag,
        // the low seven bits are the block kind,
        // and the remaining 24 bits are the big-endian body length.
        let mut header = [0; 4];
        // `read_exact` fills all four bytes or returns an error; `?` propagates a truncated chain.
        input.read_exact(&mut header)?;
        // `header[0] & 0x7f` removes the last-block flag and keeps the block kind.
        let kind = header[0] & 0x7f;
        // `u32::from_be_bytes(header) & 0x00ff_ffff` keeps the 24-bit body length,
        // and `as usize` widens it for buffer allocation and seeking.
        let size = (u32::from_be_bytes(header) & 0x00ff_ffff) as usize;
        if first {
            // What:
            //     The first block must be STREAMINFO:
            //     kind zero and body size 34.
            //     `ErrorKind::InvalidData` marks the file as malformed rather than unsupported,
            //     and `io::Error::new` builds the error value.
            // Why:
            //     Every FLAC stream's sound layout and clock come from this block,
            //     so a missing or wrong-sized first block cannot yield valid facts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (kind !== 0 || size !== 34) throw Object.assign(new Error('missing FLAC STREAMINFO'), { kind: 'InvalidData' });
            // ```
            if kind != 0 || size != 34 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "missing FLAC STREAMINFO",
                ));
            }
            // `config` is the 34-byte STREAMINFO body.
            let mut config = [0; 34];
            // `read_exact` fills the fixed array or returns a read error.
            input.read_exact(&mut config)?;
            // `StreamInfo::read(&config)?` validates and parses the 34 bytes;
            // `&config` borrows the array read-only, and `?` propagates a malformed field.
            let info = StreamInfo::read(&config)?;
            // Fill the format name and the four sound fields from the parsed header.
            facts.format_name = "FLAC".to_string();
            // Store the parsed sample rate in the facts record and in the cue helper local.
            facts.sample_rate = Some(info.sample_rate);
            sample_rate = info.sample_rate;
            // Widen the one-byte channel count to the machine-sized field of the facts record.
            facts.channels = Some(usize::from(info.channels));
            // Widen the one-byte STREAMINFO precision to the record's 32-bit field.
            facts.bits_per_sample = Some(u32::from(info.bits_per_sample));
            // `duration_secs()` returns `Some` when STREAMINFO carries a total sample count.
            facts.duration_secs = info.duration_secs();
            // A zero total leaves the duration unknown until the final frame header can be inspected.
            if facts.duration_secs.is_none() {
                // `Some(info)` wraps the parsed header in the present `Option` variant.
                pending = Some(info);
            }
            // `first = false` means the next block is no longer STREAMINFO.
            first = false;
        } else if matches!(kind, 4..=6) && size <= VISUAL_BYTES_LIMIT {
            // What:
            //     Blocks 4 to 6 are Vorbis comments,
            //     cue sheet and picture.
            //     `vec![0; size]` creates an owned growable byte list filled with `size` zero bytes.
            //     `Vec<u8>` is the growable heap sibling of the borrowed slice `&[u8]`.
            // Why:
            //     Only these three blocks add File details rows,
            //     and the outer size guard bounds each body before allocation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const body = new Uint8Array(size);
            // ```
            let mut body = vec![0; size];
            // `read_exact` fills the block body; `?` propagates a truncated block.
            input.read_exact(&mut body)?;
            // Dispatch the three kept block kinds to their parsers.
            match kind {
                // Block 4 is the Vorbis comment block shared with Ogg.
                4 => vorbis_comments::read(&body, facts),
                // Block 5 is a cue sheet when it fits the tag size policy.
                5 if size <= TAG_BYTES_LIMIT => cues(&body, sample_rate, facts),
                // Block 6 is one FLAC picture block.
                6 => facts.pictures.extend(vorbis_comments::picture(&body)),
                // Other kinds reach this arm only if the block-kind match guard matched and this kind did not.
                _ => {}
            }
        } else {
            // What:
            //     `input.seek(SeekFrom::Current(size as i64))?` moves the cursor past an unused block.
            //     `SeekFrom::Current` takes a signed offset because a cursor may move either way,
            //     and the 24-bit size always fits a positive `i64`.
            // Why:
            //     Padding and application blocks can be large,
            //     and skipping them avoids reading their bytes while preserving the next block's position.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // File.seek(input, size, 'current');
            // ```
            input.seek(SeekFrom::Current(size as i64))?;
        }
        // What:
        //     `header[0] & 0x80 != 0` checks the last-block flag in the first header byte.
        //     When it is set,
        //     the chain ends and any pending duration recovery runs before returning `Ok(())`.
        // Why:
        //     FLAC stops reading metadata at the last-block flag,
        //     and the next bytes are audio frames.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((header[0] & 0x80) !== 0) { recoverDurationIfNeeded(); return; }
        // ```
        if header[0] & 0x80 != 0 {
            if let Some(info) = pending {
                // `input.stream_position()?` returns the current absolute byte offset of the first audio frame.
                let start = input.stream_position()?;
                // `info.frames_in_file(input, start)?` scans the last frame header when the stream has no total.
                if let Some(frames) = info.frames_in_file(input, start)? {
                    // `as f64` and `f64::from` make the division floating point seconds.
                    facts.duration_secs = Some(frames as f64 / f64::from(info.sample_rate));
                }
            }
            // `Ok(())` reports that every metadata block was read.
            return Ok(());
        }
    }
}

/// What:
///     The `tests` module loads this reader's unit test from a sidecar file.
/// Why:
///     Tests stay beside the reader without counting toward the shipped file's size,
///     as the package's test rule requires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './flac_info_tests.ts';
/// ```
#[cfg(test)]
#[path = "flac_info_tests.rs"]
mod tests;
