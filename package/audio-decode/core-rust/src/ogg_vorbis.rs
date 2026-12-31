// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Ogg Vorbis playback over a byte source supplied by the host.
//!     The Ogg probe reads the first page once,
//!     then dispatches Opus,
//!     Vorbis or FLAC.
//!     The shared Ogg page reader owns checksum and sequence validation.
//!     This reader implements Vorbis I appendix A.2 packet timing and seeks by replaying one complete predecessor,
//!     without a file-wide packet index.
//! Why:
//!     Both players open a file by its signature and expect one primed track over the same caller-owned byte source,
//!     so Ogg identification is shared and Vorbis keeps only the overlap history it needs to play and seek.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Playback<R extends ReadSeek> {
//!   nextChunk(): Float32Array;
//!   seekSeconds(seconds: number): void;
//! }
//! export function probe<R extends ReadSeek>(input: R, tailAvailable: boolean): Opened<R>;
//! ```

/// What:
///     The `audio` submodule in `src/ogg_vorbis_audio.rs` places pages of Vorbis packets on the audible timeline.
/// Why:
///     The page clock and trimming logic are kept beside the packet queue
///     so this file stays focused on opening,
///     dispatch and the public playback methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './ogg_vorbis_audio.ts';
/// ```
#[path = "ogg_vorbis_audio.rs"]
mod audio;
/// What:
///     The `packets` submodule in `src/ogg_vorbis_packets.rs`
///     assembles Ogg pages into Vorbis packets and reads the three stream headers.
/// Why:
///     Packet lacing and header layout are shared with the Ogg FLAC reader,
///     and keeping them in a sibling lets the seek helper use the same assembler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as packets from './ogg_vorbis_packets.ts';
/// ```
#[path = "ogg_vorbis_packets.rs"]
mod packets;
/// What:
///     Re-export `assemble` from `packets` for the Ogg FLAC reader.
///     `assemble` splits one verified page into complete packets using the same
///     laces and continuation rules every Ogg audio format follows.
/// Why:
///     Ogg FLAC uses the same packet laces and continuation constraints as Vorbis,
///     and the reader in `src/ogg_flac.rs` borrows this exact checker rather than copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { assemble } from './ogg_vorbis_packets.ts';
/// ```
pub(crate) use packets::assemble;
/// What:
///     The `seek` submodule in `src/ogg_vorbis_seek.rs`
///     locates a restart page and primes the decoder with the preceding packet.
/// Why:
///     Seeking shares the packet queue and decoder with playback,
///     and keeping it separate makes the restart invariant easy to review.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './ogg_vorbis_seek.ts';
/// ```
#[path = "ogg_vorbis_seek.rs"]
mod seek;

/// What:
///     `crate::ogg` is the Ogg Opus reader in `src/ogg.rs`.
///     `OpusReader::from_identification` continues an Opus stream from the first page,
///     and `page::Pages` owns the byte source and checks page continuity.
///     `page::invalid` builds an `InvalidData` error from a fixed message.
/// Why:
///     The first Ogg page distinguishes Opus from Vorbis and FLAC,
///     so the probe hands an Opus page to the Opus reader and uses the shared page reader for Vorbis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpusReader } from './ogg.ts';
/// import { Pages, invalid } from './ogg_page.ts';
/// ```
use crate::ogg::{
    OpusReader,
    page::{
        Pages,
        invalid,
    },
};
/// What:
///     `crate::opus_playback` is the shared Opus playback path in `src/opus_playback.rs`.
///     `Probe` opens a verified Opus reader into either a primed playback or the original source.
/// Why:
///     An Ogg stream whose first page begins with `OpusHead` is handed to the same
///     Opus playback code that plays Ogg and Matroska Opus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Probe } from './opus_playback.ts';
/// ```
use crate::opus_playback::Probe;
/// What:
///     `crate::playback` is the format dispatcher in `src/playback.rs`.
///     `Opened` is the result of opening a file:
///     `Ready` holds a boxed playable `Track`,
///     or `Other` returns the original source for another format.
///     `Track::OggVorbis` wraps this file's boxed `Playback`.
/// Why:
///     The dispatcher exposes one `Opened` result to the players regardless of codec.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Opened, Track } from './playback.ts';
/// ```
use crate::playback::{
    Opened,
    Track,
};
/// What:
///     `crate::vorbis` is the Vorbis packet decoder in `src/vorbis.rs`.
///     `Decoder` owns the synthesis state and speaker reordering for both Ogg and Matroska.
/// Why:
///     Playback needs the decoder's rate,
///     channel layout,
///     block size and sample output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Decoder } from './vorbis.ts';
/// ```
use crate::vorbis::Decoder;
/// What:
///     `std::io` is Rust's standard input and output module,
///     used as `io::Result` and `io::Error`.
///     `ErrorKind` names broad error categories on an `io::Error`,
///     `Read` and `Seek` are the standard byte-source and cursor traits,
///     and `SeekFrom` names an absolute or relative seek target.
/// Why:
///     The probe must distinguish a malformed or unsupported file from a device or cancellation error,
///     and playback reads and seeks through one generic source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a thrown Error with a `kind` property,
/// // and a source with read and seek methods.
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `Packet` is one verified audio packet with its place on the audible timeline.
///     The packet clock is distinct from the decoder's internal window schedule,
///     so this record stores only the audible interval of each packet and the initial frames to drop.
///     `bytes` owns the compressed packet,
///     `block` is its transform window size in frames,
///     `start` is the first audible frame relative to the track origin,
///     `frames` is how many frames survive trims,
///     and `skip` is how many decoded frames at the front to drop.
/// Why:
///     Playback queues a page's packets,
///     applies seek requests to their starts and returns only the samples a listener should hear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Packet = {
///   bytes: Uint8Array;
///   block: number;
///   start: bigint;
///   frames: number;
///   skip: number;
/// };
/// ```
struct Packet {
    /// What:
    ///     `bytes: Vec<u8>` is the owned compressed packet bytes from the Ogg page,
    ///     after its lacing has been removed.
    ///     `Vec<u8>` is a growable heap byte list;
    ///     its siblings `&[u8]` and `[u8; N]` borrow or fix the length,
    ///     while the packet must own its copy past the page.
    /// Why:
    ///     The decoder receives these bytes when playback reaches this packet,
    ///     possibly after the page that carried them has been dropped.
    bytes: Vec<u8>,
    /// What:
    ///     `block: u32` is the packet's transform window size in frames,
    ///     read from the packet's mode bits before decoding.
    ///     `u32` holds window sizes up to 8192 and frame counts in the packet clock;
    ///     its siblings `u64`,
    ///     `usize` and `i32` are wider,
    ///     platform-sized or signed.
    /// Why:
    ///     The next packet's frame count is `(previous_block + current_block) / 4`,
    ///     and the seek predecessor keeps this value before its samples are decoded.
    block: u32,
    /// What:
    ///     `start: u64` is the packet's first audible frame number relative to the track origin.
    ///     `u64` holds long track positions without the 32-bit wrap;
    ///     `u32` would overflow after about 25 hours at 48 kHz and `usize` varies by machine.
    /// Why:
    ///     A seek target is compared with `start` and `start + frames` to pick the
    ///     packet containing the requested frame.
    start: u64,
    /// What:
    ///     `frames: u32` is the number of audible frames this packet contributes
    ///     after any leading skip and final padding.
    ///     `u32` matches Vorbis block sizes and per-packet frame counts;
    ///     its siblings `u64`,
    ///     `i64` and `usize` are wider,
    ///     signed or platform-sized.
    /// Why:
    ///     The trimming loop decides how much of each decoded packet to keep and
    ///     reports this count to the audible loop.
    frames: u32,
    /// What:
    ///     `skip: u32` is the number of decoded frames at the start of this packet
    ///     that belong to the cropped first overlap and must not be heard.
    ///     `u32` matches the decoder's per-packet frame count;
    ///     its siblings `u64`,
    ///     `i64` and `usize` are wider,
    ///     signed or platform-sized.
    /// Why:
    ///     The audible loop multiplies `skip` and the seek offset by the channel count
    ///     to find the first sample of the returned chunk.
    skip: u32,
}

/// What:
///     The `impl Packet` block holds what a packet can answer about itself.
/// Why:
///     The seek compares packets by where they end,
///     and a method with a name can be handed to a library search as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Packet
/// ```
impl Packet {
    /// What:
    ///     `end` returns the number of the first audible frame after this packet.
    ///     `&self` lends the packet for reading only,
    ///     and `u64::from(self.frames)` widens the `u32` count so that it can be added to the `u64` position.
    /// Why:
    ///     A frame belongs to the first packet that ends after it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// end(): bigint { return this.start + BigInt(this.frames); }
    /// ```
    fn end(&self) -> u64 {
        return self.start + u64::from(self.frames);
    }
}

/// What:
///     `Playback<R>` is one primed Vorbis track over a caller-owned byte source `R`.
///     It keeps the shared Ogg page reader,
///     the decoder,
///     packet timing and enough history to restart a nearby seek without re-fetching the entire file.
///     `R` is the generic source type and is bounded by `Read + Seek` on its methods.
/// Why:
///     The players call `next_chunk` and `seek_seconds` on one boxed value,
///     while a held source learns its duration only after its last page arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Playback<R extends ReadSeek> {
///   pages: Pages<R>;
///   decoder: Decoder;
///   packets: Packet[];
///   pending?: Float32Array;
///   duration?: bigint;
/// }
/// ```
pub struct Playback<R> {
    /// What:
    ///     `pages: Pages<R>` owns the byte source,
    ///     its running byte count and the expected next page serial and sequence.
    ///     `Pages` is the shared page reader from `src/ogg_page.rs`;
    ///     its generic `R` is the same source type as this playback.
    /// Why:
    ///     Every page read must validate the stream serial and sequence continuity,
    ///     and the byte count tells this reader where audio began.
    pages: Pages<R>,
    /// What:
    ///     `decoder: Decoder` owns the Vorbis setup tables,
    ///     synthesis overlap state
    ///     and the speaker-order conversion.
    /// Why:
    ///     Packet timing uses its block sizes,
    ///     and sampling needs its decoded output.
    decoder: Decoder,
    /// What:
    ///     `audio_start: u64` is the absolute source byte offset where the first
    ///     Ogg audio page begins after the three headers.
    ///     `u64` matches file positions on large files;
    ///     `u32` truncates past 4 GiB.
    /// Why:
    ///     A seek that falls back to the first audio page moves the source here.
    audio_start: u64,
    /// What:
    ///     `first_expected: (u32, u32)` is the page serial and next sequence number
    ///     expected right after the header pages.
    ///     A tuple is a fixed pair of unsigned 32-bit integers matching the Ogg page header fields.
    /// Why:
    ///     Rewinding to the first audio page restores both expected continuity fields.
    first_expected: (u32, u32),
    /// What:
    ///     `first_page_bytes: u64` is the physical byte length of the first audible Ogg page,
    ///     used as a seek cadence hint.
    ///     `u64` matches source positions;
    ///     `u32` truncates a long page or file offset.
    /// Why:
    ///     The page bisection estimates a byte offset from the first page's byte length.
    first_page_bytes: u64,
    /// What:
    ///     `first_page_frames: u64` is the number of audible frames on the first audio page,
    ///     used as a seek cadence hint.
    ///     `u64` matches frame positions;
    ///     `u32` would overflow longer pages.
    /// Why:
    ///     The page bisection estimates how many frames one page carries.
    first_page_frames: u64,
    /// What:
    ///     `file_end: Option<u64>` is the verified byte offset where the first Ogg stream ends,
    ///     or absent until the tail is inspected.
    ///     `Option<T>` is Rust's `T | undefined`,
    ///     with `Some` and `None` variants;
    ///     its sibling `Result<T, E>` carries a value or an error.
    ///     `u64` matches source positions and is wider than `u32`.
    /// Why:
    ///     Seeking bounds its byte search at this offset so a joined second recording
    ///     is never read as part of the song.
    file_end: Option<u64>,
    /// What:
    ///     `duration: Option<u64>` is the relative audible frame count when known,
    ///     or absent while a held source has not yet delivered its final page.
    ///     `u64` matches frame positions and is wider than `u32`.
    /// Why:
    ///     `duration_secs` needs the frame count,
    ///     and a seek at or past it returns EOF.
    duration: Option<u64>,
    /// What:
    ///     `origin: Option<u64>` is the absolute granule frame where the track's audible time begins when known;
    ///     the first packet sets it,
    ///     and a restart at the first page clears it for recomputation.
    ///     `u64` holds an Ogg granule position;
    ///     `i64` is the signed Ogg storage type
    ///     and `u32` is too narrow.
    /// Why:
    ///     Subtracting this origin turns absolute page granules into track-relative frames.
    origin: Option<u64>,
    /// What:
    ///     `largest: u64` is the largest compressed audio packet byte count seen so far.
    ///     `u64` is the player's read-ahead size type;
    ///     `u32` could not count a large packet
    ///     and `usize` varies by platform.
    /// Why:
    ///     The players size their read-ahead margin from this observed maximum.
    largest: u64,
    /// What:
    ///     `next_byte: u64` is the absolute source offset of the next page to read.
    ///     `u64` matches file positions and is wider than `u32`.
    /// Why:
    ///     A partial read restores the source to this offset,
    ///     and the packet clock advances it by each verified page's byte length.
    next_byte: u64,
    /// What:
    ///     `partial: Vec<u8>` carries bytes of an unfinished Ogg packet across pages.
    ///     `Vec<u8>` is a growable owned byte list (siblings `&[u8]` and `[u8; N]`)
    ///     because a packet may span any number of pages up to the packet limit.
    /// Why:
    ///     Page assembly needs the prefix bytes until a terminating lace completes the packet.
    partial: Vec<u8>,
    /// What:
    ///     `prior: Option<Packet>` is the complete predecessor packet kept for a restart at the next page,
    ///     or absent before one exists.
    ///     `Option` holds an owned `Packet` because the queue is cleared after each page.
    /// Why:
    ///     Vorbis overlap-add and frame counting need the packet immediately before the next page's first packet.
    prior: Option<Packet>,
    /// What:
    ///     `packets: Vec<Packet>` is the current page's queue of packets in stream order.
    ///     `Vec<T>` is a growable heap list (siblings `&[T]` and `[T; N]`);
    ///     one page completes at most 255 packets.
    /// Why:
    ///     Playback decodes and trims these packets one at a time,
    ///     and seeks inspect their start and frame ranges without re-reading the page.
    packets: Vec<Packet>,
    /// What:
    ///     `cursor: usize` is the index of the next packet in `packets` to decode.
    ///     `usize` is the index type the language uses for list indexing (siblings `u32`,
    ///     `u64`,
    ///     `isize`).
    /// Why:
    ///     The audible loop advances it through the page,
    ///     and a seek sets it to the packet containing the requested frame.
    cursor: usize,
    /// What:
    ///     `through: u64` is the audible frame position at the end of the last completed page,
    ///     before any seek target.
    ///     `u64` matches frame positions and is wider than `u32`.
    /// Why:
    ///     New pages start their timestamps here,
    ///     and a seek compares the target with this boundary to know when to load more pages.
    through: u64,
    /// What:
    ///     `last: bool` records whether the most recently installed page was the stream's final page.
    /// Why:
    ///     When the cursor reaches the end of `packets`,
    ///     this decides between returning EOF and reading another page.
    last: bool,
    /// What:
    ///     `requested: u64` is the requested seek target in audible frames,
    ///     or zero before any seek.
    ///     `u64` matches frame positions;
    ///     a negative seek clamps to zero before it is stored.
    /// Why:
    ///     The audible loop drops frames before this target and continues inside the packet that contains it.
    requested: u64,
    /// What:
    ///     `pending: Option<Vec<f32>>` holds the first audible chunk decoded during opening,
    ///     until the caller asks for it;
    ///     `None` means no chunk waits.
    ///     `Vec<f32>` is an owned list of 32-bit floating-point interleaved samples.
    /// Why:
    ///     Opening proves the file has audible frames before taking ownership from the caller,
    ///     and the first `next_chunk` returns that already decoded sound.
    pending: Option<Vec<f32>>,
}

/// What:
///     Restore the caller's handle and wrap it as `Opened::Other` when a format
///     failure could belong to another reader.
///     `input` is the original source,
///     `start` is where opening began,
///     `error` is the failure being handled,
///     and the return value is `Opened<R>`.
///     A device error or a cancellation must reach the caller unchanged.
/// Why:
///     A failed probe must leave the source at its original byte offset so another reader can try the same bytes,
///     while a real read or cancellation failure must not be hidden behind a fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recover<R extends Seek>(input: R, start: bigint, error: Error): Opened<R> {
///   const recoverable = ['InvalidData', 'Unsupported', 'UnexpectedEof'].includes(error.kind);
///   if (recoverable) { input.seek(start); return other(input); }
///   throw error;
/// }
/// ```
///
/// # Errors
/// Returns any seek error from restoring the position,
/// or the original error
/// when its kind is not a format or end-of-file failure.
pub(crate) fn recover<R: Seek>(
    mut input: R,
    start: u64,
    error: io::Error,
) -> io::Result<Opened<R>> {
    // What:
    //     `matches!(error.kind(), A | B | C)` is a compact match that returns true
    //     when the error category is one of the three listed kinds.
    //     `ErrorKind::InvalidData` marks a malformed file,
    //     `Unsupported` a valid file this reader cannot play,
    //     and `UnexpectedEof` a truncated file; all three may belong to another format.
    // Why:
    //     Only these format failures allow handing the source back to the caller;
    //     an I/O or cancellation error must propagate unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (error.kind === 'InvalidData' || error.kind === 'Unsupported'
    //     || error.kind === 'UnexpectedEof') { ... }
    // ```
    if matches!(
        error.kind(),
        ErrorKind::InvalidData | ErrorKind::Unsupported | ErrorKind::UnexpectedEof
    ) {
        // What:
        //     `input.seek(SeekFrom::Start(start))?` moves the owned source to the
        //     absolute byte where this probe began; `&mut` is implicit in the
        //     `mut input` argument borrow. `?` returns a seek error early.
        // Why:
        //     The next reader must see the same starting bytes and position.
        input.seek(SeekFrom::Start(start))?;
        // `Ok(Opened::Other(input))` returns the restored source in the fallback variant.
        return Ok(Opened::Other(input));
    }
    // `Err(error)` returns the device or cancellation failure unchanged.
    return Err(error);
}

/// What:
///     Share the Ogg identification read across the supported audio codecs.
///     `input` is the caller-owned source,
///     `tail_available` says whether reading the end is cheap now,
///     and the return value is a primed track or the original source.
/// Why:
///     Opening a held track cannot assume another read will be cheap or available.
///     The first page identifies Opus,
///     FLAC or Vorbis once,
///     and each reader continues from that already-verified page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function probe<R extends ReadSeek>(input: R, tailAvailable: boolean): Opened<R> {
///   const id = new Pages(input).next();
///   if (id.body.startsWith('OpusHead')) return probeOpus(...);
///   if (id.body.startsWith('FLAC')) return probeOggFlac(...);
///   if (!id.body.startsWith('\\x01vorbis')) return recover(...);
///   return openVorbis(...);
/// }
/// ```
///
/// # Errors
/// Propagates device errors,
/// seek failures and failures no other reader can claim.
pub(crate) fn probe<R: Read + Seek>(
    mut input: R,
    tail_available: bool,
) -> io::Result<Opened<R>> {
    // What:
    //     `input.stream_position()?` asks the source for its current absolute byte offset.
    //     `mut input` marks the owned source as changeable because reading and seeking move it.
    // Why:
    //     A failure path restores the source to the exact offset where the caller handed it over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = input.position;
    // ```
    let start = input.stream_position()?;
    // What:
    //     `Pages::new(input)` moves the source into the shared Ogg page reader and
    //     `let mut pages` marks the reader as changeable for page reads and seeks.
    // Why:
    //     The first page and every later page need serial, sequence and checksum checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pages = new Pages(input);
    // ```
    let mut pages = Pages::new(input);
    // What:
    //     `match pages.next()` reads and verifies the first page.
    //     `Ok(first)` binds the owned `Page`, and `Err(error)` hands control to recovery
    //     with the source still owned by `pages`.
    // Why:
    //     The first page's body carries the codec signature that chooses the reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let id: Page;
    // try { id = pages.next(); } catch (error) { return recover(pages.input, start, error); }
    // ```
    let id = match pages.next() {
        // Keep the verified first page to inspect its identification bytes.
        Ok(first) => first,
        // Return the source at its original offset when even the first page is not Ogg Vorbis.
        Err(error) => return recover(pages.input, start, error),
    };
    // What:
    //     `id.body.starts_with(b"OpusHead")` borrows the page body and checks its
    //     leading bytes against the eight-byte Opus identification signature.
    // Why:
    //     An Ogg stream whose identification packet starts with `OpusHead` is Opus,
    //     and the shared Opus playback path owns its pre-skip, trimming and seeking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (id.body.startsWith(OPUS_HEAD)) { ... }
    // ```
    if id.body.starts_with(b"OpusHead") {
        // What:
        //     `OpusReader::from_identification(pages, id)` moves the page reader and
        //     first page into the Opus reader, returning `Ok(reader)` or
        //     `Err((source, error))` with the source given back for recovery.
        // Why:
        //     The Opus reader reuses the verified identification page and advances past
        //     its comment header before playback begins.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reader = OpusReader.fromIdentification(pages, id);
        // ```
        let reader = match OpusReader::from_identification(pages, id) {
            // A valid Opus header continues to the shared playback path.
            Ok(opus) => opus,
            // Return the unwrapped source at its original offset on failure.
            Err((source, error)) => return recover(source, start, error),
        };
        // What:
        //     `Probe::from_ogg(reader, start, tail_available)?` primes the Opus playback,
        //     returning a `Probe` that is either `Ready(Box<Playback>)` or `Other(source)`.
        //     `Box::new` puts the playback on the heap so `Track` stays one small value;
        //     its siblings `Rc` and `Arc` share ownership, which a single track does not need.
        // Why:
        //     The outer match maps the Opus result into the dispatcher's `Opened` and `Track` variants.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const probe = Probe.fromOgg(reader, start, tailAvailable);
        // if (probe.kind === 'Ready') return ready(new Track.OggOpus(probe.playback));
        // return other(probe.source);
        // ```
        return match Probe::from_ogg(reader, start, tail_available)? {
            // A ready Opus track is boxed as the dispatcher's `Track::Opus` variant.
            Probe::Ready(opus) => Ok(Opened::Ready(Box::new(Track::Opus(opus)))),
            // An unclaimed Opus stream returns its source for another reader.
            Probe::Other(source) => Ok(Opened::Other(source)),
        };
    }
    // What:
    //     `id.body.starts_with(crate::ogg_flac::MARKER)` checks the body against
    //     the Ogg FLAC mapping signature `\x7fFLAC` from `src/ogg_flac.rs`.
    // Why:
    //     Ogg FLAC has its own probe and playback reader, and sharing the first
    //     verified page lets it continue without re-reading the identification packet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (id.body.startsWith(OggFlac.MARKER)) return OggFlac.probe(pages, id, start, tailAvailable);
    // ```
    if id.body.starts_with(crate::ogg_flac::MARKER) {
        // Hand the page reader, verified first page, source origin and tail policy to Ogg FLAC.
        return crate::ogg_flac::probe(pages, id, start, tail_available);
    }
    // What:
    //     `!id.body.starts_with(b"\x01vorbis")` checks that the page body does not
    //     begin with Vorbis I's one-byte packet type 1 and the ASCII name `vorbis`.
    //     The byte string literal `b"..."` is a fixed byte array built at compile time.
    // Why:
    //     A page that matches none of the three known Ogg audio signatures
    //     must return the source so another format reader can examine it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!id.body.startsWith(new Uint8Array([1, 0x76, 0x6f, 0x72, 0x62, 0x69, 0x73]))) {
    //   return recover(pages.input, start, invalid("Unknown Ogg audio type"));
    // }
    // ```
    if !id.body.starts_with(b"\x01vorbis") {
        return recover(pages.input, start, invalid("Unknown Ogg audio type"));
    }
    // What:
    //     `packets::headers(&mut pages, &id)` consumes the comment and setup pages
    //     after the identification page, lending the page reader mutably and the first
    //     page read-only, and returns a configured `Decoder` or an error.
    // Why:
    //     Vorbis needs all three headers before its mode table can time audio packets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoder = packets.headers(pages, id);
    // ```
    let decoder = match packets::headers(&mut pages, &id) {
        // Keep the decoder built from three valid headers.
        Ok(parsed) => parsed,
        // Restore the source if a header chain is not a playable Vorbis stream.
        Err(error) => return recover(pages.input, start, error),
    };
    // What:
    //     `start.checked_add(pages.bytes_read)` adds the source origin and the bytes
    //     consumed by all header pages; `let Some(audio_start) = ... else` handles overflow
    //     by returning the source through recovery with an `InvalidData` error.
    //     Both offsets are `u64`, the unsigned 64-bit width matching file positions.
    // Why:
    //     Playback and seeks need the absolute byte offset where the first audio page begins,
    //     not just the byte count consumed since opening.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const audioStart = start + pages.bytesRead;
    // if (audioStart > 0xFFFFFFFFFFFFFFFFn) {
    //   return recover(pages.input, start, invalid("Vorbis header position overflow"));
    // }
    // ```
    let Some(audio_start) = start.checked_add(pages.bytes_read) else {
        return recover(
            pages.input,
            start,
            invalid("Vorbis header position overflow"),
        );
    };
    // What:
    //     `Box::new(Playback { ... })` allocates the playback state on the heap and
    //     fills its fields: the page reader and decoder, the audio start and first-page
    //     hints, optional tail/duration/origin data, the largest packet bound,
    //     the next byte, the partial carry buffer, the prior predecessor, the packet
    //     queue, cursor, frame clock, end flag, requested target and pending chunk.
    //     `Vec::new()` and `None` start empty; `0` and `false` start at their zero values.
    // Why:
    //     The track is ready to read its first audio page and prove it has audible frames,
    //     and `Box` keeps the dispatcher's `Track` enum small while this state stays on the heap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let playback = new Playback({
    //   pages, decoder, audioStart, firstExpected: pages.expected!,
    //   firstPageBytes: 0n, firstPageFrames: 0n, fileEnd: undefined,
    //   duration: undefined, origin: undefined, largest: 0n,
    //   nextByte: audioStart, partial: new Uint8Array(), prior: undefined,
    //   packets: [], cursor: 0, through: 0n, last: false, requested: 0n, pending: undefined,
    // });
    // ```
    let mut playback = Box::new(Playback {
        audio_start,
        first_expected: pages.expected.expect("headers ended on a verified page"),
        pages,
        decoder,
        first_page_bytes: 0,
        first_page_frames: 0,
        file_end: None,
        duration: None,
        origin: None,
        largest: 0,
        next_byte: audio_start,
        partial: Vec::new(),
        prior: None,
        packets: Vec::new(),
        cursor: 0,
        through: 0,
        last: false,
        requested: 0,
        pending: None,
    });
    // What:
    //     `if let Err(error) = playback.prime(tail_available)` runs only when priming
    //     failed. `playback.pages.input` moves the source out of the boxed playback
    //     and `recover(..., start, error)` returns it at its original offset.
    // Why:
    //     A file that has a valid header chain but no audible frames must not be claimed
    //     as Vorbis, and the caller's handle must survive for other readers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { playback.prime(tailAvailable); }
    // catch (error) { return recover(playback.pages.input, start, error); }
    // ```
    if let Err(error) = playback.prime(tail_available) {
        return recover(playback.pages.input, start, error);
    }
    // `Ok(Opened::Ready(Box::new(Track::OggVorbis(playback))))` publishes the
    // primed playback inside the dispatcher's ready variant as this function's success value.
    return Ok(Opened::Ready(Box::new(Track::OggVorbis(playback))));
}

/// What:
///     The `impl Playback` block for a seekable source holds priming and the public playback methods:
///     rate,
///     channels,
///     duration,
///     packet bound and next chunk.
/// Why:
///     The players interact with the track only through these methods after opening.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on class Playback<R extends ReadSeek>.
/// ```
impl<R: Read + Seek> Playback<R> {
    /// What:
    ///     Confirm the first audible packet before taking ownership from the caller.
    ///     `tail_available` tells whether inspecting the final page now is safe;
    ///     the return value is `()` on success.
    /// Why:
    ///     A valid header chain with no audible frames must be rejected while the caller still owns the source.
    ///     A held file must not query its tail just to open.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prime(tailAvailable: boolean): void {
    ///   const first = this.audible();
    ///   if (first.length === 0) throw invalid("Vorbis track has no audible frames");
    ///   if (tailAvailable) this.inspectTail();
    ///   this.pending = first;
    /// }
    /// ```
    ///
    /// # Errors
    /// Propagates decode or tail errors,
    /// and rejects a track with no audible frames.
    fn prime(
        &mut self,
        tail_available: bool,
    ) -> io::Result<()> {
        // Decode the first audible chunk, priming the overlap along the way.
        let first = self.audible()?;
        // What:
        //     `first.is_empty()` tests whether the decoded first chunk contains no samples.
        // Why:
        //     A Vorbis stream whose first page decodes to nothing has no sound to play,
        //     so it must be refused before the track is published.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (first.length === 0) throw invalid("Vorbis track has no audible frames");
        // ```
        if first.is_empty() {
            return Err(invalid("Vorbis track has no audible frames"));
        }
        // What:
        //     `if tail_available` checks whether the caller declared the file complete
        //     enough to inspect its final page without waiting.
        // Why:
        //     A complete file learns its duration and seek limit now;
        //     a held source skips the end query until its data arrives.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (tailAvailable) this.inspectTail();
        // ```
        if tail_available {
            self.inspect_tail()?;
        }
        // What:
        //     `Some(first)` stores the decoded first chunk in the optional pending slot.
        // Why:
        //     Opening already paid to decode this packet, so the first `next_chunk`
        //     returns it without decoding it twice.
        self.pending = Some(first);
        // `Ok(())` reports that the track is primed and ready.
        return Ok(());
    }

    /// What:
    ///     Frames per second from the Vorbis identification packet.
    /// Why:
    ///     The players need the output sample rate to schedule sound and convert seconds.
    pub fn rate(&self) -> u32 {
        // Borrow the decoder and return its identification-header sample rate.
        return self.decoder.rate();
    }

    /// What:
    ///     Samples per frame.
    ///     The decoder accepts only defined speaker layouts.
    /// Why:
    ///     The players interleave by this channel count and configure the sound output from it.
    pub fn channels(&self) -> u16 {
        // Vorbis channels are bounded by the decoder's Vorbis I layout up to eight;
        // `as u16` widens the decoder's `usize` channel count to the player's output type.
        return self.decoder.channels() as u16;
    }

    /// What:
    ///     Relative audible length in seconds.
    ///     A held file with no observed final page returns zero.
    /// Why:
    ///     The players show the song length and clamp seeks to it.
    pub fn duration_secs(&self) -> f64 {
        // What:
        //     `self.duration.unwrap_or_default()` returns the optional frame count
        //     or zero when absent; `as f64` widens it for division,
        //     and `f64::from(self.rate())` turns the integer rate into the same type.
        // Why:
        //     Division must be floating point even when no final page was observed.
        return self.duration.unwrap_or_default() as f64 / f64::from(self.rate());
    }

    /// What:
    ///     Largest compressed audio packet encountered,
    ///     used to size read-ahead.
    /// Why:
    ///     The players reserve a read-ahead margin from this measured maximum.
    pub fn largest_packet_bytes(&self) -> u64 {
        // Return the running maximum packet length updated by page unpacking.
        return self.largest;
    }

    /// What:
    ///     Return interleaved floating-point PCM through the end of a packet,
    ///     or an empty vector at the end of the track.
    /// Why:
    ///     The players call this in a loop;
    ///     each non-empty result is one decoded packet's audible samples,
    ///     and an empty result marks normal end of playback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): Float32Array {
    ///   if (this.pending) { const first = this.pending; this.pending = undefined; return first; }
    ///   if (this.duration !== undefined && this.requested >= this.duration) return new Float32Array();
    ///   return this.audible();
    /// }
    /// ```
    ///
    /// # Errors
    /// Propagates source,
    /// page,
    /// timing or synthesis errors.
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        // What:
        //     `self.pending.take()` removes and returns the optional first chunk,
        //     leaving `None` in the field; `if let Some(first)` runs for that chunk.
        // Why:
        //     The chunk decoded during opening is delivered once without decoding again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = this.pending; this.pending = undefined;
        // if (first !== undefined) return first;
        // ```
        if let Some(first) = self.pending.take() {
            // `Ok(first)` returns the owned first sample vector.
            return Ok(first);
        }
        // What:
        //     `let Some(end) = self.duration else` extracts a known duration or
        //     immediately runs `self.audible()` when the length is still unknown.
        // Why:
        //     A held track with no final page cannot answer EOF by length,
        //     so it must keep reading and decoding pages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.duration === undefined) return this.audible();
        // ```
        let Some(end) = self.duration else {
            return self.audible();
        };
        // What:
        //     `self.requested >= end` tests whether the last seek target reached
        //     or passed the known audible duration.
        // Why:
        //     A request at or past the end reports EOF immediately.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.requested >= end) return new Float32Array();
        // ```
        if self.requested >= end {
            return Ok(Vec::new());
        }
        // Decode the next packet chunk at the requested frame.
        return self.audible();
    }
}

/// What:
///     The `tests` module in `src/ogg_vorbis_tests.rs` holds the sidecar unit tests.
/// Why:
///     The gate requires tests beside their code but outside the shipped module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './ogg_vorbis_tests.ts';
/// ```
#[cfg(test)]
#[path = "ogg_vorbis_tests.rs"]
mod tests;
