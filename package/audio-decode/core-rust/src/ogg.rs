// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Ogg Opus packet reader for one mono or stereo logical stream.
//!     It stops at the first end-of-stream page and requires an intact page sequence.
//!     Each returned packet carries the exact frame range to keep after decoding,
//!     including the stream's pre-skip and the last page's end trim.
//!     Seeking is available on seekable inputs,
//!     and the caller handles decoder pre-roll.
//!     RFC 7845 section 4 defines one-page offsets and whole-packet trimming;
//!     RFC 6716 sections 3.1 and 3.2 define packet framing and duration.
//! Why:
//!     Both players decode Ogg Opus through this reader,
//!     so page verification,
//!     packet assembly and the sample clock live in one place.
//!     Adapted 2026-12-31 from FFmpeg n9.1 `libavformat/oggdec.c ogg_packet`
//!     and `libavformat/oggparseopus.c opus_packet`
//!     (copyright (C) 2005 Michael Ahlberg and Måns Rullgård,
//!     MIT;
//!     copyright (c) 2012 Nicolas George,
//!     LGPL-2.1-or-later;
//!     see NOTICE.md).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Packet = { data: Uint8Array; startFrame: bigint; decodedFrames: number; trimStart: number; trimEnd: number };
//! class OpusReader<R> {
//!   open(input: R): OpusReader<R>;
//!   tryOpen(input: R): { reader?: OpusReader<R>; error?: Error };
//!   nextPacket(): Packet | undefined;
//!   header(): OpusHeader;
//! }
//! ```

/// What:
///     `#[path = "ogg_opus_clock.rs"] mod clock;` declares a child module whose source sits
///     in a sidecar file instead of a `clock/` folder.
///     `clock::Clock` is the sample clock that stamps each page's packets with their audible
///     frame positions and trims.
/// Why:
///     Keeping the packet clock independent of page and seek buffering lets strict packet
///     inspection and playback drift policy share one timing implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Clock } from './ogg_opus_clock.ts';
/// ```
#[path = "ogg_opus_clock.rs"]
mod clock;
/// What:
///     `Clock` is the packet clock type defined in the sibling module `ogg_opus_clock.rs`,
///     imported here so this file can name it without the `clock::` prefix.
/// Why:
///     `OpusReader` stores one `Clock` and calls its `stamp` method as pages are read;
///     importing the type keeps the field and constructor readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Clock } from './ogg_opus_clock.ts';
/// ```
use clock::Clock;

/// What:
///     The `chain` module in `ogg_chain.rs` verifies joined recordings after a detected stream end,
///     and the `header` module in `ogg_header.rs` reads the two mandatory Opus headers.
/// Why:
///     Joined-file validation and header parsing have their own files so this one stays focused on
///     the packet queue and its sample clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as chain from './ogg_chain.ts';
/// import * as header from './ogg_header.ts';
/// ```
#[path = "ogg_chain.rs"]
mod chain;
#[path = "ogg_header.rs"]
/// What:
///     The `header` module in `ogg_header.rs` reads the mandatory Opus identification and
///     comment headers through the shared page reader.
/// Why:
///     Header parsing has its own file so this one stays focused on the packet queue and sample clock,
///     while the shared probe can reuse the already-read identification page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as header from './ogg_header.ts';
/// ```
mod header;
/// What:
///     The `metadata` module in `ogg_metadata.rs` reads the original container duration and
///     Vorbis-comment payload for File details;
///     `Description` is re-exported because callers outside this module name it through the `ogg` module.
/// Why:
///     File details reads tags and duration without constructing a playback reader,
///     and its public type is part of this module's API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Description } from './ogg_metadata.ts';
/// ```
#[path = "ogg_metadata.rs"]
mod metadata;
/// What:
///     `Description` is the File details record defined in the sibling module `ogg_metadata.rs`,
///     re-exported publicly because callers outside this module name it as `ogg::Description`.
/// Why:
///     File details reads tags and duration through this public API without constructing a playback reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Description } from './ogg_metadata.ts';
/// ```
pub use metadata::Description;
/// What:
///     The `page` module in `ogg_page.rs` holds `Page`,
///     `Pages` and `invalid`,
///     the shared verified-page parser and its `InvalidData` error constructor.
///     `pub(crate)` re-exports the module inside the crate because Vorbis,
///     FLAC and seek helpers use it too.
/// Why:
///     Every Ogg codec reads the same verified pages,
///     so the page module is the crate's one framing implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Page, Pages, invalid } from './ogg_page.ts';
/// ```
#[path = "ogg_page.rs"]
pub(crate) mod page;
/// What:
///     The `page_seek` module in `ogg_page_seek.rs` holds `Search` and the shared tail and bisection probes.
///     `pub(crate)` makes those probes available to the Vorbis and FLAC seek modules.
/// Why:
///     Opus,
///     Vorbis and FLAC all seek through checksum-verified pages with the same weight calculation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pageSeek from './ogg_page_seek.ts';
/// ```
#[path = "ogg_page_seek.rs"]
pub(crate) mod page_seek;
/// What:
///     The `seek` module in `ogg_seek.rs` adds the seekable-input methods to `OpusReader`.
/// Why:
///     Seek state and page bisection are substantial enough for a sibling file while still
///     being methods on the reader this file defines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './ogg_seek.ts'; // adds seekToFrame and durationFrames to OpusReader
/// ```
#[path = "ogg_seek.rs"]
mod seek;

/// What:
///     `crate::opus::RATE` is the crate's fixed Opus output rate,
///     48,000 frames per second.
/// Why:
///     RFC 6716 and RFC 7845 fix the Opus decoder output clock at 48 kHz regardless of encoder input rate,
///     and packet frame counts are computed in that clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RATE } from './opus.ts';
/// ```
use crate::opus::RATE;
/// What:
///     `OpusHeader` is the parsed RFC 7845 identification record from `ogg_header.rs`;
///     it is re-exported because callers outside this module read the fixed layout and pre-skip through it.
/// Why:
///     Playback configures its decoder and computes trims from this type,
///     so it must be public beside `OpusReader`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { OpusHeader } from './ogg_header.ts';
/// ```
pub use header::OpusHeader;
/// What:
///     `oxideav_opus` is a pure-Rust implementation of Opus from RFC 6716 and RFC 7845.
///     `OpusPacket` parses a complete Opus packet into its TOC byte and frames,
///     `OpusTocByte` decodes the TOC byte's configuration and frame-count code,
///     `MAX_FRAME_BYTES` is the 1,275-byte limit for one Opus frame,
///     and `MAX_AUDIO_PACKET_BYTES_PER_STREAM` is the 61,440-byte accepted packet limit per stream
///     from RFC 7845 section 6.
/// Why:
///     The reader needs the same frame-packing validation and duration arithmetic the decoder uses,
///     so a malformed packet fails before it reaches decoding and a packet spanning many Ogg pages
///     is bounded by the RFC's memory-safety limit.
///     `MAX_FRAME_BYTES` lets the common single-frame code-zero packet skip building a frame-reference list,
///     and `MAX_AUDIO_PACKET_BYTES_PER_STREAM` bounds the partial packet accumulated across pages.
///     In TypeScript the same work would parse the RFC 6716 TOC byte and §3.2 frame lengths from the packet bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // const MAX_AUDIO_PACKET_BYTES_PER_STREAM = 61_440; // RFC 7845 section 6
/// // const MAX_FRAME_BYTES = 1275; // RFC 6716 section 3.2
/// // opusPacketParse(data) reads the TOC byte and frame lengths from a Uint8Array.
/// ```
use oxideav_opus::{
    MAX_AUDIO_PACKET_BYTES_PER_STREAM,
    MAX_FRAME_BYTES,
    OpusPacket,
    OpusTocByte,
};
/// What:
///     The `page` module in `ogg_page.rs` is the crate's shared verified-page parser.
///     `Page` is one checksum-verified Ogg page,
///     `Pages` owns a byte input with its stream serial and expected page sequence,
///     and `invalid` builds an `InvalidData` error from a fixed message.
/// Why:
///     Bringing those three names into scope lets `OpusReader` construct and reject pages
///     without writing a `page::` prefix on every use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Page, Pages, invalid } from './ogg_page.ts';
/// ```
use page::{
    Page,
    Pages,
    invalid,
};
/// What:
///     `std::collections::VecDeque` is a double-ended queue from Rust's standard library,
///     a growable list whose front and back can both be pushed to or popped from.
///     Its siblings are `Vec<T>` (only a list,
///     best for stack-like ends) and `LinkedList<T>`
///     (a linked list without contiguous storage).
/// Why:
///     The reader fills one page's packets at the back and hands them out from the front with `pop_front`,
///     so a deque avoids shifting the whole list on every packet.
///     `Vec` would require removing index zero and moving the rest,
///     and `LinkedList` allocates per packet
///     and is slower for this short queue.
///     In TypeScript an array with a read index or `shift()` plays the same role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // const ready: Packet[] = [];
/// // const next = ready.shift();
/// ```
use std::collections::VecDeque;
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`,
///     and `Read` is the trait a byte source implements (like a stream reader in TypeScript).
/// Why:
///     `OpusReader` accepts any readable source,
///     calls `pages.next()` which returns `io::Result`,
///     and returns I/O errors to the player without knowing the source type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // throw Object.assign(new Error("Invalid Opus packet"), { kind: "InvalidData" });
/// ```
use std::io::{
    self,
    Read,
};

/// What:
///     `Packet` is one compressed Opus packet and the exact frame range to keep after decoding.
///     Even a packet with no audible frames affects the decoder's prediction history,
///     so it is returned with zero kept frames rather than dropped.
///     All counts are per channel at 48 kHz,
///     independent of the output layout.
///     `#[derive(Debug, PartialEq, Eq)]` generates debug printing and value equality for tests and callers;
///     the struct has plain fields,
///     so the generated comparison checks every field.
/// Why:
///     Playback decodes each packet,
///     applies the two trims,
///     and advances its frame target,
///     while tests compare packets by value to check that seeks return the same suffix as linear playback.
///     The struct owns its `data` vector so a packet stays valid after the next page is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Packet = {
///   data: Uint8Array;
///   startFrame: bigint;
///   decodedFrames: number;
///   trimStart: number;
///   trimEnd: number;
/// };
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Packet {
    /// What:
    ///     `data: Vec<u8>` owns the complete Opus packet bytes with Ogg page framing removed.
    ///     `Vec<u8>` is a growable heap byte list,
    ///     sibling of borrowed `&[u8]` and fixed `[u8; N]`;
    ///     the packet length varies per packet and the bytes must outlive the page read that produced them.
    /// Why:
    ///     The Opus decoder consumes this compressed packet and tests compare its exact bytes.
    pub data: Vec<u8>,
    /// What:
    ///     `start_frame: u64` is the absolute PCM frame position immediately before the first kept frame,
    ///     in 48 kHz frames per channel.
    ///     A cropped stream can start above zero,
    ///     and fully discarded packets leave the position unchanged;
    ///     subtract the first packet's value for elapsed time.
    ///     `u64` is an unsigned 64-bit integer,
    ///     sibling of `u32`,
    ///     `i64` and `usize`;
    ///     granule positions and frame counts are non-negative and can exceed 32 bits,
    ///     while `i64` is signed
    ///     and `usize` changes width between platforms.
    /// Why:
    ///     The player reports playback position and seeks by frame number,
    ///     and a cropped Ogg stream's granule timeline starts above zero rather than at the first audible frame.
    pub start_frame: u64,
    /// What:
    ///     `decoded_frames: u32` is the decoder's full output frame count for this packet at 48 kHz,
    ///     before either trim is applied.
    ///     `u32` is an unsigned 32-bit integer,
    ///     sibling of `u16`,
    ///     `u64` and `i32`;
    ///     one Opus packet is at most 120 ms,
    ///     which is 5,760 frames at 48 kHz,
    ///     so a wider or signed type would waste width and `i32` could not carry the API's unsigned frame count.
    /// Why:
    ///     The decoder output length must match this count before trims are applied,
    ///     and the clock uses it to distribute page duration across packets.
    pub decoded_frames: u32,
    /// What:
    ///     `trim_start: u32` is the number of frames to discard from the beginning of this packet's decoded output,
    ///     already including this packet's share of the stream pre-skip.
    /// Why:
    ///     The encoder's priming frames and the start of a cropped stream must be decoded for history
    ///     but not played,
    ///     so the decoder still runs and the player skips these frames.
    pub trim_start: u32,
    /// What:
    ///     `trim_end: u32` is the number of frames to discard from the end of this packet's decoded output.
    ///     The two discard ranges never overlap.
    /// Why:
    ///     RFC 7845 section 4.4 lets the final page's granule cut the last packet short,
    ///     so its tail padding must be dropped even though the decoder returns a full packet.
    pub trim_end: u32,
}

/// What:
///     `impl Packet` adds the two packet-construction helpers used by the page reader.
/// Why:
///     Validating Opus frame packing belongs with the packet type whose length it computes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Static methods on Packet.
/// ```
impl Packet {
    /// What:
    ///     `frames` verifies Opus frame packing for one compressed packet and returns its decoded frame count
    ///     at 48 kHz:
    ///     configuration frame duration times frame count,
    ///     converted from tenths of a millisecond.
    ///     `data: &[u8]` borrows the packet bytes read-only;
    ///     `u32` is the returned frame count type.
    ///     `io::Result<u32>` is Rust's `Result` with `io::Error` as the failure type:
    ///     `Ok` carries the count and `Err` carries an `InvalidData` error.
    ///     The code reads the TOC byte directly for the common code-zero single-frame case,
    ///     whose body length is checked against `MAX_FRAME_BYTES`,
    ///     and otherwise calls `OpusPacket::parse` to validate all frame-packing rules before trusting the duration.
    /// Why:
    ///     RFC 6716 section 3.2 defines four frame-packing codes whose duration depends on the TOC and frame count;
    ///     a broken time field in one packet would shift every packet after it on that page.
    ///     The fast path avoids a short-lived vector of frame references for the common one-frame packet.
    ///     `&[u8]` is used instead of `Vec<u8>` because the caller still owns the packet bytes,
    ///     and `DataView`-style reads in TypeScript would read the same TOC and frame length bytes.
    ///
    /// # Errors
    /// Returns `InvalidData` when the packet is empty,
    /// malformed under RFC 6716 section 3.2,
    /// or exceeds the single-frame byte limit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static frames(data: Uint8Array): number {
    ///   const TENTHS_PER_SECOND = 10_000;
    ///   const [toc, body] = [data[0], data.subarray(1)];
    ///   const tenths = (toc & 3) === 0 && body.length <= MAX_FRAME_BYTES
    ///     ? OpusTocByte.fromByte(toc).frameSizeTenthsMs
    ///     : OpusPacket.parse(data).toc.frameSizeTenthsMs * OpusPacket.parse(data).frameCount();
    ///   return (tenths * RATE) / TENTHS_PER_SECOND;
    /// }
    /// ```
    pub(crate) fn frames(data: &[u8]) -> io::Result<u32> {
        /// What:
        ///     `const TENTHS_PER_SECOND: u32 = 10_000;` is the number of tenths of a millisecond in one second.
        ///     `const` is a compile-time constant with an explicit `u32` type.
        /// Why:
        ///     RFC 6716 reports frame durations in tenths of a millisecond,
        ///     and dividing by this constant converts them to seconds before multiplying by the 48 kHz rate.
        ///     RFC 6716 section 3.2.5 caps one packet at 120 ms,
        ///     or 1,200 tenths.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const TENTHS_PER_SECOND = 10_000;
        /// ```
        const TENTHS_PER_SECOND: u32 = 10_000;
        // What:
        //     `data.split_first()` returns `Some((first_byte_ref, rest_slice))` when the packet is non-empty
        //     and `None` when it is empty.
        //     The `match` arm's guard `toc & 3 == 0 && body.len() <= MAX_FRAME_BYTES` selects the code-zero
        //     single-frame fast path: bitwise `&` with `3` extracts the two frame-count code bits
        //     (code zero is `00`), and the body length is checked against the 1,275-byte frame limit.
        //     `OpusTocByte::from_byte(toc).frame_size_tenths_ms` decodes the TOC configuration's frame duration.
        //     In the `_` arm, `OpusPacket::parse(data)` validates all four packing codes and returns its frame
        //     count; `frame_size_tenths_ms * frame_count()` is the packet duration in tenths,
        //     computed in `u32` because both factors are small counts.
        // Why:
        //     Code zero packs the entire body as exactly one frame, so its duration is just the TOC configuration
        //     and checking the body limit separately matches `parse`'s rule for that code.
        //     Every other code needs the parser to find frame boundaries and count frames,
        //     and any parse failure becomes the fixed `InvalidData` error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let tenths: number;
        // if (data.length > 0 && (data[0] & 3) === 0 && data.length - 1 <= MAX_FRAME_BYTES) {
        //   tenths = OpusTocByte.fromByte(data[0]).frameSizeTenthsMs;
        // } else {
        //   let parsed; try { parsed = OpusPacket.parse(data); } catch { throw invalid("Invalid Opus packet"); }
        //   tenths = parsed.toc.frameSizeTenthsMs * parsed.frameCount();
        // }
        // ```
        let tenths = match data.split_first() {
            // Code zero with a body inside the single-frame byte limit avoids a frame-reference vector.
            Some((&toc, body)) if toc & 3 == 0 && body.len() <= MAX_FRAME_BYTES => {
                u32::from(OpusTocByte::from_byte(toc).frame_size_tenths_ms)
            }
            // Every other packet goes through the full RFC 6716 frame-packing parser.
            _ => {
                let parsed = match OpusPacket::parse(data) {
                    // `Ok(parsed)` holds the validated TOC and frame slices.
                    Ok(parsed) => parsed,
                    // Any library parse error becomes the fixed invalid-packet error.
                    Err(_) => return Err(invalid("Invalid Opus packet")),
                };
                u32::from(parsed.toc.frame_size_tenths_ms) * parsed.frame_count() as u32
            }
        };
        // What:
        //     `Ok(tenths * RATE / TENTHS_PER_SECOND)` converts the packet duration from tenths of a millisecond
        //     to 48 kHz frames by multiplying by `RATE` and dividing by `TENTHS_PER_SECOND`,
        //     and wraps the result in `Ok` as the success value.
        //     The product is at most 1,200 * 48,000 = 57,600,000, which fits `u32`.
        // Why:
        //     All packet timing in this crate is counted in 48 kHz frames per channel,
        //     and `RATE` comes from the crate's Opus module.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (tenths * RATE) / TENTHS_PER_SECOND;
        // ```
        return Ok(tenths * RATE / TENTHS_PER_SECOND);
    }

    /// What:
    ///     `parse` builds a zero-trim `Packet` from one complete compressed packet
    ///     after checking its frame packing with `frames`.
    ///     `data: Vec<u8>` takes ownership of the packet bytes by value;
    ///     the caller moves them in so no copy is made.
    /// Why:
    ///     The page reader has just assembled these bytes and parsed their duration;
    ///     the clock fills the trim and start-frame fields later on the same page.
    ///
    /// # Errors
    /// Returns `InvalidData` when the packet violates RFC 6716 frame packing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static parse(data: Uint8Array): Packet {
    ///   const decodedFrames = Packet.frames(data);
    ///   return { data, startFrame: 0n, decodedFrames, trimStart: 0, trimEnd: 0 };
    /// }
    /// ```
    pub(crate) fn parse(data: Vec<u8>) -> io::Result<Self> {
        // What:
        //     `Self::frames(&data)?` validates the packet and computes its decoded frame count;
        //     `&data` borrows the vector's bytes read-only, and `?` returns any invalid-packet error.
        // Why:
        //     A malformed packet must fail before the zero-trim record is constructed or queued.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decodedFrames = Packet.frames(data);
        // ```
        let decoded_frames = Self::frames(&data)?;
        // What:
        //     `Ok(Self { data, start_frame: 0, decoded_frames, trim_start: 0, trim_end: 0 })`
        //     moves `data` into the record and zeroes the position and both trims.
        //     `Self` is `Packet` here.
        // Why:
        //     The page timestamp applies to its last finished packet, so timing and trims are assigned
        //     together by the clock after every packet on the page is collected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { data, startFrame: 0n, decodedFrames, trimStart: 0, trimEnd: 0 };
        // ```
        return Ok(Self {
            data,
            start_frame: 0,
            decoded_frames,
            trim_start: 0,
            trim_end: 0,
        });
    }
}

/// What:
///     `OpusReader<R>` owns the input reader,
///     the Opus headers,
///     the unfinished packet bytes,
///     the finished packets waiting for the caller,
///     the sample clock and the seek state.
///     `R` is a generic source type;
///     reading needs only `Read`.
///     `partial` holds bytes of a packet that started on an earlier page,
///     `ready` is the deque of complete packets from the current page,
///     `play_through_drift` lets playback keep ordered packets when page times drift,
///     `ended` records that the final page was reached or an error was terminal,
///     `header_bytes` is the byte count through the headers for computing the absolute audio start,
///     `first_expected` saves the serial and next sequence for rewinding,
///     `audio_start`,
///     `first_frame`,
///     `first_page_bytes` and `first_page_frames` hold seek measurements,
///     `duration` is the audible frame count learned so far,
///     and `verified_end` is the checked physical end of a complete stream.
/// Why:
///     A packet that began on a previous page belongs to the page that ends it,
///     so unfinished bytes,
///     queued packets,
///     the clock and the seek measurements must live together across calls to `next_packet`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OpusReader<R> {
///   private pages: Pages<R>;
///   private header: OpusHeader;
///   private partial = new Uint8Array(0);
///   private ready: Packet[] = [];
///   private clock: Clock;
///   private playThroughDrift = false;
///   private ended = false;
///   private headerBytes = 0n;
///   private firstExpected: [number, number];
///   private audioStart?: bigint;
///   private firstFrame?: bigint;
///   private firstPageBytes = 0n;
///   private firstPageFrames = 0n;
///   private duration?: bigint;
///   private verifiedEnd?: bigint;
/// }
/// ```
pub struct OpusReader<R> {
    /// What:
    ///     `pages: Pages<R>` owns the byte input and the expected stream serial and page sequence.
    /// Why:
    ///     Every page read must pass checksum and continuity checks before its packets are trusted.
    pages: Pages<R>,
    /// What:
    ///     `header: OpusHeader` stores the fixed channel count,
    ///     pre-skip,
    ///     input rate and output gain parsed from the identification packet.
    /// Why:
    ///     Every packet trim and every seek uses the pre-skip,
    ///     and callers read the fixed layout through `header()`.
    header: OpusHeader,
    /// What:
    ///     `partial: Vec<u8>` buffers bytes of a packet that started on an earlier page and is completed later.
    ///     `Vec<u8>` is explained on `Packet::data`.
    /// Why:
    ///     An Ogg packet can span several pages,
    ///     and its remainder bytes must survive between page reads
    ///     until the lace shorter than 255 ends it.
    partial: Vec<u8>,
    /// What:
    ///     `ready: VecDeque<Packet>` holds the completed packets of the current page until the caller pops them.
    /// Why:
    ///     `next_packet` returns one packet per call,
    ///     while reading happens a page at a time,
    ///     so one page's packets wait in order in this queue.
    ready: VecDeque<Packet>,
    /// What:
    ///     `clock: Clock` is the playback sample clock that assigns absolute start frames and trims
    ///     to every packet on a page.
    /// Why:
    ///     Page granule positions only describe the page's last packet,
    ///     so the clock computes each packet's share and carries the running position and pre-skip across pages.
    clock: Clock,
    /// What:
    ///     `play_through_drift: bool` is true only for the playback reader,
    ///     allowing it to keep consecutive intact packets whose page timestamps differ from packet durations.
    ///     `bool` is Rust's two-value boolean type;
    ///     its siblings are the integer types,
    ///     which also number two values but are not restricted to them.
    /// Why:
    ///     A packet inspector must still see timestamp errors,
    ///     while the audio player can recover intact ordered packets from a recording whose timestamps drift.
    ///     `bool` makes that policy choice explicit instead of a numeric flag.
    play_through_drift: bool,
    /// What:
    ///     `ended: bool` records that the final end-of-stream page was reached
    ///     or that a read failed and no more packets will be returned.
    /// Why:
    ///     A complete stream returns `None` after its final page without reading past it,
    ///     and an error stays terminal instead of retrying a damaged page.
    ended: bool,
    /// What:
    ///     `header_bytes: u64` is the number of bytes consumed through the headers,
    ///     independent of the input's initial cursor when this stream is embedded in a larger source.
    ///     `u64` is explained on `Packet::start_frame`.
    /// Why:
    ///     The absolute byte offset of the audio is the current source position minus bytes read since the headers,
    ///     so the header count must be remembered to compute it on the first seek.
    header_bytes: u64,
    /// What:
    ///     `first_expected: (u32, u32)` is the stream serial and next sequence number immediately after the headers,
    ///     saved so a rewind can restore page continuity.
    /// Why:
    ///     Seeking back to the first audio page must reinstall the expected sequence number
    ///     that the headers left in the page reader.
    first_expected: (u32, u32),
    /// What:
    ///     `audio_start: Option<u64>` is the absolute byte address of the first audio page,
    ///     learned only on the first reposition.
    ///     `Option<T>` is Rust's "value or nothing",
    ///     sibling of `Result<T, E>` which carries an error when absent;
    ///     `Option<u64>` stores the address once known and `None` before the first seek.
    /// Why:
    ///     A reader may be opened inside a larger byte source (for example after an ID3 tag),
    ///     and the first seek computes the audio's absolute offset exactly once.
    audio_start: Option<u64>,
    /// What:
    ///     `first_frame: Option<u64>` is the initial absolute PCM position computed from the first page
    ///     that completes a packet,
    ///     absent until such a page is read.
    /// Why:
    ///     A cropped stream's timeline starts above zero,
    ///     and elapsed playback time is measured from this value.
    first_frame: Option<u64>,
    /// What:
    ///     `first_page_bytes: u64` is the measured byte length of the first audio page containing a completed packet.
    /// Why:
    ///     A regular file's first page cadence guides the initial seek probe's read window size.
    first_page_bytes: u64,
    /// What:
    ///     `first_page_frames: u64` is the measured decoded frame span of that same first page.
    /// Why:
    ///     The seek search uses it to decide when the target is close enough to walk pages
    ///     instead of probing another distant byte range.
    first_page_frames: u64,
    /// What:
    ///     `duration: Option<u64>` is the audible frame count,
    ///     learned either by linear playback reaching the final page or by the tail probe in `duration_frames`.
    /// Why:
    ///     Duration is absent on a partial stream and becomes known once one of those paths sees the end;
    ///     `Option` distinguishes an unknown duration from a real zero.
    duration: Option<u64>,
    /// What:
    ///     `verified_end: Option<u64>` is the physical byte address just past a complete stream's final page,
    ///     set only after the tail has been checked.
    /// Why:
    ///     A seek inside a chained file must not bisect past this byte into a later recording,
    ///     and `Option` keeps that limit absent until the tail is verified.
    verified_end: Option<u64>,
}
/// What:
///     `impl<R: Read> OpusReader<R>` adds opening,
///     borrowing and packet-reading methods to the reader.
/// Why:
///     Opening reads the mandatory headers through the same page parser as audio,
///     and packet reading assembles Ogg laces into the compressed packets the decoder consumes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on OpusReader<R extends Read>.
/// ```
impl<R: Read> OpusReader<R> {
    /// What:
    ///     `open` reads through the mandatory headers and stops before audio,
    ///     returning a reader ready for `next_packet`.
    ///     `input: R` takes ownership of the byte source.
    /// Why:
    ///     A caller can check the output layout and pre-skip from `header()` before opening the decoder,
    ///     and the reader owns the source so its page position survives across calls.
    ///     This wrapper flattens the error pair that `try_open` returns for source recovery.
    ///
    /// # Errors
    /// Returns I/O errors,
    /// `InvalidData` for broken framing,
    /// and `Unsupported`
    /// for interleaved streams or channel mappings outside family zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(input: R): OpusReader<R> {
    ///   const result = OpusReader.tryOpen(input);
    ///   if (result.error) throw result.error;
    ///   return result.reader;
    /// }
    /// ```
    pub fn open(input: R) -> io::Result<Self> {
        // What:
        //     `Self::try_open(input)` returns `Result<Self, (R, io::Error)>`.
        //     The match returns `Ok(reader)` unchanged and turns `Err((_, error))` into `Err(error)`,
        //     discarding the returned source with `_`.
        // Why:
        //     Callers of `open` gave up ownership and only want the error,
        //     unlike `try_open` callers that may reclaim the source on a failed probe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return Self.tryOpen(input); } catch (e) { throw e.error; }
        // ```
        return match Self::try_open(input) {
            // A successful open returns the reader directly.
            Ok(reader) => Ok(reader),
            // A failed open drops the recovered source and keeps only the error.
            Err((_, error)) => Err(error),
        };
    }

    /// What:
    ///     `try_open` reads only the mandatory headers and returns ownership of `input`
    ///     together with the error when opening fails.
    ///     `Result<Self, (R, io::Error)>` has the reader on success and a pair of source and error on failure,
    ///     so the caller can reuse the same source for another reader.
    /// Why:
    ///     The shared probe tries one format after another on the same handle;
    ///     only reading the headers and no seek or size query lets a forward-only source be probed too.
    ///     `Result` with a tuple error is used instead of a custom error type because only one failure
    ///     needs to carry the source back.
    ///
    /// # Errors
    /// Returns the input at its current position together with the header error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static tryOpen(input: R): { reader?: OpusReader<R>; source?: R; error?: Error } {
    ///   const pages = new Pages(input);
    ///   let id;
    ///   try { id = pages.next(); } catch (error) { return { source: pages.input, error }; }
    ///   return OpusReader.fromIdentification(pages, id);
    /// }
    /// ```
    pub fn try_open(input: R) -> Result<Self, (R, io::Error)> {
        // What:
        //     `let mut pages = Pages::new(input);` wraps the source in the page parser.
        // Why:
        //     The first page is an ordinary checksum-verified page that establishes the stream serial.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pages = new Pages(input);
        // ```
        let mut pages = Pages::new(input);
        // What:
        //     `match pages.next()` returns the verified first page on success,
        //     and on error returns `Err((pages.input, error))`, reclaiming the owned source from `pages`.
        // Why:
        //     Returning the source on failure is what lets the shared probe try another container.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let id;
        // try { id = pages.next(); } catch (error) { return { source: pages.input, error }; }
        // ```
        let id = match pages.next() {
            // A valid first page continues to header parsing.
            Ok(first) => first,
            // A failed first page returns the source and its error to the caller.
            Err(error) => return Err((pages.input, error)),
        };
        // What:
        //     `Self::from_identification(pages, id)` continues with the already-read first page
        //     and returns its `Result<Self, (R, io::Error)>` directly as the tail expression.
        // Why:
        //     The shared probe also reads the first page before dispatching by packet contents,
        //     so this entry point reuses a page instead of reading it twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return OpusReader.fromIdentification(pages, id);
        // ```
        return Self::from_identification(pages, id);
    }

    /// What:
    ///     `from_identification` completes header parsing from the already-verified identification page,
    ///     builds the initial sample clock and reader state,
    ///     and returns the reader or the source and error.
    ///     `pages` is the page reader after the first page,
    ///     and `id` is that first page.
    /// Why:
    ///     The shared Ogg probe reads the first page once to choose between Opus,
    ///     FLAC and Vorbis,
    ///     and this constructor reuses that page for the Opus path.
    ///
    /// # Errors
    /// Returns the owned source and the header error when the identification or comment header is invalid.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromIdentification(pages: Pages<R>, id: Page): OpusReader<R> {
    ///   let header; try { header = readHeaders(pages, id); } catch (error) { return { source: pages.input, error }; }
    ///   // build reader with clock { previousGranule: undefined, audible: 0n, skip: header.preSkip }
    /// }
    /// ```
    pub(crate) fn from_identification(
        mut pages: Pages<R>,
        id: Page,
    ) -> Result<Self, (R, io::Error)> {
        // What:
        //     `header::read(&mut pages, id)` parses the identification page and consumes the comment header;
        //     `&mut pages` lends the page reader so the header reader can advance it.
        //     On error the match returns the owned source from `pages.input` with the error.
        // Why:
        //     Headers must be checked before allocating any audio reader state,
        //     and returning the source keeps the shared probe's recovery contract.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let header;
        // try { header = readHeaders(pages, id); } catch (error) { return { source: pages.input, error }; }
        // ```
        let header = match header::read(&mut pages, id) {
            // A valid header set proceeds to reader construction.
            Ok(parsed) => parsed,
            // A header failure returns the source and error to the caller.
            Err(error) => return Err((pages.input, error)),
        };
        // What:
        //     `Clock { previous_granule: None, audible: 0, skip: u32::from(header.pre_skip) }`
        //     starts the sample clock with no previous page position, zero audible frames
        //     and the stream's initial pre-skip converted from `u16` to `u32`.
        // Why:
        //     The first page's granule establishes the stream's starting position,
        //     and forgetting the whole pre-skip is needed before any audio is stamped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const clock = { previousGranule: undefined, audible: 0, skip: header.preSkip };
        // ```
        let clock = Clock {
            previous_granule: None,
            audible: 0,
            skip: u32::from(header.pre_skip),
        };
        // What:
        //     `Ok(Self { ... })` builds the reader with:
        //     `header_bytes` from the page reader's byte count after headers,
        //     `first_expected` from `pages.expected.expect(...)` (the headers always end on a verified page),
        //     empty `partial` and `ready`, the zeroed seek measurements, absent optional fields,
        //     `play_through_drift: false` and `ended: false`.
        //     `Vec::new()` creates an empty growable vector and `VecDeque::new()` an empty deque.
        //     `None` is the absent optional value.
        // Why:
        //     The reader starts before audio with no packets queued and strict timestamp checks,
        //     and remembers where the headers ended for later relative byte arithmetic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {
        //   pages, header, partial: new Uint8Array(0), ready: [], clock,
        //   playThroughDrift: false, ended: false, headerBytes: pages.bytesRead,
        //   firstExpected: pages.expected!, audioStart: undefined, firstFrame: undefined,
        //   firstPageBytes: 0n, firstPageFrames: 0n, duration: undefined, verifiedEnd: undefined,
        // };
        // ```
        return Ok(Self {
            header_bytes: pages.bytes_read,
            first_expected: pages.expected.expect("headers ended on a verified page"),
            audio_start: None,
            first_frame: None,
            first_page_bytes: 0,
            first_page_frames: 0,
            duration: None,
            verified_end: None,
            pages,
            header,
            partial: Vec::new(),
            ready: VecDeque::new(),
            clock,
            play_through_drift: false,
            ended: false,
        });
    }

    /// What:
    ///     `for_playback` switches the reader into the playback drift policy and returns it,
    ///     consuming `self` so callers chain it onto a fresh reader.
    /// Why:
    ///     A packet inspector must see timestamp errors,
    ///     while the audio player can recover intact ordered packets when page timestamps drift;
    ///     the flag is set once at construction rather than changed during reading.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forPlayback(): OpusReader<R> { this.playThroughDrift = true; return this; }
    /// ```
    pub(crate) fn for_playback(mut self) -> Self {
        // What:
        //     `self.play_through_drift = true;` enables the playback-only timestamp drift tolerance.
        // Why:
        //     The player asks for this reader variant, while strict inspection keeps the default.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.playThroughDrift = true;
        // ```
        self.play_through_drift = true;
        // What:
        //     `return self;` hands the modified reader back to the caller.
        // Why:
        //     The method consumes and returns the reader so it can wrap an existing value in one expression.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this;
        // ```
        return self;
    }

    /// What:
    ///     `header` returns a read-only reference to the parsed fixed output layout,
    ///     input rate,
    ///     pre-skip and gain,
    ///     `&OpusHeader`.
    ///     `&self` borrows the reader read-only and `&OpusHeader` borrows the header without copying.
    /// Why:
    ///     The player configures its decoder from these values and checks the channel layout before decoding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// header(): OpusHeader { return this.header; }
    /// ```
    pub fn header(&self) -> &OpusHeader {
        // What:
        //     `return &self.header;` borrows the reader's header field and returns that reference.
        // Why:
        //     Callers only read the header; borrowing avoids copying it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.header;
        // ```
        return &self.header;
    }

    /// What:
    ///     `get_ref` borrows the underlying input read-only for cancellation or read-ahead inspection
    ///     without moving its cursor or the reader.
    /// Why:
    ///     The player may need to cancel a read or inspect how much input is available while keeping the reader alive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// getRef(): R { return this.pages.input; }
    /// ```
    pub fn get_ref(&self) -> &R {
        // What:
        //     `return &self.pages.input;` borrows the owned source inside `Pages` and returns that reference.
        // Why:
        //     Read-only access lets callers inspect the source without taking it out of the reader.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.pages.input;
        // ```
        return &self.pages.input;
    }

    /// What:
    ///     `into_inner` consumes the reader and returns the owned byte source at its current cursor,
    ///     which may be past buffered packets.
    /// Why:
    ///     The shared probe hands the source back to the player when a format declines or when reading ends.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// intoInner(): R { return this.pages.input; }
    /// ```
    pub fn into_inner(self) -> R {
        // What:
        //     `return self.pages.input;` moves the owned source field out of `Pages` and out of the reader.
        // Why:
        //     The caller takes back sole ownership of the input after the reader is no longer needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.pages.input;
        // ```
        return self.pages.input;
    }

    /// What:
    ///     `known_duration_frames` returns the audible 48 kHz frame count learned so far,
    ///     or `None` before either linear playback reaches the last page or the tail probe runs.
    ///     `Option<u64>` is explained on `audio_start`.
    /// Why:
    ///     A growing source can ask what is known without reading from or seeking the source,
    ///     and the player uses this estimate until an exact final page arrives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// knownDurationFrames(): bigint | undefined { return this.duration; }
    /// ```
    pub fn known_duration_frames(&self) -> Option<u64> {
        // What:
        //     `return self.duration;` copies the optional duration field out of the borrowed reader.
        // Why:
        //     `Option<u64>` is `Copy`, so the caller gets the current estimate without touching the source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.duration;
        // ```
        return self.duration;
    }

    /// What:
    ///     `bytes_read` returns the bytes consumed through the page reader since opening,
    ///     including headers,
    ///     buffered packets and partial reads.
    /// Why:
    ///     Tests and the player measure how far a seek or header parse moved through the source
    ///     without relying on the source's own position counter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bytesRead(): bigint { return this.pages.bytesRead; }
    /// ```
    pub fn bytes_read(&self) -> u64 {
        // What:
        //     `return self.pages.bytes_read;` copies the byte counter out of the borrowed page reader.
        // Why:
        //     Callers only need the current total, so a copy avoids exposing the mutable parser.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.pages.bytesRead;
        // ```
        return self.pages.bytes_read;
    }

    /// What:
    ///     `read_page` reads one page,
    ///     assembles its laces into complete packets,
    ///     stamps their timestamps with the page clock,
    ///     and updates the reader's first-page
    ///     and duration measurements.
    ///     Each lace shorter than 255 ends a packet,
    ///     including an explicit zero-length lace;
    ///     a full 255-byte lace leaves the packet unfinished for the next page.
    ///     A packet's bytes cannot exceed `MAX_AUDIO_PACKET_BYTES_PER_STREAM`,
    ///     the single-stream packet size recommended by RFC 7845 section 6,
    ///     even when it spans many pages.
    /// Why:
    ///     The packet that began on a previous page belongs to the page that ends it,
    ///     and every packet on the page shares one timestamp base,
    ///     so the whole page must be collected before the clock stamps the queue.
    ///     Updating measurements here keeps linear playback and the tail probe consistent.
    ///
    /// # Errors
    /// Returns `InvalidData` for a continuation mismatch,
    /// an oversized packet,
    /// a packet that ends inside the final page,
    /// or invalid frame packing,
    /// and propagates page,
    /// read and clock errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readPage(): void {
    ///   const page = this.pages.next();
    ///   if (page.laces.length !== 0 && page.continued === (this.partial.length === 0)) throw invalid("Ogg Opus packet continuation does not match its prefix");
    ///   let body = page.body;
    ///   const packets: Packet[] = [];
    ///   for (const lace of page.laces) {
    ///     if (this.partial.length + lace > MAX_AUDIO_PACKET_BYTES_PER_STREAM) throw invalid("Ogg Opus packet exceeds the single-stream size limit");
    ///     this.partial = concat(this.partial, body.subarray(0, lace)); body = body.subarray(lace);
    ///     if (lace !== 255) { packets.push(Packet.parse(take(this.partial))); }
    ///   }
    ///   if (page.last && this.partial.length !== 0) throw invalid("Final Ogg page ends inside an Opus packet");
    ///   this.clock.stamp(page, packets, this.playThroughDrift);
    ///   // set first page measurements and duration, then ready = packets and ended = page.last
    /// }
    /// ```
    fn read_page(&mut self) -> io::Result<()> {
        // What:
        //     `self.pages.next()?` reads and verifies the next page, or returns its error.
        // Why:
        //     A page with a bad checksum or sequence must never reach packet assembly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = this.pages.next();
        // ```
        let page = self.pages.next()?;
        // What:
        //     `!page.laces.is_empty() && page.continued == self.partial.is_empty()` checks that a page with
        //     segment data has its continuation flag exactly when an unfinished packet exists:
        //     first page has empty `partial` and must not be continued, later pages have nonempty `partial`
        //     and must be continued.
        // Why:
        //     A mismatch means the page boundary no longer matches the packet being assembled,
        //     so the packet bytes would be attributed to the wrong frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.laces.length !== 0 && page.continued === (this.partial.length === 0))
        //   throw invalid("Ogg Opus packet continuation does not match its prefix");
        // ```
        if !page.laces.is_empty() && page.continued == self.partial.is_empty() {
            return Err(invalid(
                "Ogg Opus packet continuation does not match its prefix",
            ));
        }
        // What:
        //     `let mut body = page.body.as_slice();` borrows the page payload as a slice that the loop advances;
        //     `let mut packets = VecDeque::with_capacity(page.laces.len());` creates the page's pending packet queue
        //     with room for at most one packet per lace.
        // Why:
        //     Each lace consumes its segment from the front of the borrowed body,
        //     and the queue collects the page's completed packets before the clock stamps them together.
        //     `as_slice` avoids copying the page body while splitting it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let body = page.body;
        // const packets: Packet[] = [];
        // ```
        let mut body = page.body.as_slice();
        let mut packets = VecDeque::with_capacity(page.laces.len());
        // What:
        //     `for &lace in &page.laces` visits each segment length in order by value.
        // Why:
        //     The segment table defines packet boundaries in the page body from front to back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const lace of page.laces) {
        // ```
        for &lace in &page.laces {
            // What:
            //     `let size = usize::from(lace);` widens the one-byte segment length for slice indexing.
            // Why:
            //     The segment is a byte range inside the body, and slice lengths use `usize`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const size = lace;
            // ```
            let size = usize::from(lace);
            // What:
            //     `self.partial.len() + size > MAX_AUDIO_PACKET_BYTES_PER_STREAM` checks the accumulated
            //     packet size before appending this segment.
            // Why:
            //     RFC 7845 section 6 recommends refusing an Ogg Opus audio packet larger than 61,440 octets
            //     to avoid allocating excessive memory for a crafted or padded packet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.partial.length + size > MAX_AUDIO_PACKET_BYTES_PER_STREAM) throw invalid("Ogg Opus packet exceeds the single-stream size limit");
            // ```
            if self.partial.len() + size > MAX_AUDIO_PACKET_BYTES_PER_STREAM {
                return Err(invalid(
                    "Ogg Opus packet exceeds the single-stream size limit",
                ));
            }
            // What:
            //     `body.split_at(size)` splits the borrowed body into the first `size` bytes and the rest;
            //     `let (segment, rest) = ...` destructures the pair, then `body = rest` advances the slice.
            //     `self.partial.extend_from_slice(segment)` copies the segment bytes onto the unfinished packet.
            //     The page reader already verified that the segment lengths sum to exactly the body length.
            // Why:
            //     Consuming the body segment by segment keeps the packet assembly linear in page bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const segment = body.subarray(0, size); body = body.subarray(size);
            // this.partial = concat(this.partial, segment);
            // ```
            let (segment, rest) = body.split_at(size);
            body = rest;
            self.partial.extend_from_slice(segment);
            // What:
            //     `if lace != u8::MAX` tests that this segment is shorter than 255 bytes, which ends the packet.
            // Why:
            //     A full 255-byte lace means the packet continues onto the next segment or page;
            //     a shorter lace (including zero) terminates it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (lace !== 255) {
            // ```
            if lace != u8::MAX {
                // What:
                //     `std::mem::take(&mut self.partial)` replaces the partial vector with an empty one and
                //     returns the old owned bytes, so the completed packet moves without a copy.
                //     `packets.push_back(Packet::parse(data)?)` validates and queues the packet at the back;
                //     `?` returns an invalid-packet error immediately.
                // Why:
                //     Moving the byte vector avoids copying a large packet,
                //     and parsing now rejects malformed frame packing before the page is stamped.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const data = takeBytes(this.partial); this.partial = new Uint8Array(0);
                // packets.push(Packet.parse(data));
                // ```
                let data = std::mem::take(&mut self.partial);
                packets.push_back(Packet::parse(data)?);
            }
        }
        // What:
        //     `if page.last && !self.partial.is_empty()` checks an end-of-stream page that leaves
        //     unfinished packet bytes after its last lace.
        // Why:
        //     The stream cannot end in the middle of a packet;
        //     accepting it would drop the packet's tail silently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.last && this.partial.length !== 0) throw invalid("Final Ogg page ends inside an Opus packet");
        // ```
        if page.last && !self.partial.is_empty() {
            return Err(invalid("Final Ogg page ends inside an Opus packet"));
        }
        // What:
        //     `self.clock.stamp(&page, &mut packets, self.play_through_drift)?` assigns each packet's
        //     start frame and trims from the page granule.
        //     `&page` borrows the page read-only, `&mut packets` lends the queue for stamping,
        //     and `?` returns any timestamp error before packets are exposed.
        // Why:
        //     A broken final timestamp must not leave earlier packets from the same page visible to the caller,
        //     so stamping happens before the queue becomes ready.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.clock.stamp(page, packets, this.playThroughDrift);
        // ```
        self.clock
            .stamp(&page, &mut packets, self.play_through_drift)?;
        // What:
        //     `if let Some(first) = packets.front()` runs only when the page completed at least one packet;
        //     `first` borrows the first packet in the queue.
        // Why:
        //     The first completed packet page establishes the stream's initial PCM position
        //     and the page cadence measurements used by seeking.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (packets.length > 0) {
        //   const first = packets[0];
        // ```
        if let Some(first) = packets.front() {
            // What:
            //     `if self.first_frame.is_none()` runs only for the first page that has a completed packet.
            // Why:
            //     Later pages must not overwrite the initial position or the first page's cadence measurements.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.firstFrame === undefined) {
            // ```
            if self.first_frame.is_none() {
                // What:
                //     `page::HEADER_BYTES + page.laces.len() + page.body.len()` measures the exact byte length
                //     of this page: fixed header, segment table and body.
                //     `size as u64` widens it to the frame-count types for the seek estimate,
                //     and `(page.granule as u64) - first.start_frame` is the page's decoded frame span
                //     from the first packet's absolute start.
                // Why:
                //     The first page's measured byte-per-frame ratio guides the weighted seek probe on regular files.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const size = HEADER_BYTES + page.laces.length + page.body.length;
                // this.firstPageBytes = BigInt(size);
                // this.firstPageFrames = BigInt(page.granule) - first.startFrame;
                // ```
                let size = page::HEADER_BYTES + page.laces.len() + page.body.len();
                self.first_page_bytes = size as u64;
                self.first_page_frames = (page.granule as u64) - first.start_frame;
            }
            // What:
            //     `let start = *self.first_frame.get_or_insert(first.start_frame);` inserts the first packet's
            //     start frame when the option is still empty and copies the stored value out.
            //     `*` dereferences the mutable reference returned by `get_or_insert`.
            // Why:
            //     The initial absolute PCM position is recorded once and reused for duration and elapsed time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const start = this.firstFrame ??= first.startFrame;
            // ```
            let start = *self.first_frame.get_or_insert(first.start_frame);
            // What:
            //     `if page.last` checks whether this final page supplies the stream's last packets;
            //     `self.duration = Some(self.clock.audible - start)` stores the audible frame total
            //     by subtracting the initial absolute position from the clock's absolute end.
            // Why:
            //     Reaching the end page in linear playback learns the exact duration
            //     without a separate tail probe.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (page.last) this.duration = this.clock.audible - start;
            // ```
            if page.last {
                self.duration = Some(self.clock.audible - start);
            }
        }
        // What:
        //     `self.ready = packets;` moves the stamped queue into the reader's ready field,
        //     replacing any previous page's queue, and `self.ended = page.last` records whether
        //     this page had the end-of-stream flag.
        // Why:
        //     The caller drains the queue one packet at a time;
        //     when the queue is empty, `ended` tells `next_packet` not to read another page after the final one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.ready = packets;
        // this.ended = page.last;
        // ```
        self.ready = packets;
        self.ended = page.last;
        // What:
        //     `Ok(())` is the success value carrying Rust's unit type `void`.
        // Why:
        //     The page's packets are now queued and stamped; the caller reads them from `ready`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `next_packet` returns the next complete packet in stream order,
    ///     including packets consumed entirely by pre-skip,
    ///     until the stream ends.
    ///     `Ok(Some(packet))` carries a packet,
    ///     `Ok(None)` marks a clean end after the final page,
    ///     and `Err` reports the terminal read or format failure.
    /// Why:
    ///     The decoder needs the full packet history to start the first audible frame,
    ///     so even fully discarded packets are returned with their trims.
    ///     Once drained,
    ///     a complete stream returns `None` without reading beyond its final page.
    ///
    /// # Errors
    /// A read error,
    /// truncated page,
    /// broken packet or inconsistent timestamp ends this reader.
    /// The failing call returns the error and later calls return `None`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextPacket(): Packet | undefined {
    ///   while (this.ready.length === 0 && !this.ended) {
    ///     this.ended = true;
    ///     this.readPage();
    ///   }
    ///   return this.ready.shift();
    /// }
    /// ```
    pub fn next_packet(&mut self) -> io::Result<Option<Packet>> {
        // What:
        //     `while self.ready.is_empty() && !self.ended` loops while no packet is queued and the stream
        //     has not ended; `self.ended = true; self.read_page()?;` marks the reader terminal before each
        //     read so a failing `read_page` leaves it ended, and propagates that error.
        // Why:
        //     A page can complete no packet (for example a page holding only a packet fragment),
        //     so the loop keeps reading pages until one yields a packet or the stream ends.
        //     Marking ended first guarantees a read error stays terminal and later calls return `None`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (this.ready.length === 0 && !this.ended) {
        //   this.ended = true;
        //   this.readPage();
        // }
        // ```
        while self.ready.is_empty() && !self.ended {
            // A successful read_page sets the actual end flag. Errors stay terminal.
            self.ended = true;
            self.read_page()?;
        }
        // What:
        //     `Ok(self.ready.pop_front())` removes the front packet if present and wraps the optional packet
        //     in the success variant of `io::Result`.
        // Why:
        //     Packets are delivered in page and stream order, and an empty ready queue after the end yields `None`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.ready.shift();
        // ```
        return Ok(self.ready.pop_front());
    }
}

/// What:
///     The `fixture_tests` module in `ogg_fixture_tests.rs` checks the reader against the player's own
///     Ogg Opus fixtures with an independent decoder comparison.
/// Why:
///     Unit tests live in sidecar files under the repository's `rust/tests-in-sidecars` rule,
///     and fixture checks stay separate from synthetic page tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './ogg_fixture_tests.ts';
/// ```
#[cfg(test)]
#[path = "ogg_fixture_tests.rs"]
mod fixture_tests;
/// What:
///     The `tests` module in `ogg_tests.rs` holds the reader's synthetic page and timing unit tests.
/// Why:
///     Tests stay out of the shipped module while the package rule requires them beside their code;
///     `#[cfg(test)]` compiles them only for test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './ogg_tests.ts';
/// ```
#[cfg(test)]
#[path = "ogg_tests.rs"]
mod tests;
