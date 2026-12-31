// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Address the packets and samples of a Core Audio Format file.
//!     A CAF stream describes fixed-width packets (PCM,
//!     G.711 and QuickTime IMA) or variable packets listed in a packet table (FLAC,
//!     ALAC and AAC).
//!     This file turns a frame number into a byte address,
//!     length and frame count,
//!     and builds the two entry points for file details and playback.
//! Why:
//!     The audio data can sit anywhere after its description,
//!     and the packet table may follow the audio chunk.
//!     The chunk walk lives in `caf_chunks.rs`,
//!     and this file owns the packet index and the checks that turn a header into a playable decoder.
//!     The port follows FFmpeg n9.1 `libavformat/cafdec.c`,
//!     copyright 2007 Justin Ruggles and 2009 Peter Ross.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function inspect(input: ReadSeek, origin: number): Details;
//! export function read<R>(input: R, origin: number, complete: boolean): Header;
//! export class Header {
//!   packet(frame: number): [offset: number, bytes: number, frames: number];
//!   anchor(frame: number): number;
//! }
//! ```

/// What:
///     The `chunks` module walks the CAF chunk headers and returns the fields this file indexes,
///     living in `caf_chunks.rs`.
/// Why:
///     The chunk walk and the packet addressing both together grew past the repository's line limit,
///     so the walk has its own sibling file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scan, type Sections } from './caf_chunks.ts';
/// ```
#[path = "caf_chunks.rs"]
mod chunks;
/// What:
///     `Details` is the public description of the stream that file details reports.
///     `Decoder` is the chosen sample decoder enum and `Format` the parsed audio description,
///     both from `caf_format.rs`.
///     `invalid` builds the invalid-data error from the parent `caf` module.
/// Why:
///     Playback builds its decoder from the format and reports the details it parsed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Details, invalid } from './caf.ts';
/// import { Decoder, Format } from './caf_format.ts';
/// ```
use super::{
    Details,
    format::{
        Decoder,
        Format,
    },
    invalid,
};
/// What:
///     `METADATA_LIMIT` is the shared byte allowance for a packet table kept in memory (16 MiB),
///     taken from `mp4_playback.rs`.
/// Why:
///     Both containers feed the same compressed decoders,
///     and a CAF packet count must be bounded before its offsets are reserved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { METADATA_LIMIT } from './mp4_playback.ts';
/// ```
use crate::mp4_playback::METADATA_LIMIT;
/// What:
///     `Sections` is the chunk walk's record,
///     `scan` runs the walk,
///     and `size` reads one variable-length packet length from the table.
/// Why:
///     `inspect` and `read` start by calling `scan` to get a `Sections`,
///     and `variable` calls `size` once per packet entry in the table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sections, scan, size } from './caf_chunks.ts';
/// ```
use chunks::{
    Sections,
    scan,
    size,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result`,
///     and `Read`,
///     `Seek` and `SeekFrom` are the traits and seek instruction for reading and moving a source.
/// Why:
///     Both entry points work on any seekable source and seek over the chunks they do not need.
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
///     `Header` is the checked packet index and start-up state of one CAF stream.
///     Packet positions are relative to the start of the audio after the edit count.
/// Why:
///     Playback needs the decoder,
///     the packet geometry and the audible frame range in one place,
///     and computing them once at open keeps each read free of table checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Header = {
///   details: Details; decoder: Decoder; start: number; block: number;
///   priming: number; total: number; largest: number; fixed: number; offsets: [number, number][];
/// };
/// ```
pub(super) struct Header {
    /// What:
    ///     `details` is the stream description reported by `details()`,
    ///     including the audible duration.
    /// Why:
    ///     The player reads rate,
    ///     channel count and duration from it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// details: Details;
    /// ```
    pub details: Details,
    /// What:
    ///     `decoder` is the sample decoder selected from the description and cookie.
    /// Why:
    ///     Every packet is decoded by this one decoder,
    ///     which keeps any transform history across packets.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decoder: Decoder;
    /// ```
    pub decoder: Decoder,
    /// What:
    ///     `start: u64` is the absolute byte address of the first packet's bytes.
    ///     `u64` holds byte addresses of large files (its siblings `u32` and `usize` are narrower or machine-sized).
    /// Why:
    ///     Packet byte offsets from the table are relative to this address.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// start: number;
    /// ```
    pub start: u64,
    /// What:
    ///     `block: u64` is the number of audio frames in one packet for a fixed-frame format,
    ///     or zero when the packet table lists variable frame counts.
    /// Why:
    ///     A nonzero block enables the O(1) packet index,
    ///     while zero selects the packet table lookup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// block: number;
    /// ```
    pub block: u64,
    /// What:
    ///     `priming: u64` is the number of leading frames to discard (CAF's priming frames),
    ///     read from the packet table and zero for fixed-size PCM.
    /// Why:
    ///     A seek and the first playback both skip frames before the audible start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// priming: number;
    /// ```
    pub priming: u64,
    /// What:
    ///     `total: u64` is the number of frames the decoder produces before the audible end,
    ///     priming frames included.
    /// Why:
    ///     Playback decodes packets while `next < total`,
    ///     and a seek clamps to it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// total: number;
    /// ```
    pub total: u64,
    /// What:
    ///     `largest: u64` is the largest packet's byte length,
    ///     used for the fixed-packet offset stride and the player's read-ahead bound.
    /// Why:
    ///     The player sizes its next read from it,
    ///     and the fixed-width index multiplies by it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// largest: number;
    /// ```
    pub largest: u64,
    /// What:
    ///     `fixed: u64` is the byte size of one full fixed-size packet,
    ///     or zero when the packet table lists variable byte lengths.
    ///     `u64` holds the byte size of one packed PCM group.
    /// Why:
    ///     A nonzero value selects the fixed-size byte calculation in `packet`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixed: number;
    /// ```
    fixed: u64,
    /// What:
    ///     `offsets: Vec<(u64, u64)>` is the packet table's start positions:
    ///     each pair is a byte offset from `start` and the frame index where that packet begins,
    ///     with one extra terminal entry marking the end.
    ///     `Vec` is the growable owned list (its siblings `&[(u64, u64)]` and arrays borrow or fix the length);
    ///     it is empty for a fixed-size format.
    /// Why:
    ///     The variable path finds a packet's byte range and frame count between two adjacent entries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// offsets: [offset: number, frame: number][];
    /// ```
    offsets: Vec<(u64, u64)>,
}

/// What:
///     `row_start_frame` returns the start frame of one packet-table row for `binary_search_by_key`.
///     `row: &(u64, u64)` borrows a row pair:
///     a byte offset from the audio start and a start frame.
///     `u64` is the frame type (its siblings `u32` and `usize` would narrow the count or vary by machine).
/// Why:
///     `binary_search_by_key` asks for the key through a named function rather than a closure,
///     so the search stays the standard library's and the key is written once here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rowStartFrame(row: [offset: number, frame: number]): number { return row[1]; }
/// ```
fn row_start_frame(row: &(u64, u64)) -> u64 {
    // The row pair's second field is the frame where its packet begins.
    return row.1;
}

/// What:
///     The `impl Header` block holds packet addressing on the checked index.
/// Why:
///     Playback asks these three methods where a frame lives and which packet owns it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Header
/// ```
impl Header {
    /// What:
    ///     `index` returns the zero-based packet table row that owns `frame`.
    ///     `frame: u64` is a frame number from the start of the audio.
    /// Why:
    ///     For a fixed-frame format the row is simple division,
    ///     which is O(1).
    ///     Variable-frame FLAC uses a binary search over the ordered sample positions,
    ///     keyed by the named `row_start_frame` function.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// index(frame: number): number {
    ///   if (this.block !== 0) return Math.floor(frame / this.block);
    ///   const found = this.offsets.binarySearchByKey(frame, rowStartFrame);
    ///   return found.ok !== undefined ? found.ok : Math.max(0, found.err - 1);
    /// }
    /// ```
    fn index(
        &self,
        frame: u64,
    ) -> usize {
        // What:
        //     `if self.block != 0 { return (frame / self.block) as usize; }` handles fixed-size packets by division.
        //     `as usize` narrows the packet number for use as a list index.
        // Why:
        //     Every fixed packet holds the same number of frames,
        //     so the packet number is the frame divided by the block size.
        if self.block != 0 {
            return (frame / self.block) as usize;
        }
        // What:
        //     `self.offsets.binary_search_by_key(&frame, row_start_frame)` is the standard library's binary search
        //     over the rows ordered by start frame.
        //     `&frame` borrows the wanted key,
        //     and `row_start_frame` is the named function that reads one row's start frame.
        //     The match turns both answers into the owning row's index:
        //     `Ok(index)` is an exact key match and `Err(index)` is where a row with this key would go.
        // Why:
        //     A fast search needs no closure:
        //     a named key function looks at the same number of rows and takes the same time as a partition boundary search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = this.offsets.binarySearchByKey(frame, rowStartFrame);
        // // Ok: advance to the last equal key; Err: one row before the insertion point
        // ```
        return match self.offsets.binary_search_by_key(&frame, row_start_frame) {
            // An exact key match: the index of a row whose start frame equals `frame`.
            Ok(mut index) => {
                // Several rows may share the key; advance while the next row still starts at `frame`.
                while index + 1 < self.offsets.len() && self.offsets[index + 1].1 == frame {
                    index += 1;
                }
                index
            }
            // An absent key: the insertion point, so the row owning `frame` is the one before it.
            Err(index) => index.saturating_sub(1),
        };
    }

    /// What:
    ///     `anchor` returns the frame number where the packet containing `frame` begins.
    ///     `frame: u64` is the target frame.
    /// Why:
    ///     Seeking to a byte address requires landing on a packet start,
    ///     and playback then trims the frames before the requested position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// anchor(frame: number): number {
    ///   if (this.block !== 0) return frame - (frame % this.block);
    ///   return this.offsets[this.index(frame)][1];
    /// }
    /// ```
    pub fn anchor(
        &self,
        frame: u64,
    ) -> u64 {
        // What:
        //     For fixed packets, `frame - frame % self.block` is the nearest packet start at or below `frame`.
        //     `%` is the remainder, so subtracting it rounds the frame down to a multiple of the block.
        // Why:
        //     The decoder can only begin at a packet boundary for a fixed-frame codec.
        if self.block != 0 {
            return frame - frame % self.block;
        }
        // What:
        //     `self.offsets[self.index(frame)].1` returns the start frame of the row owning `frame`.
        //     The `[1]` picks the frame field from the `(offset, frame)` pair.
        // Why:
        //     The variable-frame table records each packet's exact start frame.
        return self.offsets[self.index(frame)].1;
    }

    /// What:
    ///     `packet` returns the absolute byte address,
    ///     encoded byte size and physical frame count of the packet containing `frame`.
    ///     The result tuple is `(u64, usize, u64)`:
    ///     address,
    ///     bytes and frames.
    /// Why:
    ///     Playback hands the encoder bytes to the decoder and
    ///     needs the frame count to advance its position and trim the audible range.
    ///
    /// # Errors
    /// Returns an invalid-data error when the packet table ends before the requested frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// packet(frame: number): [offset: number, bytes: number, frames: number] {
    ///   if (this.fixed !== 0) {
    ///     const offset = Math.floor(frame / this.block) * this.largest;
    ///     const frames = Math.min(this.total - frame, this.block);
    ///     const bytes = this.fixed * frames / this.block;
    ///     return [this.start + offset, bytes, frames];
    ///   }
    ///   const row = this.offsets[this.index(frame)];
    ///   return [this.start + row[0], row[1] - row[0], row[2] - row[1]];
    /// }
    /// ```
    pub fn packet(
        &self,
        frame: u64,
    ) -> io::Result<(u64, usize, u64)> {
        // What:
        //     The fixed-packet branch computes the packet's address and size from its number.
        //     `offset = frame / self.block * self.largest` is the number of whole packets before this one times the full packet size;
        //     `frames = (self.total - frame).min(self.block)` is the frames left or one full block;
        //     `bytes = self.fixed * frames / self.block` scales the full packet size down for a short final packet.
        // Why:
        //     A fixed-width format needs no table:
        //     every packet has the same geometry except a final partial one,
        //     whose byte count shrinks in proportion to its frames.
        if self.fixed != 0 {
            let offset = frame / self.block * self.largest;
            let frames = (self.total - frame).min(self.block);
            let bytes = self.fixed * frames / self.block;
            // What:
            //     `Ok((self.start + offset, bytes as usize, frames))` wraps the address,
            //     narrowed byte count and frame count as a success tuple.
            //     `as usize` narrows the byte count for the caller's buffer length.
            // Why:
            //     The caller gets the three numbers one packet read needs.
            return Ok((self.start + offset, bytes as usize, frames));
        }
        // What:
        //     `self.offsets.get(self.index(frame)..)` borrows the table from the owning row onward,
        //     returning `Some(slice)` or `None` when the index is past the end.
        //     The `let Some(...) = ... else` returns an invalid-data error on `None`.
        // Why:
        //     The packet's end is the next row,
        //     so two rows must remain from the index.
        let Some(tail) = self.offsets.get(self.index(frame)..) else {
            return Err(invalid("CAF packet table ended before the audio"));
        };
        // What:
        //     `let Some(&[(at, first), (end, last)]) = tail.first_chunk::<2>() else { ... }`
        //     takes the first two rows as a pattern:
        //     the packet's start `(at, first)` and the next packet's start `(end, last)`.
        //     `first_chunk::<2>()` returns `Some(&[(u64, u64); 2])` when two rows exist;
        //     the pattern copies both pairs out of the borrow.
        // Why:
        //     The byte length is the distance between the two offsets,
        //     and the frame count is the distance between the two frame numbers.
        let Some(&[(at, first), (end, last)]) = tail.first_chunk::<2>() else {
            return Err(invalid("CAF packet table ended before the audio"));
        };
        // What:
        //     `Ok((self.start + at, (end - at) as usize, last - first))` wraps the absolute address,
        //     byte length and frame count.
        //     The ending row is the next packet's start (or the terminal row at the audio end).
        // Why:
        //     These three numbers let the caller read and decode exactly this packet.
        return Ok((self.start + at, (end - at) as usize, last - first));
    }
}

/// What:
///     `variable` validates a compressed packet table against the audio length.
///     It returns the packet start rows,
///     the priming frame count,
///     the audible end frame and the largest packet length.
/// Why:
///     A table read from the file can name packet lengths that do not add up to the audio chunk,
///     or frame counts inconsistent with the declared valid and padding frames.
///     All of these are checked before any packet is decoded.
///
/// # Errors
/// Returns an invalid-data error for a missing or inconsistent table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function variable(format: Format, table: Uint8Array, length: number):
///   { offsets: [number, number][]; delay: number; end: number; largest: number };
/// ```
fn variable(
    format: &Format,
    table: &[u8],
    length: u64,
) -> io::Result<(Vec<(u64, u64)>, u64, u64, u64)> {
    // What:
    //     `table.split_first_chunk::<24>()` splits the first twenty-four table bytes (four 64-bit counts) from the rest.
    //     The pattern `(fields, mut data)` borrows the fixed counts and gives a mutable slice cursor over the packet entries.
    //     The `let Some(...) = ... else` returns an error when the table is shorter than twenty-four bytes.
    // Why:
    //     Every CAF packet table starts with packet count,
    //     valid frame count and priming/padding counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (table.length < 24) throw invalid("CAF requires a complete packet table");
    // const fields = table.subarray(0, 24), data = { bytes: table.subarray(24) };
    // ```
    let Some((fields, mut data)) = table.split_first_chunk::<24>() else {
        return Err(invalid("CAF requires a complete packet table"));
    };
    // What:
    //     `u64::from_be_bytes(*fields.first_chunk().expect("packet count"))` reads the first 64-bit count.
    //     `fields` is a 24-byte array; `first_chunk` gives its first eight bytes and `*` copies them.
    // Why:
    //     The packet count sizes the offset list and bounds the loop over packet entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = readU64BE(fields, 0);
    // ```
    let count = u64::from_be_bytes(*fields.first_chunk().expect("packet count"));
    // What:
    //     The condition rejects a zero count,
    //     a count above the table's remaining byte count (each entry needs at least one byte),
    //     or a count whose offset list would exceed the shared metadata allowance.
    //     `size_of::<(u64, u64)>()` asks the compiler for the sixteen-byte width of one pair.
    //     `as u64` widens the allowance division for comparison.
    // Why:
    //     These bounds stop a crafted count from reserving unbounded memory or looping past the table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (count === 0n || count > data.bytes.length || count >= METADATA_LIMIT / 16n) throw invalid("invalid CAF packet count");
    // ```
    if count == 0
        || count > data.len() as u64
        || count >= (METADATA_LIMIT / size_of::<(u64, u64)>()) as u64
    {
        return Err(invalid("invalid CAF packet count"));
    }
    // What:
    //     `u64::from_be_bytes(*fields[8..].first_chunk().expect("sample count"))` reads the valid frame count
    //     from the second 64-bit field.
    //     `fields[8..]` borrows the tail from byte eight.
    // Why:
    //     The valid count plus the priming frames gives the number of decoded frames playback delivers.
    let valid = u64::from_be_bytes(*fields[8..].first_chunk().expect("sample count"));
    // What:
    //     `delay` reads the priming frame count from the 32-bit field at byte sixteen
    //     and widens it to 64 bits.
    //     The fourth count is the padding frames after the valid interval.
    // Why:
    //     Priming frames are skipped at the start of the stream,
    //     and padding frames bound how many coded frames may follow the valid ones.
    let delay = u64::from(u32::from_be_bytes(
        *fields[16..].first_chunk().expect("priming"),
    ));
    // Read the padding frame count from the last 32-bit field.
    let remainder = u64::from(u32::from_be_bytes(*fields.last_chunk().expect("padding")));
    // What:
    //     `Vec::with_capacity(count as usize + 1)` reserves the offset list for one row per packet plus the terminal row.
    //     `count as usize` narrows the checked count (it fits the allowance).
    // Why:
    //     The list is filled once in the loop below,
    //     and reserving the exact size avoids reallocation.
    let mut offsets = Vec::with_capacity(count as usize + 1);
    // Running byte offset from the start of the audio data.
    let mut offset = 0;
    // Running frame count at the start of the current packet.
    let mut coded = 0;
    // Largest packet byte length seen so far.
    let mut largest = 0;
    // Frame count of the most recent packet, needed by the final consistency check.
    let mut last = 0;
    // What:
    //     `for index in 0..count` walks each packet entry, with `index` also used to recognise the last entry.
    //     `0..count` is a half-open loop range from zero up to `count`.
    // Why:
    //     Every packet adds one row to the offset list,
    //     and the loop must know when it reaches the final declared entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0n; index < count; index++) { ... }
    // ```
    for index in 0..count {
        // Read this packet's byte length from the variable-length table.
        let bytes = size(&mut data)?;
        // What:
        //     `let frames = if format.frames == 0 { size(&mut data)? } else { u64::from(format.frames) };`
        //     reads a per-packet frame count when the format has variable frames,
        //     or uses the format's fixed frame count otherwise.
        // Why:
        //     FLAC packets vary in frames,
        //     while ALAC and AAC declare a fixed frame count in the description.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frames = format.frames === 0 ? size(data) : format.frames;
        // ```
        let frames = if format.frames == 0 {
            size(&mut data)?
        } else {
            u64::from(format.frames)
        };
        // What:
        //     The condition recognises FFmpeg's empty terminal record in FLAC packet tables:
        //     a zero byte length and zero frames on the very last declared entry.
        //     `index + 1 == count` tests it is the final entry,
        //     and `break` leaves the loop without adding it as a packet.
        // Why:
        //     FFmpeg n9.1 appends this empty record to FLAC tables,
        //     and the terminal row is added after the loop already;
        //     a zero pair anywhere else would duplicate a seek address and is rejected just below.
        if format.tag == *b"flac" && bytes == 0 && frames == 0 && index + 1 == count {
            break;
        }
        // What:
        //     The check rejects an empty byte length or frame count,
        //     and a FLAC packet claiming more than 65,535 frames (the maximum a FLAC frame header can state in its block-size field).
        // Why:
        //     A zero value cannot describe a real packet,
        //     and FLAC's largest legal block size bounds its frame count.
        if bytes == 0 || frames == 0 || (format.tag == *b"flac" && frames > u64::from(u16::MAX)) {
            return Err(invalid("invalid CAF packet dimensions"));
        }
        // Record this packet's start byte and start frame before adding its lengths.
        offsets.push((offset, coded));
        // Advance the byte and frame positions past this packet.
        offset += bytes;
        coded += frames;
        // Keep the largest byte length seen across packets.
        largest = largest.max(bytes);
        // Remember this packet's frame count for the final consistency check.
        last = frames;
    }
    // What:
    //     `if offset != length` checks that the packet byte lengths add up to the audio chunk's length.
    // Why:
    //     Any difference means the table and the data disagree about where the audio ends.
    if offset != length {
        return Err(invalid("CAF packet lengths disagree with the data chunk"));
    }
    // What:
    //     `let Some(end) = delay.checked_add(valid) else { ... };` adds priming frames to the valid frame count,
    //     returning an overflow error when the sum does not fit.
    // Why:
    //     `end` is the first frame after the audible interval,
    //     and it must lie inside the coded frames.
    let Some(end) = delay.checked_add(valid) else {
        return Err(invalid("CAF sample count overflow"));
    };
    // What:
    //     The condition rejects a zero valid count,
    //     an audible end past the coded frames,
    //     a padding count larger than the frames after it,
    //     and a remainder of at least one whole last packet.
    //     `remainder > coded - end` compares padding frames with what remains after the valid interval,
    //     and `coded - end >= last` rejects at least one full trailing packet.
    // Why:
    //     The valid frame count and padding must end inside the final coded packet,
    //     so the last packet is the only one that can be partially audible.
    if valid == 0 || end > coded || remainder > coded - end || coded - end >= last {
        return Err(invalid(
            "CAF packet durations disagree with the audio length",
        ));
    }
    // What:
    //     `offsets.push((offset, coded))` adds the terminal row at the audio end,
    //     which lets the last packet take its end offset and frame count from the next row.
    // Why:
    //     Every packet's byte length and frame count is the distance to the row after it.
    offsets.push((offset, coded));
    // What:
    //     `Ok((offsets, delay, end, largest))` wraps the four results as a success tuple:
    //     packet start rows,
    //     priming frames,
    //     the audible end frame and the largest packet length.
    // Why:
    //     The caller stores all four fields in its `Header`.
    return Ok((offsets, delay, end, largest));
}

/// What:
///     `fixed_frames` validates a fixed-size sample layout and derives the total frame count from the chunk length.
///     `format` is the parsed description and `length: u64` the audio bytes after the edit count.
/// Why:
///     PCM,
///     G.711 and QuickTime IMA packets all have the same byte length,
///     so their total frames follow from one division without a packet table.
///
/// # Errors
/// Returns an invalid-data error for a partial final block or a frame count overflow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixedFrames(format: Format, length: number): number {
///   const bytes = format.bytes;
///   if (length % bytes !== 0n) throw invalid("partial CAF sample block");
///   return length / bytes * format.frames;
/// }
/// ```
fn fixed_frames(
    format: &Format,
    length: u64,
) -> io::Result<u64> {
    // Widen the checked bytes-per-block field to 64 bits.
    let bytes = u64::from(format.bytes);
    // What:
    //     `if !length.is_multiple_of(bytes)` rejects a length that is not a whole number of stored blocks.
    //     `.is_multiple_of(...)` returns whether the remainder is zero without computing it by hand.
    // Why:
    //     A trailing partial block cannot decode into a whole frame.
    if !length.is_multiple_of(bytes) {
        return Err(invalid("partial CAF sample block"));
    }
    // What:
    //     `match (length / bytes).checked_mul(u64::from(format.frames))` multiplies the block count by frames per block,
    //     returning `Some(frames)` unless the product overflows.
    //     The match wraps the value in `Ok` or the overflow in the invalid-data error.
    // Why:
    //     The product is the stream's total frame count,
    //     and an overflow must be reported rather than wrapped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const frames = (length / bytes) * BigInt(format.frames);
    // if (frames > 0xffffffffffffffffn) throw invalid("CAF duration overflow");
    // return frames;
    // ```
    return match (length / bytes).checked_mul(u64::from(format.frames)) {
        Some(frames) => Ok(frames),
        None => Err(invalid("CAF duration overflow")),
    };
}

/// What:
///     `inspect` reads only what file details needs:
///     the stream description,
///     the derived frame count and the format's reported details.
///     `input` is the byte source and `origin: u64` its starting offset.
/// Why:
///     File details can still report a valid description when a later seek index is truncated;
///     only playback needs to construct and validate the full packet index.
///     No audio decoder or transform history is built here.
///
/// # Errors
/// Returns errors from reading the description or the first FLAC frame header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inspect(input: ReadSeek, origin: number): Details {
///   const sections = scan(input, origin, true, true);
///   const frames = sections.valid ?? fixedFrames(sections.format, sections.length);
///   return sections.format.details(sections.cookie ?? empty, firstFrame, frames);
/// }
/// ```
pub(super) fn inspect(
    input: &mut (impl Read + Seek),
    origin: u64,
) -> io::Result<Details> {
    // Walk the chunks in summary mode and restore the position in the caller.
    let sections = scan(input, origin, true, true)?;
    // What:
    //     `match sections.valid { Some(count) => count, None => fixed_frames(&sections.format, sections.length)? }`
    //     uses the packet table's valid frame count when present,
    //     or derives it from the audio length for a fixed-size layout.
    //     `&sections.format` lends the format read-only to `fixed_frames`.
    // Why:
    //     Compressed files get their frame count from the table,
    //     and fixed-size files from one division.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const frames = sections.valid ?? fixedFrames(sections.format, sections.length);
    // ```
    let frames = match sections.valid {
        Some(count) => count,
        None => fixed_frames(&sections.format, sections.length)?,
    };
    // What:
    //     `let mut prefix = [0; 16];` is a sixteen-byte buffer for the first FLAC frame header.
    // Why:
    //     A FLAC cookie may be absent,
    //     and then the frame header is the only place its bit depth appears.
    let mut prefix = [0; 16];
    // A FLAC file reads the first frame header bytes from the audio start.
    if sections.format.tag == *b"flac" {
        // Move the source to the first audio byte.
        input.seek(SeekFrom::Start(sections.start))?;
        // What:
        //     `let bytes = sections.length.min(prefix.len() as u64) as usize;` is how many frame-header bytes to read,
        //     bounded by the audio length and the sixteen-byte buffer.
        //     `prefix.len()` yields the buffer length,
        //     `as u64` widens it for the comparison and `as usize` narrows the result for slicing.
        // Why:
        //     A short audio chunk must not ask for more bytes than it has.
        let bytes = sections.length.min(prefix.len() as u64) as usize;
        // Read the first frame header bytes into the start of the buffer.
        input.read_exact(&mut prefix[..bytes])?;
    }
    // What:
    //     `sections.format.details(sections.cookie.as_deref().unwrap_or_default(), &prefix, frames)`
    //     parses the format's reported details with the optional cookie and the header prefix.
    //     `.as_deref()` turns `Option<Vec<u8>>` into `Option<&[u8]>`,
    //     `.unwrap_or_default()` substitutes an empty slice when there is no cookie,
    //     `&prefix` borrows the sixteen-byte buffer, and `?` returns a format error.
    // Why:
    //     The caller receives the checked details without building a decoder.
    return sections.format.details(
        sections.cookie.as_deref().unwrap_or_default(),
        &prefix,
        frames,
    );
}

/// What:
///     `read` builds the playback header:
///     it walks the chunks,
///     validates the packet index,
///     creates the stream's decoder and seeks the source to the first audio byte.
///     `input` is the byte source,
///     `origin: u64` its starting offset,
///     and `complete: bool` whether the whole file is available.
/// Why:
///     Playback validates complete packet offsets and the active decoder once here,
///     so each packet read and each seek can trust the checked index.
///
/// # Errors
/// Returns errors from the chunk walk,
/// the packet table checks,
/// the format details or opening the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read<R>(input: R, origin: number, complete: boolean): Header {
///   const sections = scan(input, origin, complete, false);
///   // derive fixed or variable index, parse details, open decoder, seek to start
///   return header;
/// }
/// ```
pub(super) fn read<R: Read + Seek>(
    input: &mut R,
    origin: u64,
    complete: bool,
) -> io::Result<Header> {
    // What:
    //     `let Sections { format, cookie, table, start, length, .. } = scan(input, origin, complete, false)?;`
    //     walks the chunks and destructures their record.
    //     `Sections { ... }` lists the fields to bind by name,
    //     and `..` ignores the summary-only `valid` field.
    // Why:
    //     Playback needs the description and buffers but not the summary frame count.
    let Sections {
        format,
        cookie,
        table,
        start,
        length,
        ..
    } = scan(input, origin, complete, false)?;
    // What:
    //     `let block = u64::from(format.block());` is the frames per playback packet as a 64-bit count.
    // Why:
    //     The packet index and fixed-packet size both divide and multiply by it.
    let block = u64::from(format.block());
    // What:
    //     `let (fixed, offsets, priming, total, largest) = if format.bytes != 0 { ... } else { ... };`
    //     derives the five packet-index fields from the format kind.
    //     A format with fixed bytes per packet computes one full packet's byte size as
    //     `bytes * (block / frames)` and leaves the offset list empty,
    //     with zero priming and the fixed frame count as total.
    //     A variable-byte format validates its packet table through `variable`.
    // Why:
    //     Fixed-size PCM gets O(1) addressing with no index,
    //     while compressed formats need their table validated and flattened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let fixed, offsets, priming, total, largest;
    // if (format.bytes !== 0) { const amount = format.bytes * (block / format.frames); [fixed, offsets, priming, total, largest] = [amount, [], 0, fixedFrames(format, length), amount]; }
    // else { [offsets, priming, total, largest] = variable(format, table ?? empty, length); fixed = 0; }
    // ```
    let (fixed, offsets, priming, total, largest) = if format.bytes != 0 {
        let bytes = u64::from(format.bytes);
        let frames = u64::from(format.frames);
        let count = fixed_frames(&format, length)?;
        let amount = bytes * (block / frames);
        // The fixed index, empty table, zero priming, frame count and largest packet size.
        (amount, Vec::new(), 0, count, amount)
    } else {
        // Destructure the validated table results: positions, delay, end and maximum.
        let (positions, delay, last, maximum) =
            variable(&format, table.as_deref().unwrap_or_default(), length)?;
        // No fixed packet size, the rows, the priming frames, total frames and largest packet.
        (0, positions, delay, last, maximum)
    };
    // What:
    //     `let mut first = [0; 16];` is the FLAC frame-header buffer again;
    //     `let prefix = if format.tag == *b"flac" { ... } else { &[][..] };` borrows up to sixteen bytes
    //     of the first frame header for FLAC and an empty slice for every other format.
    //     `input.seek(...)` moves to the audio start,
    //     `offsets[1].0` is the first packet's end offset (so the first header length),
    //     `min(first.len())` bounds it to the buffer,
    //     and `&first[..bytes]` borrows the bytes read.
    //     `&[][..]` is an empty slice literal.
    // Why:
    //     Without a cookie, FLAC precision lives only in the frame header,
    //     whose maximum length is sixteen bytes including its eight-bit CRC.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = new Uint8Array(16);
    // const prefix = equals(format.tag, 'flac') ? readFirstFrameHeader(input, start, offsets[1][0]) : new Uint8Array(0);
    // ```
    let mut first = [0; 16];
    let prefix = if format.tag == *b"flac" {
        input.seek(SeekFrom::Start(start))?;
        let bytes = (offsets[1].0 as usize).min(first.len());
        input.read_exact(&mut first[..bytes])?;
        &first[..bytes]
    } else {
        &[][..]
    };
    // What:
    //     `let details = format.details(cookie.as_deref().unwrap_or_default(), prefix, total - priming)?;`
    //     parses the stream details with the audible frame count: total frames minus priming frames.
    //     `cookie.as_deref()` borrows the optional cookie as a slice,
    //     `.unwrap_or_default()` gives an empty slice when absent,
    //     and `?` returns a format error.
    // Why:
    //     The reported duration excludes priming frames.
    let details = format.details(
        cookie.as_deref().unwrap_or_default(),
        prefix,
        total - priming,
    )?;
    // What:
    //     `let decoder = format.open(cookie.as_deref().unwrap_or_default(), &details)?;`
    //     builds the decoder selected by the description,
    //     passing the cookie and the checked details.
    // Why:
    //     The decoder is opened once per stream and keeps its history across packets.
    let decoder = format.open(cookie.as_deref().unwrap_or_default(), &details)?;
    // Rewind the source to the first audio byte so the first packet read starts there.
    input.seek(SeekFrom::Start(start))?;
    // What:
    //     `Ok(Header { ... })` wraps the finished playback header.
    //     Every field is shorthand-initialised from its local.
    // Why:
    //     Playback begins with the decoder ready and the source at the audio start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { details, decoder, start, block, priming, total, largest, fixed, offsets };
    // ```
    return Ok(Header {
        details,
        decoder,
        start,
        block,
        priming,
        total,
        largest,
        fixed,
        offsets,
    });
}
