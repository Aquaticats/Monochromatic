// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Read the FLAC-in-Ogg mapping version 1.0.
//!     RFC 9639 section 10.1 defines the first packet (the 51-byte identification packet containing
//!     the mapping marker,
//!     version,
//!     header packet count,
//!     `fLaC` signature and STREAMINFO),
//!     the metadata header packets after it,
//!     and the audio packets.
//!     Each audio packet after the metadata contains one FLAC frame,
//!     and a page's granule is the total number of sample frames through its last completed packet
//!     (or `-1` when the page completes no packet).
//!     The Ogg page reader validates serials,
//!     sequence and CRC before packets reach this file.
//!     Adapted from FFmpeg n9.1 `libavformat/oggparseflac.c` (copyright 2005 Matthieu CASTET)
//!     and the mapping in RFC 9639 section 10.
//! Why:
//!     Both players open Ogg FLAC through the same page parser and native FLAC decoder they use
//!     for other transports,
//!     so this file only supplies the mapping's fixed header layout,
//!     metadata block parsing and frame-to-page positioning.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Packet = { bytes: Uint8Array; start: bigint; end: bigint };
//! function headers(pages: Pages, id: Page): [StreamInfo, Uint8Array] { /* fixed 51-byte mapping header */ }
//! class Playback<R> {
//!   probe(pages: Pages<R>, id: Page, origin: bigint, complete: boolean): Opened<R>;
//!   nextChunk(): Float32Array;
//! }
//! ```

/// What:
///     `crate::flac` is the sibling native FLAC module `flac.rs`.
///     `StreamInfo` holds the decoded stream parameters (sample rate,
///     channels,
///     bit depth,
///     total samples) read from STREAMINFO,
///     and `frame_header` parses and validates one FLAC frame header.
///     `crate::ogg::page` is the shared Ogg page module:
///     `Page`,
///     `Pages` and `invalid`.
///     `crate::ogg_vorbis::assemble` splits a verified Ogg page's laces into packet payloads,
///     and `crate::playback` holds `Opened` (the shared probe result) and `Track` (the player's track enum).
/// Why:
///     Ogg FLAC shares the native FLAC frame decoder and checksum checks with native FLAC,
///     and shares Ogg packet lacing and page validation with Vorbis and Opus.
///     The playback layer wraps the constructed `Playback` in a `Track::OggFlac` variant,
///     or returns the input as `Opened::Other` when the probe declines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StreamInfo, frameHeader } from './flac.ts';
/// import { Page, Pages, invalid } from './ogg_page.ts';
/// import { assemble } from './ogg_vorbis_packets.ts';
/// import { Opened, Track } from './playback.ts';
/// ```
use crate::{
    flac::{
        StreamInfo,
        frame_header,
    },
    ogg::page::{
        Page,
        Pages,
        invalid,
    },
    ogg_vorbis::assemble,
    playback::{
        Opened,
        Track,
    },
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`,
///     `ErrorKind` is the enum of broad error categories behind an I/O error,
///     `Read` and `Seek` are the traits for reading and moving a source cursor,
///     and `SeekFrom` names a starting position for a seek (`Start(offset)` here).
/// Why:
///     `Playback` supports any readable and seekable source,
///     reports damaged pages or frames through `io::Error`,
///     and treats `WouldBlock` from a held source specially by rewinding to the page start.
///     In TypeScript a source is any object with read/seek methods and errors are thrown `Error`s.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // input.seekStart(offset);
/// // if (error.kind === "WouldBlock") input.seekStart(nextByte);
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     The `seek` module in `ogg_flac_seek.rs` adds the tail verification and time-based seek methods to `Playback`.
///     `#[path = "..."]` points the module at a sidecar file instead of a folder.
/// Why:
///     Granule positioning and seeking are independent of the marker and packet parsing in this file,
///     so they live in their own sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './ogg_flac_seek.ts'; // adds inspectTail and seekSeconds to Playback
/// ```
#[path = "ogg_flac_seek.rs"]
mod seek;

/// What:
///     `MARKER: &[u8]` is the five-byte Ogg-FLAC mapping identifier `\x7fFLAC` from RFC 9639 section 10.1.
///     `&[u8]` borrows static bytes,
///     sibling of owned `Vec<u8>` and fixed `[u8; N]`;
///     the constant lives for the program,
///     so no allocation is needed.
/// Why:
///     The shared Ogg probe and File details identify the codec from the first packet's marker,
///     and native FLAC has a different,
///     lowercase `fLaC` signature.
///     The leading `\x7f` distinguishes the Ogg mapping from the native file signature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKER = new Uint8Array([0x7f, 0x46, 0x4c, 0x41, 0x43]); // "\x7fFLAC"
/// ```
pub(crate) const MARKER: &[u8] = b"\x7fFLAC";

/// What:
///     `headers` validates the Ogg-FLAC identification page and reads the metadata header packets,
///     returning the parsed `StreamInfo` and the first Vorbis comment metadata block as owned bytes,
///     or a four-byte empty Vorbis comment header when the stream has no comment block.
///     `pages` is the page reader positioned after the identification page,
///     and `id` is that already-verified first page.
/// Why:
///     File details and playback must accept the same metadata layouts,
///     so the shared dispatcher and File details call this one parser.
///     The mapping's first packet is the only packet on its page and contains a version,
///     a big-endian header packet count (zero means unknown),
///     the native FLAC marker,
///     a metadata block header for type 0 length 34,
///     and the complete 34-byte STREAMINFO block.
///     Subsequent header packets each contain one metadata block;
///     audio must start on a new page.
///
/// # Errors
/// Returns `InvalidData` when the identification packet layout,
/// metadata block sizes or types,
/// header packet count,
/// metadata granule or page boundary is wrong,
/// and propagates page and read errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function headers(pages: Pages, id: Page): [StreamInfo, Uint8Array] {
///   if (id.last || id.granule !== 0n || id.laces.length !== 1 || id.laces[0] !== 51 ||
///       !startsWith(id.body, MARKER) || id.body[5] !== 1 || id.body[6] !== 0 ||
///       !equal(id.body.subarray(9, 17), "fLaC\x00\x00\x00\x22"))
///     throw invalid("invalid Ogg FLAC identification packet");
///   const info = StreamInfo.read(id.body.subarray(17));
///   const count = readU16BE(id.body, 7);
///   let read = 0, partial = new Uint8Array(0), comment: Uint8Array | undefined;
///   while (true) {
///     const page = pages.next();
///     if (page.last || page.laces.length === 0) throw invalid("missing Ogg FLAC metadata");
///     const complete = assemble(page, partial);
///     if (page.granule !== 0n && !(complete.length === 0 && page.granule === -1n)) throw invalid("nonzero Ogg FLAC metadata granule");
///     for (const packet of complete) {
///       // check 4-byte metadata block header, count, comment block; return on last block at page end
///     }
///   }
/// }
/// ```
pub(crate) fn headers<R: Read>(
    pages: &mut Pages<R>,
    id: &Page,
) -> io::Result<(StreamInfo, Vec<u8>)> {
    // What:
    //     The condition validates the fixed 51-byte Ogg-FLAC identification packet from RFC 9639 section 10.1:
    //     `id.last` rejects an end flag on the first page;
    //     `id.granule != 0` requires header page granule zero;
    //     `id.laces != [51]` checks one 51-byte packet and exact body length;
    //     `!id.body.starts_with(MARKER)` checks the `\x7fFLAC` marker;
    //     `id.body[5..7] != [1, 0]` checks mapping version 1.0;
    //     `&id.body[9..17] != b"fLaC\x00\x00\x00\x22"` checks the `fLaC` signature plus
    //     the metadata block header for a non-last STREAMINFO block of length 0x22 (34).
    //     `&id.body[9..17]` borrows the byte range as a slice; `b"..."` is a static byte string.
    // Why:
    //     The first page must contain exactly this one identification packet before any metadata block,
    //     and checking all fixed fields first prevents misreading another mapping as FLAC.
    //     RFC 9639 section 10.1 fixes the first Ogg FLAC page at 79 bytes total (27 header + 1 segment byte + 51 body).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (id.last || id.granule !== 0n || id.laces.length !== 1 || id.laces[0] !== 51 ||
    //     !startsWith(id.body, MARKER) || id.body[5] !== 1 || id.body[6] !== 0 ||
    //     !equal(id.body.subarray(9, 17), [0x66, 0x4c, 0x61, 0x43, 0x00, 0x00, 0x00, 0x22]))
    //   throw invalid("invalid Ogg FLAC identification packet");
    // ```
    if id.last
        || id.granule != 0
        || id.laces != [51]
        || !id.body.starts_with(MARKER)
        || id.body[5..7] != [1, 0]
        || &id.body[9..17] != b"fLaC\x00\x00\x00\x22"
    {
        return Err(invalid("invalid Ogg FLAC identification packet"));
    }
    // What:
    //     `StreamInfo::read(&id.body[17..])?` parses the 34-byte STREAMINFO metadata block
    //     starting immediately after the 17-byte mapping header; the `&id.body[17..]` slice borrows
    //     those bytes read-only.
    // Why:
    //     STREAMINFO supplies the sample rate, channel count, bit depth and optional total sample count
    //     that both File details and the native FLAC decoder need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const info = StreamInfo.read(id.body.subarray(17));
    // ```
    let info = StreamInfo::read(&id.body[17..])?;
    // What:
    //     `u16::from_be_bytes([id.body[7], id.body[8]])` reads the two-byte big-endian
    //     number of header packets after the identification packet; `u16` is an unsigned 16-bit integer,
    //     sibling of `u8`, `u32` and `i32`, matching that two-byte mapping field.
    //     Per RFC 9639 section 10.1, the count excludes the first header packet and zero means unknown.
    // Why:
    //     The loop below uses the count to check that the metadata block marked last has the expected ordinal,
    //     while accepting an unknown count of zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = (id.body[7] << 8) | id.body[8];
    // ```
    let count = u16::from_be_bytes([id.body[7], id.body[8]]);
    // What:
    //     `let mut read = 0_u16;` counts metadata blocks read after the identification packet;
    //     `let mut partial = Vec::new();` holds unfinished packet bytes across metadata pages;
    //     `let mut comment: Option<Vec<u8>> = None;` stores the first Vorbis comment block once found;
    //     the head of an empty Vorbis comment block is four bytes, type 4 with a zero 24-bit length.
    //     `Vec<u8>` is a growable byte list, sibling of `&[u8]` and `[u8; N]`;
    //     each metadata packet arrives as an owned vector from `assemble`.
    //     `Option` is Rust's "value or nothing", sibling of `Result` which carries an error instead of absence.
    // Why:
    //     The metadata header packets can span pages and appear in any order after the first;
    //     File details reads the first Vorbis comment block when one is present,
    //     and a stream whose metadata has no comment block still plays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let read = 0;
    // let partial = new Uint8Array(0);
    // let comment: Uint8Array | undefined;
    // ```
    let mut read = 0_u16;
    let mut partial = Vec::new();
    let mut comment = None;
    // What:
    //     `loop { ... }` repeats reading metadata pages until the block with the last flag ends the metadata.
    // Why:
    //     The number of metadata pages is not known in advance and each packet can span pages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) {
    // ```
    loop {
        // What:
        //     `pages.next()?` reads and verifies the next page of metadata.
        // Why:
        //     All metadata pages must pass the shared checksum, serial and sequence checks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = pages.next();
        // ```
        let page = pages.next()?;
        // What:
        //     `page.last || page.laces.is_empty()` rejects a metadata page that ends the stream
        //     or carries no segment table (and so no packet bytes).
        // Why:
        //     RFC 9639 section 10.1 requires one or more header packets before audio;
        //     an end flag or an empty page here means metadata is missing or truncated.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.last || page.laces.length === 0) throw invalid("missing Ogg FLAC metadata");
        // ```
        if page.last || page.laces.is_empty() {
            return Err(invalid("missing Ogg FLAC metadata"));
        }
        // What:
        //     `assemble(&page, &mut partial)?` splits this page's laces into complete packet vectors,
        //     appending any unfinished bytes to `partial`; `&page` borrows the page read-only and
        //     `&mut partial` lends the unfinished buffer.
        //     `.into_iter()` turns the returned `Vec<Vec<u8>>` into an iterator that yields each packet by value.
        //     `complete.len()` then reports how many packets are left in that iterator without consuming it.
        // Why:
        //     One metadata page can hold several blocks, and a block can span pages;
        //     the iterator lets the loop consume complete packets and still query whether any remained
        //     for the page-end check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const complete = assemble(page, partial)[Symbol.iterator]();
        // ```
        let mut complete = assemble(&page, &mut partial)?.into_iter();
        // What:
        //     `if page.granule != 0 && !(complete.len() == 0 && page.granule == -1)` enforces
        //     RFC 9639 section 10.1's granule rule for metadata pages:
        //     a page that completes a packet must have granule zero, while a page holding only a fragment
        //     (no completed packets left in the iterator) may carry `-1`.
        // Why:
        //     A wrong granule means this page is not a metadata header page or its position was corrupted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.granule !== 0n && !(complete.length === 0 && page.granule === -1n))
        //   throw invalid("nonzero Ogg FLAC metadata granule");
        // ```
        if page.granule != 0 && !(complete.len() == 0 && page.granule == -1) {
            return Err(invalid("nonzero Ogg FLAC metadata granule"));
        }
        // What:
        //     `while let Some(packet) = complete.next()` consumes each complete metadata packet in order.
        // Why:
        //     Each packet is one metadata block whose header and payload must be checked in sequence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const packet of complete) {
        // ```
        while let Some(packet) = complete.next() {
            // What:
            //     `packet.first_chunk::<4>()` returns `Option<&[u8; 4]>` for the first four bytes,
            //     and `let Some(&[tag, a, b, c]) = ... else { return Err(...) }` copies them into four bytes:
            //     `tag` is the metadata block header byte whose low seven bits are the block type
            //     and high bit is the last-metadata flag, while `a`, `b`, `c` are the 24-bit big-endian length.
            //     `first_chunk::<4>` is a const-generic slice method that needs at least four bytes to succeed.
            // Why:
            //     Every FLAC metadata block begins with this four-byte header,
            //     and a shorter packet cannot describe a block at all.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (packet.length < 4) throw invalid("short FLAC metadata block");
            // const [tag, a, b, c] = packet;
            // ```
            let Some(&[tag, a, b, c]) = packet.first_chunk::<4>() else {
                return Err(invalid("short FLAC metadata block"));
            };
            // What:
            //     `u32::from_be_bytes([0, a, b, c]) as usize` builds the 24-bit block length by
            //     padding the high byte with zero and widening to `usize` for the packet-length comparison.
            // Why:
            //     The metadata block header stores a 24-bit big-endian length,
            //     and the packet must contain exactly the header plus that many bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const size = (a << 16) | (b << 8) | c;
            // ```
            let size = u32::from_be_bytes([0, a, b, c]) as usize;
            // What:
            //     `packet.len() != 4 + size` checks the block length matches the packet exactly;
            //     `matches!(tag & 127, 0 | 127)` masks off the last-flag bit and rejects type 0 (STREAMINFO,
            //     which is only allowed in the first packet) and type 127 (invalid).
            //     `matches!` is a macro that tests a pattern and yields a boolean.
            // Why:
            //     Every subsequent header packet contains one metadata block,
            //     and RFC 9639 section 10.1 forbids a second STREAMINFO block and an invalid type 127.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (packet.length !== 4 + size || (tag & 127) === 0 || (tag & 127) === 127)
            //   throw invalid("invalid FLAC metadata type or size");
            // ```
            if packet.len() != 4 + size || matches!(tag & 127, 0 | 127) {
                return Err(invalid("invalid FLAC metadata type or size"));
            }
            // What:
            //     `read.checked_add(1)` returns `None` when the count would overflow `u16`;
            //     `let Some(next_read) = ... else { return Err(...) }` returns the overflow error before assigning.
            // Why:
            //     The block count is a 16-bit field; a stream with more blocks than it can count
            //     contradicts its own header count arithmetic.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (read === 0xffff) throw invalid("Ogg FLAC header count overflow");
            // read++;
            // ```
            let Some(next_read) = read.checked_add(1) else {
                return Err(invalid("Ogg FLAC header count overflow"));
            };
            read = next_read;
            // What:
            //     `let last = tag & 128 != 0;` tests the high bit of the metadata block header,
            //     the "last metadata block" flag; `tag & 128` masks that single bit.
            // Why:
            //     The last flag ends the metadata section, and the declared header packet count must agree with it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const last = (tag & 128) !== 0;
            // ```
            let last = tag & 128 != 0;
            // What:
            //     `count != 0 && last != (read == count)` checks that when the header declares a nonzero count,
            //     every block before the last is not flagged last and the block numbered `count` is.
            // Why:
            //     RFC 9639 section 10.1 says the count excludes the identification packet and zero means unknown;
            //     a declared count that disagrees with the last flags means the metadata chain is damaged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (count !== 0 && last !== (read === count)) throw invalid("inconsistent Ogg FLAC header count");
            // ```
            if count != 0 && last != (read == count) {
                return Err(invalid("inconsistent Ogg FLAC header count"));
            }
            // What:
            //     `if comment.is_none() && tag & 127 == 4` stores the first metadata block whose type
            //     (the low seven bits) is 4, the Vorbis comment block, as `Some(packet)`.
            //     Other metadata block types are skipped and `packet` is dropped after its header checks.
            // Why:
            //     RFC 9639 section 10.1 says the first metadata packet SHOULD be a Vorbis comment block,
            //     not MUST, so a padding-only or picture-first metadata section still plays;
            //     a stream with no comment block returns an empty comment header from the last-block path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (comment === undefined && (tag & 127) === 4) comment = packet;
            // ```
            if comment.is_none() && tag & 127 == 4 {
                comment = Some(packet);
            }
            // What:
            //     `if last` runs for the metadata block flagged as the final one;
            //     `!partial.is_empty() || complete.len() != 0` rejects leftover packet bytes or another complete
            //     block on the same page, enforcing RFC 9639 section 10.1's rule that audio start on a new page.
            //     `match comment` takes the stored comment block, or builds a four-byte empty Vorbis
            //     comment block header (`type 4` with a zero 24-bit length) when no comment block was present.
            // Why:
            //     Returning as soon as the last metadata block finishes leaves the page reader positioned
            //     at the first audio page, provided no audio packet shared the metadata page,
            //     and File details can read an empty tag list even when the stream carried no comment block.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (last) {
            //   if (partial.length !== 0 || complete.hasNext()) throw invalid("Ogg FLAC audio must start on a new page");
            //   return [info, comment ?? new Uint8Array([4, 0, 0, 0])];
            // }
            // ```
            if last {
                if !partial.is_empty() || complete.len() != 0 {
                    return Err(invalid("Ogg FLAC audio must start on a new page"));
                }
                let comment_header = match comment {
                    // A present Vorbis comment block is returned unchanged.
                    Some(block) => block,
                    // No comment block leaves a four-byte empty Vorbis comment header.
                    None => {
                        let mut empty = Vec::new();
                        empty.extend_from_slice(b"\x04\x00\x00\x00");
                        empty
                    }
                };
                return Ok((info, comment_header));
            }
        }
    }
}
/// What:
///     `Packet` caches one complete Ogg FLAC frame and its sample range.
///     `bytes: Vec<u8>` owns the frame bytes,
///     `start: u64` is the frame's first sample index on the original timeline,
///     and `end: u64` is one past its last sample.
///     Frame bytes stay cached only for the current verified page.
/// Why:
///     Decoding needs the original compressed bytes and the sample bounds to know whether a
///     requested position falls inside this frame and how much to trim from its start.
///     `u64` holds sample positions of long recordings;
///     see `Packet::start_frame` in `ogg.rs` for siblings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Packet = { bytes: Uint8Array; start: bigint; end: bigint };
/// ```
struct Packet {
    /// What:
    ///     `bytes: Vec<u8>` owns this frame's complete FLAC frame bytes (header and body).
    /// Why:
    ///     The native FLAC frame decoder validates the frame header and checksum from these bytes.
    bytes: Vec<u8>,
    /// What:
    ///     `start: u64` is the first sample frame index of this frame.
    /// Why:
    ///     A seek target is compared with this to find the frame containing the requested sample.
    start: u64,
    /// What:
    ///     `end: u64` is the sample frame index just past this frame's last sample.
    /// Why:
    ///     The decoder trims `target - start` leading samples when the position falls inside this frame,
    ///     and `end` tells when this frame begins at or after the target.
    end: u64,
}

/// What:
///     `impl Packet` adds the named sample-end accessor used as a binary-search key.
/// Why:
///     `binary_search_by_key` needs a function path,
///     not a closure,
///     so the frame's exclusive sample end is exposed as a method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Packet type.
/// ```
impl Packet {
    /// What:
    ///     `sample_end` returns the sample frame index just past this frame's last sample.
    ///     `&self` borrows the cached packet read-only.
    /// Why:
    ///     A seek finds the first packet whose sample end is greater than the target;
    ///     passing this method path to `binary_search_by_key` keeps that search in the standard library
    ///     without a closure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sampleEnd(): bigint { return this.end; }
    /// ```
    fn sample_end(&self) -> u64 {
        // What:
        //     `return self.end;` copies the packet's exclusive sample end.
        // Why:
        //     The seek comparator needs only this sample bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.end;
        // ```
        return self.end;
    }
}

/// What:
///     `Playback<R>` is one positioned Ogg FLAC stream.
///     `pages` is the shared page reader,
///     `info` the parsed STREAMINFO parameters,
///     `start` the byte offset after the headers,
///     `expected` the serial and next sequence of the first audio page,
///     `target` the furthest requested sample frame,
///     `through` the sample count through the last decoded page,
///     `duration` the known sample total,
///     `file_end` the verified audio end when complete,
///     `next_byte` the byte after the last decoded page,
///     `first_page_bytes` and `first_page_frames` the measured first-page cadence for seeking,
///     `partial` unfinished packet bytes across pages,
///     `packets` the current page's cached frames,
///     `cursor` the next packet index,
///     `last` whether the end-of-stream page was decoded,
///     `largest` the largest frame size encountered,
///     and `pending` the primed first decoded block waiting for the first `next_chunk` call.
///     Whole and held inputs use the same packet decoder.
/// Why:
///     A held source learns pages only as it reads them while a complete source also knows its end;
///     one playback type carries both states so the player opens either through `Track::OggFlac`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Playback<R> {
///   pages: Pages<R>;
///   info: StreamInfo;
///   start: bigint;
///   expected: [number, number];
///   target = 0n;
///   through = 0n;
///   duration?: bigint;
///   fileEnd?: bigint;
///   nextByte: bigint;
///   firstPageBytes = 0n;
///   firstPageFrames = 0n;
///   partial = new Uint8Array(0);
///   packets: Packet[] = [];
///   cursor = 0;
///   last = false;
///   largest = 0n;
///   pending?: Float32Array;
/// }
/// ```
pub struct Playback<R> {
    /// What:
    ///     `pages: Pages<R>` owns the source and the expected stream identity and page sequence.
    /// Why:
    ///     Every audio page must pass the shared Ogg checksum and continuity checks.
    pages: Pages<R>,
    /// What:
    ///     `info: StreamInfo` holds the stream parameters parsed from STREAMINFO
    ///     (sample rate,
    ///     channel count,
    ///     bit depth,
    ///     total samples).
    /// Why:
    ///     The native FLAC decoder uses these to validate each frame and convert samples to `f32`.
    info: StreamInfo,
    /// What:
    ///     `start: u64` is the absolute byte offset of the first audio page after the headers.
    /// Why:
    ///     A seek with no anchor rewinds to this byte,
    ///     and the first page's byte count is measured from it.
    start: u64,
    /// What:
    ///     `expected: (u32, u32)` is the stream serial and next expected sequence number
    ///     immediately after the last header page.
    /// Why:
    ///     Rewinding to the first audio page must reinstall the header's expected page continuity.
    expected: (u32, u32),
    /// What:
    ///     `target: u64` is the furthest requested sample frame position (set by `seek_seconds`,
    ///     or zero before any seek),
    ///     in sample frames.
    /// Why:
    ///     `next_chunk` skips packets that end at or before the target and trims the frame containing it.
    target: u64,
    /// What:
    ///     `through: u64` is the total sample frames through the last decoded page,
    ///     which is also the start of the next page's packets.
    /// Why:
    ///     Page granules are checked against it,
    ///     and `seek_seconds` compares the target with it.
    through: u64,
    /// What:
    ///     `duration: Option<u64>` is the known total sample frames,
    ///     from a nonzero STREAMINFO count
    ///     or from a verified final page granule.
    /// Why:
    ///     The player reports duration in seconds and a seek at or past this position ends immediately.
    duration: Option<u64>,
    /// What:
    ///     `file_end: Option<u64>` is the byte just past the verified first stream end,
    ///     queried only for complete input.
    /// Why:
    ///     A held stream must not ask for its far end,
    ///     while a complete stream bounds its seek search here.
    file_end: Option<u64>,
    /// What:
    ///     `next_byte: u64` is the absolute byte offset just after the last decoded page.
    /// Why:
    ///     A held source rewinds to this byte after a partial read,
    ///     and seeking and tail probing start here.
    next_byte: u64,
    /// What:
    ///     `first_page_bytes: u64` is the measured byte length of the first audio page read.
    /// Why:
    ///     The seek probe uses it as the observed page cadence for its weighted read window.
    first_page_bytes: u64,
    /// What:
    ///     `first_page_frames: u64` is the sample frames covered by that first audio page.
    /// Why:
    ///     A seek target below this can be handled without probing beyond the first page,
    ///     and the probe uses it to walk the last page instead of a distant probe.
    first_page_frames: u64,
    /// What:
    ///     `partial: Vec<u8>` preserves unfinished packet bytes across page boundaries.
    /// Why:
    ///     RFC 9639 section 10.1 allows a FLAC frame packet to span Ogg pages;
    ///     `assemble` continues from these bytes when the next page arrives.
    partial: Vec<u8>,
    /// What:
    ///     `packets: Vec<Packet>` holds the complete frames of the currently decoded page;
    ///     `Vec<Packet>` is a growable list of owned frames,
    ///     sibling of a borrowed slice and fixed array.
    /// Why:
    ///     The page's frames are cached so repeated seeks or reads within it need no reposition or reparse.
    packets: Vec<Packet>,
    /// What:
    ///     `cursor: usize` is the index of the next packet to decode in `packets`;
    ///     `usize` matches slice indexing,
    ///     sibling of `u32` and `u64`.
    /// Why:
    ///     `next_chunk` advances one frame at a time through the cached page.
    cursor: usize,
    /// What:
    ///     `last: bool` records that the end-of-stream page has been decoded.
    /// Why:
    ///     Once true,
    ///     `next_chunk` returns an empty vec at the end of the cached packets instead of reading more.
    last: bool,
    /// What:
    ///     `largest: u64` is the largest complete frame's byte length seen so far.
    /// Why:
    ///     The player uses it to size read-ahead buffers.
    largest: u64,
    /// What:
    ///     `pending: Option<Vec<f32>>` holds the first decoded block produced while priming the probe.
    ///     `f32` is a 32-bit floating-point number,
    ///     sibling of `f64` and the integer types;
    ///     the playback contract passes interleaved `f32` samples,
    ///     and `f64` would double every buffer.
    /// Why:
    ///     The shared probe decodes the first block to verify the stream before handing ownership to the caller;
    ///     storing it here lets the first `next_chunk` return it without decoding it twice.
    pending: Option<Vec<f32>>,
}

/// What:
///     `probe` is the shared Ogg dispatcher's entry point for Ogg FLAC.
///     It parses the headers,
///     builds the playback state,
///     primes one decoded block to verify the stream,
///     and returns either a ready track or the original input through `Opened::Other`.
///     `pages` is the page reader after the already-verified first page `id`,
///     `origin` is the source's byte offset before the Ogg stream began,
///     and `complete` says whether the source can seek to its end for a complete-file check.
/// Why:
///     The dispatcher has already read the first page to identify the codec,
///     so this path reuses it,
///     and a header or priming failure must return the source at `origin`
///     so another reader or the caller can use it.
///
/// # Errors
/// Propagates device and seek errors;
/// a format failure is turned into `Opened::Other` by the shared recovery helper when the input can be restored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probe(pages: Pages, id: Page, origin: bigint, complete: boolean): Opened {
///   let info;
///   try { [info] = headers(pages, id); } catch (error) { return recover(pages.input, origin, error); }
///   const start = origin + pages.bytesRead;
///   const player = new Playback(pages, info, start, ...);
///   try { player.prime(complete); } catch (error) { return recover(player.pages.input, origin, error); }
///   return { kind: "Ready", track: { kind: "OggFlac", player } };
/// }
/// ```
pub(crate) fn probe<R: Read + Seek>(
    mut pages: Pages<R>,
    id: Page,
    origin: u64,
    complete: bool,
) -> io::Result<Opened<R>> {
    // What:
    //     `match headers(&mut pages, &id)` parses the mapping header and metadata;
    //     on error `crate::ogg_vorbis::recover(pages.input, origin, error)` restores a recoverable
    //     input to `origin` and returns `Opened::Other`, or propagates a device or cancellation error.
    // Why:
    //     A format refusal must hand the source back to the shared probe without consuming bytes,
    //     while a real I/O or cancellation error must reach the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let info;
    // try { info = headers(pages, id)[0]; } catch (error) { return recover(pages.input, origin, error); }
    // ```
    let info = match headers(&mut pages, &id) {
        // A valid mapping and metadata give the stream parameters needed by playback.
        Ok((info, _)) => info,
        // A format or read error goes through shared recovery before returning to the caller.
        Err(error) => return crate::ogg_vorbis::recover(pages.input, origin, error),
    };
    // What:
    //     `origin.checked_add(pages.bytes_read)` adds the stream's starting byte offset to the
    //     bytes consumed through the headers, returning the absolute audio start;
    //     the `let ... else` returns an `InvalidData` overflow error when the sum would pass `u64::MAX`.
    // Why:
    //     The source may be embedded at a nonzero offset, and every later byte position
    //     (`start`, `next_byte`, `file_end` and seek anchors) is absolute in the underlying source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = origin + pages.bytesRead;
    // ```
    let Some(start) = origin.checked_add(pages.bytes_read) else {
        return Err(invalid("Ogg FLAC position overflow"));
    };
    // What:
    //     `Box::new(Playback { ... })` allocates the playback state on the heap and wraps it in a smart pointer;
    //     `Box<T>` is Rust's owning heap pointer, sibling of `Rc<T>` (shared ownership) and `Arc<T>` (thread-safe shared ownership);
    //     it is chosen because `Track` must stay small while the playback state is large and moves between owners.
    //     The struct initializes `expected` from `pages.expected.expect(...)`, `duration` from a nonzero STREAMINFO total,
    //     zeroed counters, absent options and empty vectors/deque.
    // Why:
    //     `Track` is an enum containing several large decoder states; boxing this one keeps the enum small
    //     and avoids moving the whole state on every match.
    //     `expected` is always present after headers ended on a verified page.
    //     `(info.total != 0).then_some(info.total)` converts a nonzero declared total to `Some(total)`,
    //     and zero (unknown count) to `None`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const player = {
    //   pages, info, start, expected: pages.expected!,
    //   target: 0n, through: 0n, duration: info.total !== 0n ? info.total : undefined,
    //   fileEnd: undefined, nextByte: start, firstPageBytes: 0n, firstPageFrames: 0n,
    //   partial: new Uint8Array(0), packets: [], cursor: 0, last: false, largest: 0n, pending: undefined,
    // };
    // ```
    let mut player = Box::new(Playback {
        expected: pages.expected.expect("verified header stream"),
        start,
        pages,
        info,
        target: 0,
        through: 0,
        duration: (info.total != 0).then_some(info.total),
        file_end: None,
        next_byte: start,
        first_page_bytes: 0,
        first_page_frames: 0,
        partial: Vec::new(),
        packets: Vec::new(),
        cursor: 0,
        last: false,
        largest: 0,
        pending: None,
    });
    // What:
    //     `if let Err(error) = player.prime(complete)` runs only when priming a complete packet fails;
    //     inside, `crate::ogg_vorbis::recover(player.pages.input, origin, error)` returns the source
    //     in `Opened::Other` when recoverable or propagates a device error.
    // Why:
    //     The shared probe must not commit to this reader until one audio packet has been verified;
    //     a damaged first frame returns the input to the caller at its original offset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { player.prime(complete); } catch (error) { return recover(player.pages.input, origin, error); }
    // ```
    if let Err(error) = player.prime(complete) {
        return crate::ogg_vorbis::recover(player.pages.input, origin, error);
    }
    // What:
    //     `Ok(Opened::Ready(Box::new(Track::OggFlac(player))))` wraps the primed playback state
    //     in the player's shared track enum and ready variant.
    // Why:
    //     The caller receives one `Opened` value that either carries a playable track or the declined input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: "Ready", track: { kind: "OggFlac", player } };
    // ```
    return Ok(Opened::Ready(Box::new(Track::OggFlac(player))));
}
/// What:
///     `impl<R: Read + Seek> Playback<R>` adds priming,
///     page advancing,
///     parameter accessors
///     and frame decoding to the Ogg FLAC playback state.
/// Why:
///     Priming verifies the first audio packet,
///     `advance` walks pages on demand,
///     and `next_chunk` serves one decoded frame at a time with leading-sample trimming after seeks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on Playback<R extends ReadSeek>.
/// ```
impl<R: Read + Seek> Playback<R> {
    /// What:
    ///     `prime` decodes the first block through `next_chunk` to verify a complete FLAC frame,
    ///     stores it in `pending`,
    ///     records the first page's byte and frame cadence,
    ///     and on a complete source verifies the tail.
    ///     `complete` says whether the source can seek to its end.
    /// Why:
    ///     The shared probe takes ownership only after one real packet decodes;
    ///     recording the first page measurements before further pages are read keeps the seek estimator accurate.
    ///
    /// # Errors
    /// Returns `InvalidData` when the stream contains no audio or the first frame is invalid,
    /// and propagates page,
    /// seek and decoder errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prime(complete: boolean): void {
    ///   const first = this.nextChunk();
    ///   if (first.length === 0) throw invalid("Ogg FLAC contains no audio");
    ///   this.pending = first;
    ///   this.firstPageBytes = this.nextByte - this.start;
    ///   this.firstPageFrames = this.through;
    ///   if (complete) this.inspectTail();
    /// }
    /// ```
    fn prime(
        &mut self,
        complete: bool,
    ) -> io::Result<()> {
        // What:
        //     `let first = self.next_chunk()?;` decodes the first audio frame block
        //     (which advances to and caches the first audio page) or returns its error.
        // Why:
        //     Verifying one real block before the probe commits catches a bad first frame
        //     and warms the page cache for the first caller read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = this.nextChunk();
        // ```
        let first = self.next_chunk()?;
        // What:
        //     `if first.is_empty()` checks that the first decoded block contains no samples;
        //     an empty block means the stream had no audio frame to decode.
        // Why:
        //     A stream with headers but no audio cannot be opened as a playable track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (first.length === 0) throw invalid("Ogg FLAC contains no audio");
        // ```
        if first.is_empty() {
            return Err(invalid("Ogg FLAC contains no audio"));
        }
        // What:
        //     `self.pending = Some(first);` stores the decoded block in the optional pending slot;
        //     `self.first_page_bytes = self.next_byte - self.start` records the first page's byte count,
        //     and `self.first_page_frames = self.through` records its sample span.
        // Why:
        //     The first `next_chunk` call should return this block without decoding it again,
        //     and seeking uses the first page's cadence to choose its read window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pending = first;
        // this.firstPageBytes = this.nextByte - this.start;
        // this.firstPageFrames = this.through;
        // ```
        self.pending = Some(first);
        self.first_page_bytes = self.next_byte - self.start;
        self.first_page_frames = self.through;
        // What:
        //     `if complete` runs `self.inspect_tail()?` only for a source that can seek to its end.
        // Why:
        //     A held stream must not ask for its far end; a complete stream checks that its final granule
        //     agrees with STREAMINFO before opening.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (complete) this.inspectTail();
        // ```
        if complete {
            self.inspect_tail()?;
        }
        // What:
        //     `Ok(())` is the success value carrying Rust's unit type `void`.
        // Why:
        //     The probe now holds a verified first block and measurements for the player.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `advance` reads the next audio page,
    ///     assembles its complete FLAC frames,
    ///     checks each frame header,
    ///     sample bounds and page granule,
    ///     and replaces the cached packet list.
    ///     A `WouldBlock` error from a held source rewinds the input to `self.next_byte` before returning,
    ///     so a retry reads the page from its beginning instead of its middle.
    /// Why:
    ///     Page placement,
    ///     granule agreement and frame checks must all pass before a frame is decoded,
    ///     and a page's old packets stay cached only until its successor is validated.
    ///
    /// # Errors
    /// Returns `WouldBlock` or other read errors,
    /// `InvalidData` for overflow,
    /// duration or granule disagreement,
    /// invalid FLAC frame headers or bad packet framing,
    /// and propagates seek errors on rewind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// advance(): void {
    ///   const before = this.pages.bytesRead;
    ///   let page;
    ///   try { page = this.pages.next(); }
    ///   catch (error) { if (error.kind === "WouldBlock") this.pages.input.seekStart(this.nextByte); throw error; }
    ///   this.nextByte = checkedAdd(this.nextByte, this.pages.bytesRead - before);
    ///   const completed = assemble(page, this.partial);
    ///   this.packets = []; this.cursor = 0;
    ///   for (const bytes of completed) {
    ///     const frame = frameHeader(bytes, this.info.bitsPerSample);
    ///     const start = this.through; const end = checkedAdd(start, BigInt(frame.samples));
    ///     if (this.duration !== undefined && end > this.duration) throw invalid("Ogg FLAC frames exceed the stream duration");
    ///     this.largest = max(this.largest, BigInt(bytes.length));
    ///     this.packets.push({ bytes, start, end }); this.through = end;
    ///   }
    ///   // check page granule against through, handle last page and duration
    /// }
    /// ```
    fn advance(&mut self) -> io::Result<()> {
        // What:
        //     `let before = self.pages.bytes_read;` saves the page reader's byte counter before this page read,
        //     so the difference afterward is the exact page length even after earlier partial reads.
        // Why:
        //     `next_byte` must advance by exactly the bytes of the page just accepted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = this.pages.bytesRead;
        // ```
        let before = self.pages.bytes_read;
        // What:
        //     `match self.pages.next()` handles the next verified page or an error;
        //     in the error arm, `if error.kind() == ErrorKind::WouldBlock` checks the pause category
        //     used by held sources, and on that case `self.pages.input.seek(SeekFrom::Start(self.next_byte))?`
        //     moves the source back to the start of the partially read page before returning the error.
        // Why:
        //     A held source that paused mid-page must be retried from the page start,
        //     otherwise the next read would treat the page middle as a capture pattern.
        //     Other errors are returned without rewinding because they are terminal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let page;
        // try { page = this.pages.next(); } catch (error) {
        //   if (error.kind === "WouldBlock") this.pages.input.seekStart(this.nextByte);
        //   throw error;
        // }
        // ```
        let page = match self.pages.next() {
            // A valid page proceeds to packet assembly.
            Ok(value) => value,
            // A read failure checks for a held-source pause before returning.
            Err(error) => {
                if error.kind() == ErrorKind::WouldBlock {
                    self.pages.input.seek(SeekFrom::Start(self.next_byte))?;
                }
                return Err(error);
            }
        };
        // What:
        //     `let Some(next_byte) = self.next_byte.checked_add(self.pages.bytes_read - before) else { ... }`
        //     adds the accepted page's byte count to the current page end and promotes the sum to `next_byte`,
        //     returning an overflow error if it would exceed `u64::MAX`.
        // Why:
        //     `next_byte` bounds the next page, a held-source rewind and the tail probe's start;
        //     silently wrapping would point at the wrong bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nextByte = this.nextByte + (this.pages.bytesRead - before);
        // this.nextByte = nextByte;
        // ```
        let Some(next_byte) = self.next_byte.checked_add(self.pages.bytes_read - before) else {
            return Err(invalid("Ogg page position overflow"));
        };
        self.next_byte = next_byte;
        // What:
        //     `assemble(&page, &mut self.partial)?` splits the page's laces into complete packet byte vectors,
        //     continuing any unfinished packet from `partial`; `?` propagates framing errors.
        // Why:
        //     Each complete packet is one FLAC frame or frame fragment, and the page reader already verified
        //     that segment lengths sum to the body length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const completed = assemble(page, this.partial);
        // ```
        let completed = assemble(&page, &mut self.partial)?;
        // What:
        //     `self.packets.clear()` empties the previous page's cache and `self.cursor = 0` resets
        //     the index for the new page's packets.
        // Why:
        //     The old page's frames are no longer needed once its successor has passed page validation;
        //     frame offsets continue from `through`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.packets = [];
        // this.cursor = 0;
        // ```
        self.packets.clear();
        self.cursor = 0;
        // What:
        //     `for bytes in completed` takes ownership of each complete packet's byte vector in order.
        // Why:
        //     Each packet becomes one cached `Packet` or is rejected by its frame header check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const bytes of completed) {
        // ```
        for bytes in completed {
            // What:
            //     `frame_header(&bytes, self.info.bits_per_sample)?` validates the FLAC frame header from the
            //     borrowed bytes and returns its parsed fields; `?` propagates invalid-frame errors.
            //     `&bytes` borrows the vector read-only, and `self.info.bits_per_sample` is the stream's
            //     declared bit depth used to check the frame's coded sample width.
            // Why:
            //     The header states how many samples this frame contains and whether its checksum and
            //     layout agree with STREAMINFO, before the decoder produces samples.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const frame = frameHeader(bytes, this.info.bitsPerSample);
            // ```
            let frame = frame_header(&bytes, self.info.bits_per_sample)?;
            // What:
            //     `let start = self.through;` is the frame's first sample index, and
            //     `start.checked_add(u64::from(frame.samples))` computes its end, widening the frame's
            //     `u32` sample count to `u64`; overflow returns an `InvalidData` error.
            // Why:
            //     Sample positions accumulate across frames and pages, and `through` must stay exact
            //     for granule checking and seek trimming.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const start = this.through;
            // const end = checkedAdd(start, BigInt(frame.samples));
            // ```
            let start = self.through;
            let Some(end) = start.checked_add(u64::from(frame.samples)) else {
                return Err(invalid("Ogg FLAC sample overflow"));
            };
            // What:
            //     `if let Some(length) = self.duration` checks a nonzero STREAMINFO total when known,
            //     and `end > length` rejects a frame that would pass the declared stream length.
            // Why:
            //     STREAMINFO's total sample count is an upper bound for the stream;
            //     frames beyond it mean the header's two counts disagree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.duration !== undefined && end > this.duration) throw invalid("Ogg FLAC frames exceed the stream duration");
            // ```
            if let Some(length) = self.duration
                && end > length
            {
                return Err(invalid("Ogg FLAC frames exceed the stream duration"));
            }
            // What:
            //     `self.largest = self.largest.max(bytes.len() as u64)` records the largest frame byte length,
            //     widening the vector length to the counter type; `self.packets.push(Packet { bytes, start, end })`
            //     moves the bytes into a new cached packet, and `self.through = end` advances the sample count.
            // Why:
            //     The player sizes read-ahead from the largest frame, and the cached packet's bounds are
            //     its original sample range.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.largest = max(this.largest, BigInt(bytes.length));
            // this.packets.push({ bytes, start, end });
            // this.through = end;
            // ```
            self.largest = self.largest.max(bytes.len() as u64);
            self.packets.push(Packet {
                bytes,
                start,
                end,
            });
            self.through = end;
        }
        // What:
        //     The block validates the page's granule position against the audio:
        //     `self.packets.is_empty() && !page.last` selects a non-final page that completed no packet
        //     (only a packet fragment arrived), where `page.granule != -1` is an error;
        //     otherwise `u64::try_from(page.granule).ok() != Some(self.through)` requires the page's
        //     granule to equal the sample count through its last completed packet.
        // Why:
        //     RFC 9639 section 10.1 says a page with no packet end must use the `-1` sentinel,
        //     and an audio page's granule is the sample number of its last completed packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.packets.length === 0 && !page.last) {
        //   if (page.granule !== -1n) throw invalid("Ogg FLAC fragment has a granule");
        // } else if (page.granule < 0n || BigInt(page.granule) !== this.through) {
        //   throw invalid("Ogg FLAC granule disagrees with the audio packets");
        // }
        // ```
        if self.packets.is_empty() && !page.last {
            if page.granule != -1 {
                return Err(invalid("Ogg FLAC fragment has a granule"));
            }
        } else if u64::try_from(page.granule).ok() != Some(self.through) {
            return Err(invalid("Ogg FLAC granule disagrees with the audio packets"));
        }
        // What:
        //     `if page.last` handles the end-of-stream page: when a duration was already known,
        //     `if let Some(end) = self.duration` checks `end != self.through` and errors;
        //     then `self.duration = Some(self.through)` stores the observed total and `self.last = true`
        //     marks end-of-stream.
        // Why:
        //     The final page must agree with any declared total, and after it `next_chunk` stops.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.last) {
        //   if (this.duration !== undefined && this.duration !== this.through) throw invalid("Ogg FLAC duration mismatch");
        //   this.duration = this.through;
        //   this.last = true;
        // }
        // ```
        if page.last {
            if let Some(end) = self.duration
                && end != self.through
            {
                return Err(invalid("Ogg FLAC duration mismatch"));
            }
            self.duration = Some(self.through);
            self.last = true;
        }
        // What:
        //     `Ok(())` is the success value carrying Rust's unit type `void`.
        // Why:
        //     The page's frames are cached and validated, ready for `next_chunk` to decode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `rate` returns the original output sample rate from STREAMINFO.
    /// Why:
    ///     The player reports the track's sample rate and computes durations from it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate(): number { return this.info.sampleRate; }
    /// ```
    pub fn rate(&self) -> u32 {
        // What:
        //     `return self.info.sample_rate;` copies the stream's `u32` sample rate.
        // Why:
        //     The caller reads the rate without exposing the decoder's internal stream info.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.info.sampleRate;
        // ```
        return self.info.sample_rate;
    }
    /// What:
    ///     `channels` returns the number of interleaved channels from STREAMINFO.
    /// Why:
    ///     `next_chunk` returns interleaved samples,
    ///     so the player needs the channel count to group them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { return this.info.channels; }
    /// ```
    pub fn channels(&self) -> u16 {
        // What:
        //     `return self.info.channels;` copies the stream's `u16` channel count.
        // Why:
        //     The player needs the value without borrowing the whole stream info.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.info.channels;
        // ```
        return self.info.channels;
    }
    /// What:
    ///     `duration_secs` returns the known duration in seconds as a double-precision float,
    ///     using the original sample count when present or the final page granule otherwise,
    ///     and zero when neither is known yet.
    ///     `f64` is the double-precision floating-point type used for fractional seconds.
    /// Why:
    ///     The player displays and seeks by seconds,
    ///     and division by the stream's sample rate produces a fractional duration.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSecs(): number { return Number(this.duration ?? 0n) / this.rate(); }
    /// ```
    pub fn duration_secs(&self) -> f64 {
        // What:
        //     `self.duration.unwrap_or_default() as f64 / f64::from(self.rate())` takes the duration
        //     or zero when absent, widens it to `f64`, and divides by the sample rate widened from `u32`.
        //     `unwrap_or_default()` on `Option<u64>` returns the stored value or `0`.
        // Why:
        //     `f64` division gives fractional seconds for any duration and sample rate,
        //     and an unknown duration reports zero until the tail is available.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Number(this.duration ?? 0n) / this.rate();
        // ```
        return self.duration.unwrap_or_default() as f64 / f64::from(self.rate());
    }
    /// What:
    ///     `largest_packet_bytes` returns the largest complete packet byte length encountered so far.
    /// Why:
    ///     The player sizes read-ahead buffers from this observed maximum.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// largestPacketBytes(): bigint { return this.largest; }
    /// ```
    pub fn largest_packet_bytes(&self) -> u64 {
        // What:
        //     `return self.largest;` copies the stored maximum byte count.
        // Why:
        //     The caller only reads the measurement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.largest;
        // ```
        return self.largest;
    }

    /// What:
    ///     `next_chunk` decodes one complete FLAC frame into interleaved `f32` samples,
    ///     returning an empty vector after the end of the stream.
    ///     A seek position inside the frame trims its leading samples (`target - packet.start`),
    ///     and frames that end at or before the target are skipped without decoding.
    ///     The primed first block is returned from `pending` before any cached page packet.
    /// Why:
    ///     The player asks for one frame block at a time and keeps the frame's own window,
    ///     so trimming leading samples reaches any sample position inside a FLAC block.
    ///     Pages are read only on demand,
    ///     which lets a held source grow while playing.
    ///
    /// # Errors
    /// Reports storage failures,
    /// corrupt Ogg pages and invalid FLAC frames.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): Float32Array {
    ///   if (this.pending !== undefined) { const first = this.pending; this.pending = undefined; return first; }
    ///   while (true) {
    ///     const packet = this.packets[this.cursor];
    ///     if (packet !== undefined) {
    ///       this.cursor++;
    ///       if (this.target >= packet.end) continue;
    ///       return this.info.decodePacket(packet.bytes, max(0n, this.target - packet.start), 0);
    ///     }
    ///     if (this.last) return new Float32Array(0);
    ///     if (this.duration !== undefined && this.target >= this.duration) return new Float32Array(0);
    ///     this.advance();
    ///   }
    /// }
    /// ```
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        // What:
        //     `if let Some(first) = self.pending.take()` takes the primed first block out of the optional slot
        //     and runs when it was present; `return Ok(first);` returns it as the success value.
        //     `take()` leaves `None` behind so the block is returned only once.
        // Why:
        //     Priming already decoded that block to verify the stream,
        //     so the caller's first read must receive it without a second decode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pending !== undefined) { const first = this.pending; this.pending = undefined; return first; }
        // ```
        if let Some(first) = self.pending.take() {
            return Ok(first);
        }
        // What:
        //     `loop { ... }` repeats until a return; each pass serves a cached packet or reads the next page.
        // Why:
        //     A page can have no complete packet or several frames before the target,
        //     and the loop keeps advancing until one frame is returned or the stream ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) {
        // ```
        loop {
            // What:
            //     `self.packets.get(self.cursor)` borrows the cached packet at the current index as an `Option`,
            //     and `if let Some(packet) = ...` runs only when a packet remains on the current page.
            // Why:
            //     Cached packets are served first; the page is read only after they are exhausted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const packet = this.packets[this.cursor];
            // if (packet !== undefined) {
            // ```
            if let Some(packet) = self.packets.get(self.cursor) {
                // What:
                //     `self.cursor += 1;` advances to the next cached packet before the early-skip check.
                //     `if self.target >= packet.end { continue; }` skips a frame that ends at or before
                //     the target, and otherwise returns `self.info.decode_packet(...)`.
                //     `&packet.bytes` borrows the cached frame bytes, `self.target.saturating_sub(packet.start)`
                //     computes the leading samples to trim without underflow, and `0` is the trailing trim.
                // Why:
                //     The decoder returns the whole frame, and trimming its leading samples lands exactly
                //     on the requested sample position inside it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.cursor++;
                // if (this.target >= packet.end) continue;
                // return this.info.decodePacket(packet.bytes, max(0n, this.target - packet.start), 0);
                // ```
                self.cursor += 1;
                if self.target >= packet.end {
                    continue;
                }
                return self.info.decode_packet(
                    &packet.bytes,
                    self.target.saturating_sub(packet.start),
                    0,
                );
            }
            // What:
            //     `if self.last` checks that the final page's packets are all served;
            //     `return Ok(Vec::new())` returns an empty sample vector as clean end-of-stream.
            // Why:
            //     The player recognizes an empty chunk as the track's end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.last) return new Float32Array(0);
            // ```
            if self.last {
                return Ok(Vec::new());
            }
            // What:
            //     `if let Some(end) = self.duration` checks a known total, and `if self.target >= end`
            //     returns an empty vector when a seek target is at or past the end.
            // Why:
            //     A seek beyond the track should report end-of-stream immediately rather than read to EOF.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.duration !== undefined && this.target >= this.duration) return new Float32Array(0);
            // ```
            if let Some(end) = self.duration
                && self.target >= end
            {
                return Ok(Vec::new());
            }
            // What:
            //     `self.advance()?` reads and validates the next audio page into the packet cache,
            //     propagating any page or frame error.
            // Why:
            //     Once the current page's packets are exhausted, playback must continue with the next page.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.advance();
            // ```
            self.advance()?;
        }
    }
}

/// What:
///     The `tests` module in `ogg_flac_tests.rs` holds the Ogg FLAC mapping and playback controls.
/// Why:
///     Tests stay in a sidecar file under the repository's `rust/tests-in-sidecars` rule,
///     and `#[cfg(test)]` compiles them only for test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './ogg_flac_tests.ts';
/// ```
#[cfg(test)]
#[path = "ogg_flac_tests.rs"]
mod tests;
