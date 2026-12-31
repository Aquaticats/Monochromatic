// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Decode Ogg,
//!     WebM and Matroska Opus through one sample clock.
//!     The reader reports each packet's audible range in 48 kHz frames.
//!     The decoder sees every packet,
//!     even ones made entirely of pre-skip,
//!     and only the caller's returned samples are copied.
//!     A nearby seek reuses the last decoded packet.
//! Why:
//!     Both containers describe the same compressed Opus packet and the same leading and trailing trims,
//!     so one playback layer supplies both players with the same audible sound,
//!     duration and seek behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Playback<R extends ReadSeek> {
//!   nextChunk(): Float32Array;
//!   seekSeconds(seconds: number): void;
//! }
//! export class Probe<R extends ReadSeek> { open(input: R, container: Container, tail: boolean): Probe<R>; }
//! ```

/// What:
///     `crate` names this library's modules:
///     `matroska` is the Matroska reader,
///     `ogg` is the Ogg reader (whose Opus path lives in `src/ogg.rs`),
///     and `opus` is the shared packet decoder in `src/opus.rs`.
/// Why:
///     One playback path selects between two container readers while keeping
///     packet decoding and output gain independent of framing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { matroska, ogg, opus } from './index.ts';
/// ```
use crate::{
    matroska,
    ogg,
    opus,
};
/// What:
///     `oxideav_opus::PRE_ROLL_SAMPLES_48K` is the constant 3,840 frames
///     (80 ms at 48 kHz) from RFC 7845 section 4.6 that a seek must decode before
///     the requested frame to rebuild prediction history.
/// Why:
///     A jump forward needs that much history so the decoder's predictors match uninterrupted playback;
///     the constant comes from the shared Opus header crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRE_ROLL_SAMPLES_48K = 3840;
/// ```
use oxideav_opus::PRE_ROLL_SAMPLES_48K;
/// What:
///     `std::io` is Rust's standard input and output module,
///     used as `io::Result` and `io::Error`.
///     `ErrorKind` names broad error categories on an `io::Error`,
///     `Read` and `Seek` are the standard byte-source and cursor traits,
///     and `SeekFrom` names an absolute seek target.
/// Why:
///     The playback layer restores a source on a format failure and distinguishes malformed data,
///     unsupported layouts and input cancellation through `ErrorKind`.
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
///     `Container` names which container signature opened the stream:
///     `Ogg` is an Ogg Opus stream and `Matroska` is a WebM or Matroska track.
///     Its sibling would be a codec tag,
///     which is always Opus in this file.
/// Why:
///     The caller already recognized the container from its signature and tells `Probe::open` which reader to use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Container = 'Ogg' | 'Matroska';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Container {
    /// What:
    ///     The stream came from an Ogg Opus file,
    ///     read with `src/ogg.rs`.
    /// Why:
    ///     Ogg uses page granules and OpusHead fields parsed by the Ogg reader.
    Ogg,
    /// What:
    ///     The stream came from a Matroska or WebM track,
    ///     read with `src/matroska.rs`.
    /// Why:
    ///     Matroska stores codec delay and discard padding in track elements.
    Matroska,
}

/// What:
///     `Probe<R>` is the result of trying to open an Opus stream.
///     `Ready(Box<Playback<R>>)` owns a primed playable track on the heap;
///     `Other(R)` returns the original source untouched for another reader.
///     `R` is the caller's byte source type.
/// Why:
///     An unclaimed Ogg or Matroska file must still let the dispatcher try another
///     format with the same source at its original position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Probe<R> = { kind: 'Ready'; playback: Playback<R> } | { kind: 'Other'; source: R };
/// ```
pub enum Probe<R> {
    /// What:
    ///     A primed Opus playback is ready to play and seek.
    /// Why:
    ///     The first audible packet was verified before taking ownership of the source.
    Ready(
        /// The boxed playback state holding the source and primed audio.
        Box<Playback<R>>,
    ),
    /// What:
    ///     The source was not claimed by the Opus reader.
    /// Why:
    ///     Its bytes and cursor are restored for the next format probe.
    Other(
        /// The original byte source at its opening offset.
        R,
    ),
}

/// What:
///     `Reader<R>` stores one container reader around the same source type.
///     `Ogg(Box<ogg::OpusReader<R>>)` boxes the Ogg reader and
///     `Matroska(Box<matroska::OpusReader<R>>)` boxes the Matroska reader.
/// Why:
///     Each reader has its own buffered pages and seek index,
///     and boxing them keeps the enum one small value while the state lives on the heap.
///     Its sibling `Playback` has a different state for each branch,
///     so an enum hides the container choice from the rest of this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reader<R> =
///   | { kind: 'Ogg'; source: OggOpusReader<R> }
///   | { kind: 'Matroska'; source: MatroskaOpusReader<R> };
/// ```
enum Reader<R> {
    /// What:
    ///     An Ogg Opus reader for a validated logical stream.
    /// Why:
    ///     Ogg needs page sequence checks and granule timing before packets reach the codec.
    Ogg(
        /// The boxed Ogg Opus reader holding pages,
        /// header and seek state.
        Box<ogg::OpusReader<R>>,
    ),
    /// What:
    ///     A Matroska Opus reader for a selected audio track.
    /// Why:
    ///     Matroska needs track selection and cluster timing before packet delivery.
    Matroska(
        /// The boxed Matroska Opus reader holding the selected track and packet cursor.
        Box<matroska::OpusReader<R>>,
    ),
}

/// What:
///     The `impl Reader` block gives both container readers one interface for source return,
///     header access,
///     duration,
///     packets and seeking.
/// Why:
///     `Playback` and `Probe` work identically for Ogg and Matroska once the
///     container-specific reader is hidden behind these methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on the Reader union.
/// ```
impl<R: Read + Seek> Reader<R> {
    /// What:
    ///     Give back the underlying byte source from whichever container reader was holding it,
    ///     consuming `self`.
    /// Why:
    ///     A failure before the track is published must return the source to the caller,
    ///     and `into_inner()` unwraps each container reader.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// release(): R {
    ///   return this.kind === 'Ogg' ? this.source.intoInner() : this.source.intoInner();
    /// }
    /// ```
    fn release(self) -> R {
        // What:
        //     `match self` moves the owned enum variant and binds its boxed reader
        //     as `source`; `source.into_inner()` extracts the original source.
        // Why:
        //     Both containers own the source until playback ends or recovery unwraps it.
        return match self {
            // Unwrap the Ogg reader's byte source.
            Self::Ogg(source) => source.into_inner(),
            // Unwrap the Matroska reader's byte source.
            Self::Matroska(source) => source.into_inner(),
        };
    }

    /// What:
    ///     Return a copy of the parsed Opus header from either reader.
    ///     The header carries output channel layout,
    ///     pre-skip,
    ///     input rate and gain.
    /// Why:
    ///     Both containers parse the same Opus fields and playback needs them
    ///     before decoding and for every channel query.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// header(): OpusHeader {
    ///   return this.kind === 'Ogg' ? { ...this.source.header() } : { ...this.source.header() };
    /// }
    /// ```
    fn header(&self) -> ogg::OpusHeader {
        // What:
        //     `*source.header()` borrows the reader's header through its accessor
        //     and copies it because `OpusHeader` is a small copyable record.
        // Why:
        //     Returning an owned header avoids borrowing the enum for the caller's arithmetic.
        return match self {
            // Copy the Ogg reader's parsed Opus header.
            Self::Ogg(source) => *source.header(),
            // Copy the Matroska reader's parsed Opus header.
            Self::Matroska(source) => *source.header(),
        };
    }

    /// What:
    ///     Return the stream's audible frame length when known,
    ///     or `None` when the tail has not arrived or the file is still held.
    ///     `tail_available` says whether asking the tail now will not block.
    /// Why:
    ///     Ogg reads its final page for exact length on a complete file;
    ///     Matroska may have found an exact duration or only a declared segment duration.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// duration(tailAvailable: boolean): bigint | undefined {
    ///   if (tailAvailable) return this.source.durationFrames() ?? this.source.knownDurationFrames();
    ///   return this.source.knownDurationFrames();
    /// }
    /// ```
    ///
    /// # Errors
    /// Propagates input or timing errors from the tail query.
    fn duration(
        &mut self,
        tail_available: bool,
    ) -> io::Result<Option<u64>> {
        // What:
        //     `match self` selects the container and `if tail_available` guards
        //     access to the tail-reading duration method.
        //     On the Matroska tail branch, `if let Some(frames) = source.duration_frames()?`
        //     returns the exact count, falling back to `known_duration_frames()`.
        // Why:
        //     A bounded Matroska search can end in a long uncued cluster,
        //     so the declared segment duration is preserved until playback sees the exact end.
        //     A held file must never touch its tail just to open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this.kind) {
        //   case 'Ogg': return tailAvailable ? this.source.durationFrames() : this.source.knownDurationFrames();
        //   case 'Matroska':
        //     if (!tailAvailable) return this.source.knownDurationFrames();
        //     return this.source.durationFrames() ?? this.source.knownDurationFrames();
        // }
        // ```
        return match self {
            // A complete Ogg stream can inspect its tail for exact duration.
            Self::Ogg(source) if tail_available => source.duration_frames(),
            // A complete Matroska stream tries exact duration first.
            Self::Matroska(source) if tail_available => {
                // A bounded search can end in a long uncued cluster.
                // Preserve the segment duration until playback observes its exact end.
                if let Some(frames) = source.duration_frames()? {
                    // Return the exact tail-derived frame count in `Some`.
                    return Ok(Some(frames));
                }
                // Fall back to the duration already known from the tracks.
                return Ok(source.known_duration_frames());
            }
            // A held Ogg source reports only the duration it has learned so far.
            Self::Ogg(source) => Ok(source.known_duration_frames()),
            // A held Matroska source reports only the duration it has learned so far.
            Self::Matroska(source) => Ok(source.known_duration_frames()),
        };
    }

    /// What:
    ///     Read the next compressed Opus packet from whichever container reader is active,
    ///     returning `Some(packet)` or `None` at end of stream.
    /// Why:
    ///     The playback loop feeds packets to the decoder in stream order and treats `None` as end of audio.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// packet(): Packet | undefined {
    ///   return this.kind === 'Ogg' ? this.source.nextPacket() : this.source.nextPacket();
    /// }
    /// ```
    ///
    /// # Errors
    /// Propagates container read,
    /// framing or timing errors.
    fn packet(&mut self) -> io::Result<Option<ogg::Packet>> {
        // Dispatch to the active container reader's next-packet call.
        return match self {
            // Read the next packet from the Ogg page reader.
            Self::Ogg(source) => source.next_packet(),
            // Read the next packet from the Matroska block reader.
            Self::Matroska(source) => source.next_packet(),
        };
    }

    /// What:
    ///     Move whichever container reader to the required pre-roll frame,
    ///     expressed in frames relative to the start of the audible track.
    /// Why:
    ///     A seek first positions the container before the decoder reset and
    ///     packet walk that rebuild prediction history.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seek(frame: bigint): void {
    ///   if (this.kind === 'Ogg') this.source.seekToFrame(frame);
    ///   else this.source.seekToFrame(frame);
    /// }
    /// ```
    ///
    /// # Errors
    /// Propagates container seek,
    /// page or timing errors.
    fn seek(
        &mut self,
        frame: u64,
    ) -> io::Result<()> {
        // Dispatch the frame target to the active container reader.
        return match self {
            // Seek the Ogg reader's page and packet clock.
            Self::Ogg(source) => source.seek_to_frame(frame),
            // Seek the Matroska reader's cluster and packet cursor.
            Self::Matroska(source) => source.seek_to_frame(frame),
        };
    }
}

/// What:
///     `Span` is the range of one decoded packet still in the decoder's reusable output buffer,
///     in per-channel frames.
///     `start` is the first frame relative to the first audible frame,
///     even on cropped streams;
///     `offset` is how many frames into the decoder output the packet's kept range starts;
///     and `frames` is how many audible frames the packet contributes.
/// Why:
///     A short seek can reuse the samples without decoding again,
///     and `next_chunk` slices the reusable buffer using these three numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Span = { start: bigint; offset: number; frames: number };
/// ```
#[derive(Clone, Copy)]
struct Span {
    /// What:
    ///     `start: u64` is the packet's first audible frame relative to the track origin.
    ///     `u64` matches long frame positions;
    ///     `u32` would overflow after about a day at 48 kHz.
    /// Why:
    ///     A cached seek compares this start and its end with the requested target.
    start: u64,
    /// What:
    ///     `offset: usize` is the number of frames to skip at the front of the decoder's output buffer,
    ///     including the packet's own trim.
    ///     `usize` matches slice indexing in `next_chunk` (siblings `u32`,
    ///     `u64`,
    ///     `isize` are fixed-width or signed).
    /// Why:
    ///     The decoder keeps pre-skip samples in its buffer,
    ///     so the audible range starts this many frames in.
    offset: usize,
    /// What:
    ///     `frames: usize` is the number of audible frames this packet contributes.
    ///     `usize` is used because it is multiplied by the channel count to slice the buffer.
    /// Why:
    ///     `next_chunk` computes the end sample index as `(offset + frames) * channels`.
    frames: usize,
}

/// What:
///     Convert a packet-level Opus error into the container layer's `InvalidData` error.
/// Why:
///     `Playback::advance` returns `io::Result`,
///     and the two players treat any malformed packet as an invalid-data fault.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packetError(error: Error): Error {
///   return Object.assign(new Error(String(error)), { kind: 'InvalidData' });
/// }
/// ```
fn packet_error(error: opus::Error) -> io::Error {
    // Wrap the Opus error with the invalid-data category used by container readers.
    return io::Error::new(ErrorKind::InvalidData, error);
}

/// What:
///     `Playback<R>` is one Opus track with a primed first packet and a stable output layout.
/// Why:
///     The players call `next_chunk`,
///     `seek_seconds`,
///     `channels`,
///     `duration_secs`
///     and `largest_packet_bytes` on this one value,
///     regardless of container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Playback<R extends ReadSeek> {
///   reader: Reader<R>;
///   decoder: Decoder;
///   last?: Span;
///   pending: boolean;
/// }
/// ```
pub struct Playback<R> {
    /// What:
    ///     `reader: Reader<R>` is the active Ogg or Matroska container reader.
    /// Why:
    ///     It owns the source,
    ///     packet cursor and container timing for this track.
    reader: Reader<R>,
    /// What:
    ///     `decoder: opus::Decoder` is the shared packet decoder at 48 kHz
    ///     with the stream's output gain and fixed mono or stereo layout.
    /// Why:
    ///     Every packet is decoded into it and its reusable buffer feeds `next_chunk`.
    decoder: opus::Decoder,
    /// What:
    ///     `origin: Option<u64>` is the absolute start frame of the first packet seen,
    ///     or absent before the first packet is decoded.
    ///     `Option<T>` is Rust's `T | undefined`,
    ///     with `Some` and `None` variants;
    ///     its sibling `Result<T, E>` carries a value or an error.
    ///     `u64` matches the container frame clock.
    /// Why:
    ///     Subtracting this origin turns the container's absolute frame stamps
    ///     into positions relative to the audible track start,
    ///     including on cropped files.
    origin: Option<u64>,
    /// What:
    ///     `duration: Option<u64>` is the audible frame count when known,
    ///     or absent while the tail has not been inspected.
    ///     `u64` matches the 48 kHz frame clock;
    ///     `u32` overflows on long recordings.
    /// Why:
    ///     `duration_secs` divides it by the 48 kHz rate and a seek clamps to it.
    duration: Option<u64>,
    /// What:
    ///     `largest: u64` is the largest encoded packet length seen so far in bytes.
    ///     `u64` matches the player's read-ahead size type;
    ///     `usize` varies by platform.
    /// Why:
    ///     The callers size their read-ahead margin from this observed maximum.
    largest: u64,
    /// What:
    ///     `last: Option<Span>` is the decoded packet range still in the decoder's reusable output buffer,
    ///     or presented to a short seek.
    /// Why:
    ///     A short seek or trim reads this span's samples without decoding the packet again.
    last: Option<Span>,
    /// What:
    ///     `requested: Option<u64>` is the pending seek target relative to the audible track start,
    ///     or absent when playback continues sequentially.
    /// Why:
    ///     The packet loop skips packets before this target and `next_chunk` trims the first packet at it.
    requested: Option<u64>,
    /// What:
    ///     `pending: bool` says whether a decoded packet is waiting to be returned.
    /// Why:
    ///     `advance` sets it after finding an audible packet,
    ///     and `next_chunk` clears it after copying that packet's samples.
    pending: bool,
}

/// What:
///     The `impl Probe` block opens an Ogg or Matroska Opus stream into a primed playback.
/// Why:
///     Both containers share header checks,
///     decoder gain,
///     priming and recovery.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on the Probe result type.
/// ```
impl<R: Read + Seek> Probe<R> {
    /// What:
    ///     Open,
    ///     decode the first audible packet,
    ///     then publish the stream.
    ///     `input` is the caller's byte source,
    ///     `container` selects the reader,
    ///     `tail_available` says whether asking for the end is cheap now,
    ///     and the return value is `Probe::Ready` or `Probe::Other`.
    /// Why:
    ///     Until that packet is verified,
    ///     a different reader may still need the input.
    ///     A held file that is still filling must never fetch its tail just to open.
    ///
    /// In TypeScript,
    /// `return tryOpen(input, { container, tailAvailable })`.
    ///
    /// # Errors
    /// Propagates device and cancellation errors;
    /// format failures return `Probe::Other`.
    pub fn open(
        mut input: R,
        container: Container,
        tail_available: bool,
    ) -> io::Result<Self> {
        // What:
        //     `input.stream_position()?` records the absolute byte where the caller
        //     handed over the source, so recovery can restore it exactly.
        // Why:
        //     A fallback reader must receive the same bytes at the same offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = input.position;
        // ```
        let start = input.stream_position()?;
        // What:
        //     `match container` dispatches to the Ogg or Matroska constructor.
        //     Each inner `match` binds `Ok(reader)` to a primed reader or
        //     `Err((original, error))` to the source handed back by `try_open`.
        // Why:
        //     The container signature already told the dispatcher which headers to parse.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (container === 'Ogg') {
        //   const result = OggOpusReader.tryOpen(input);
        //   if (result.ok) return this.fromOgg(result.reader, start, tailAvailable);
        //   return this.recover(result.source, start, result.error);
        // }
        // // same for Matroska
        // ```
        return match container {
            // Ogg reads its OpusHead and OpusTags headers first.
            Container::Ogg => match ogg::OpusReader::try_open(input) {
                // Continue from a valid Ogg header.
                Ok(reader) => Self::from_ogg(reader, start, tail_available),
                // Restore the source when this is not a playable Ogg Opus stream.
                Err((original, error)) => Self::recover(original, start, error),
            },
            // Matroska selects its audio track and reads its codec private data.
            Container::Matroska => match matroska::OpusReader::try_open(input) {
                // Continue from a valid Matroska track selection.
                Ok(reader) => Self::from_matroska(reader, start, tail_available),
                // Restore the source when this is not a playable Matroska Opus track.
                Err((original, error)) => Self::recover(original, start, error),
            },
        };
    }

    /// What:
    ///     Continue from an Ogg identification packet that the shared container probe read.
    ///     `reader` is the configured Ogg reader,
    ///     `start` is the original source offset,
    ///     and `tail_available` says whether the tail may be read now.
    /// Why:
    ///     The Ogg probe already verified the first page,
    ///     so this avoids reading it twice.
    ///     `reader.for_playback()` lets the clock keep drifted but intact packet clocks.
    ///
    /// In TypeScript,
    /// `return primeReader({ kind: 'Ogg', source: reader.forPlayback() }, start, tailAvailable)`.
    ///
    /// # Errors
    /// Propagates input errors and returns format failures through `Probe::Other`.
    pub(crate) fn from_ogg(
        reader: ogg::OpusReader<R>,
        start: u64,
        tail_available: bool,
    ) -> io::Result<Self> {
        // What:
        //     `Box::new(reader.for_playback())` turns on playback's drift-tolerant
        //     packet clock and boxes the reader into `Reader::Ogg`.
        // Why:
        //     Playback keeps complete packets even when page positions drift slightly;
        //     strict packet inspection stays available outside playback.
        return Self::prime_reader(
            Reader::Ogg(Box::new(reader.for_playback())),
            start,
            tail_available,
        );
    }

    /// What:
    ///     Continue from a Matroska track selection without re-reading the Segment headers.
    ///     `reader` is the selected Matroska Opus reader,
    ///     `start` is the original offset,
    ///     and `tail_available` says whether the tail may be read now.
    /// Why:
    ///     The Matroska dispatcher already selected the first audio track and parsed its header.
    ///
    /// In TypeScript,
    /// `return primeReader({ kind: 'Matroska', source: reader }, start, tailAvailable)`.
    ///
    /// # Errors
    /// Propagates input errors and returns format failures through `Probe::Other`.
    pub(crate) fn from_matroska(
        reader: matroska::OpusReader<R>,
        start: u64,
        tail_available: bool,
    ) -> io::Result<Self> {
        // Box the Matroska reader into the shared container enum and prime it.
        return Self::prime_reader(Reader::Matroska(Box::new(reader)), start, tail_available);
    }

    /// What:
    ///     Both containers use the same gain,
    ///     priming and rewind-on-failure policy.
    ///     `reader` is the chosen container reader,
    ///     `start` is the original source offset,
    ///     and `tail_available` says whether the tail may be read now.
    /// Why:
    ///     Building the decoder,
    ///     decoding the first audible packet and restoring the
    ///     source on failure must behave the same for Ogg and Matroska.
    ///
    /// In TypeScript,
    /// `primeReader(reader, start, tailAvailable): Probe<R>`.
    ///
    /// # Errors
    /// Propagates non-format input errors;
    /// format failures return `Probe::Other`.
    fn prime_reader(
        reader: Reader<R>,
        start: u64,
        tail_available: bool,
    ) -> io::Result<Self> {
        // Copy the stream's channel count and signed gain from either container header.
        let header = reader.header();
        // What:
        //     `opus::Decoder::from_stream(...)` builds the decoder at the header's
        //     layout with its gain; `match` binds `Ok(decoder)` or an `Err(error)`.
        // Why:
        //     A channel width other than mono or stereo is a valid unsupported file,
        //     so its error becomes `Unsupported` and the source is returned for another reader.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decoder = Decoder.fromStream(header.channels, header.outputGainQ8);
        // if (decoder === undefined) return this.recover(reader.release(), start, unsupportedError);
        // ```
        let decoder = match opus::Decoder::from_stream(header.channels, header.output_gain_q8) {
            // Keep a successfully built decoder.
            Ok(decoder) => decoder,
            // Release the reader's source and recover it as an unsupported fallback.
            Err(error) => {
                return Self::recover(
                    reader.release(),
                    start,
                    io::Error::new(ErrorKind::Unsupported, error),
                );
            }
        };
        // What:
        //     `Box::new(Playback { ... })` allocates the playback state on the heap
        //     with the reader, decoder and empty seek/priming fields.
        //     `None`, `0` and `false` mark no origin, duration, largest packet,
        //     last span, request or pending chunk yet.
        // Why:
        //     The state is boxed so `Probe` stays one small enum value while it grows
        //     its packet and seek state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const playback = Box(new Playback({
        //   reader, decoder, origin: undefined, duration: undefined,
        //   largest: 0n, last: undefined, requested: undefined, pending: false,
        // }));
        // ```
        let mut playback = Box::new(Playback {
            reader,
            decoder,
            origin: None,
            duration: None,
            largest: 0,
            last: None,
            requested: None,
            pending: false,
        });
        // What:
        //     `if let Err(error) = playback.prime(tail_available)` runs only on a
        //     priming failure, releases the source from the boxed playback and
        //     returns it through `recover`.
        // Why:
        //     A stream with no audible frames must not be claimed, and the caller keeps its handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { playback.prime(tailAvailable); }
        // catch (error) { return this.recover(playback.reader.release(), start, error); }
        // ```
        if let Err(error) = playback.prime(tail_available) {
            return Self::recover(playback.reader.release(), start, error);
        }
        // `Ok(Self::Ready(playback))` publishes the primed playback in the ready variant.
        return Ok(Self::Ready(playback));
    }

    /// What:
    ///     Restore the source to its original offset and return it as `Probe::Other`
    ///     when the error is a format or end-of-file failure;
    ///     otherwise propagate it.
    ///     `input` is the source,
    ///     `start` is the original offset,
    ///     `error` is the failure,
    ///     and the return value is `Probe<R>` at the call site.
    /// Why:
    ///     Device and cancellation errors must reach the caller unchanged,
    ///     while a malformed or unsupported stream may still be recognized by another reader.
    ///
    /// In TypeScript,
    /// `recover(input, start, error): Probe<R>`.
    ///
    /// # Errors
    /// Returns a seek error from restoring the position,
    /// or the original error
    /// when its kind is not a format or end-of-file failure.
    fn recover(
        mut input: R,
        start: u64,
        error: io::Error,
    ) -> io::Result<Self> {
        // What:
        //     `match error.kind()` branches on the error category.
        //     `InvalidData | Unsupported | UnexpectedEof` are the three format and
        //     truncation kinds another reader may claim; `_` propagates every other error.
        // Why:
        //     A drive failure or cancellation must not look like an unsupported format.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (['InvalidData', 'Unsupported', 'UnexpectedEof'].includes(error.kind)) {
        //   input.seek(start);
        //   return other(input);
        // }
        // throw error;
        // ```
        match error.kind() {
            // Restore a recoverable source to its opening offset.
            ErrorKind::InvalidData | ErrorKind::Unsupported | ErrorKind::UnexpectedEof => {
                // What:
                //     `input.seek(SeekFrom::Start(start))?` moves the source to the
                //     absolute opening byte, returning any seek failure early.
                // Why:
                //     The next reader must begin at the same input position.
                input.seek(SeekFrom::Start(start))?;
                // Return the restored source in the fallback variant.
                return Ok(Self::Other(input));
            }
            // Any other error is a real input failure and must propagate unchanged.
            _ => return Err(error),
        }
    }
}

/// What:
///     The `impl Playback` block for a seekable source holds priming,
///     packet walking,
///     sample delivery and seeking.
/// Why:
///     The players consume one track through `next_chunk`,
///     `seek_seconds` and the small property methods below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on class Playback<R extends ReadSeek>.
/// ```
impl<R: Read + Seek> Playback<R> {
    /// What:
    ///     Decode until the first audible packet exists,
    ///     then learn the duration.
    ///     `tail_available` says whether the container may ask for the tail now.
    /// Why:
    ///     Opening succeeds only after proving the stream produces sound,
    ///     and a held file learns its length without touching the tail.
    ///     The first decoded packet remains in the decoder buffer with `pending` set.
    ///
    /// In TypeScript,
    /// `prime(tailAvailable): void`.
    ///
    /// # Errors
    /// Propagates input and decoder errors,
    /// and rejects a track with no audible frames.
    fn prime(
        &mut self,
        tail_available: bool,
    ) -> io::Result<()> {
        // Advance through any packets whose frames are fully pre-skip or padding
        // until an audible span is waiting in the decoder buffer.
        self.advance()?;
        // What:
        //     `!self.pending` is true when `advance` reached end of stream without
        //     finding any audible frames.
        // Why:
        //     A valid Opus stream with no audible frames cannot be played and must
        //     be refused while the caller still owns the source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.pending) throw invalid("Opus track has no audible frames");
        // ```
        if !self.pending {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "Opus track has no audible frames",
            ));
        }
        // Ask the container for the duration, honoring the held-file policy.
        self.duration = self.reader.duration(tail_available)?;
        // `Ok(())` reports that the primed span and duration are ready.
        return Ok(());
    }

    /// What:
    ///     Whether the held-file policy must account for a moving picture.
    /// Why:
    ///     A Matroska/WebM file with video keeps playing while its media tail may grow,
    ///     so the host may treat its read-ahead policy differently.
    pub fn has_video(&self) -> bool {
        // What:
        //     `matches!(&self.reader, Reader::Matroska(reader) if reader.has_video())`
        //     tests the active container variant and, for Matroska, borrows its reader
        //     to ask whether the selected file has a video track.
        // Why:
        //     An Ogg Opus stream is audio-only, while Matroska can carry a moving picture.
        //     `&self.reader` borrows the enum so the query does not move it.
        return matches!(&self.reader, Reader::Matroska(reader) if reader.has_video());
    }

    /// What:
    ///     Number of output samples per frame.
    /// Why:
    ///     The players slice interleaved samples and configure the sound output by it.
    pub fn channels(&self) -> u16 {
        // Copy the one-byte channel count from the header and widen it to the player's `u16` type.
        return u16::from(self.reader.header().channels);
    }

    /// What:
    ///     Duration without an additional read.
    ///     Zero denotes an unknown length.
    /// Why:
    ///     The player shows song length and clamps seeks from this value.
    pub fn duration_secs(&self) -> f64 {
        // What:
        //     `self.duration.unwrap_or_default()` returns the optional frame count
        //     or zero; `as f64` widens it for division, and `f64::from(opus::RATE)`
        //     converts the 48 kHz constant into the same floating type.
        // Why:
        //     Opus always counts at 48 kHz, and an unknown length must read as zero.
        return self.duration.unwrap_or_default() as f64 / f64::from(opus::RATE);
    }

    /// What:
    ///     Largest encoded packet observed,
    ///     for the caller's read-ahead margin.
    /// Why:
    ///     The players size their read-ahead from the largest packet this track delivered.
    pub fn largest_packet_bytes(&self) -> u64 {
        // Return the running maximum packet byte count updated by `advance`.
        return self.largest;
    }

    /// What:
    ///     Walk the requested pre-roll in place until the first audible frame.
    ///     `self` borrows playback mutably and the return value is `()` on success.
    /// Why:
    ///     The two packet trims include pre-skip already.
    ///     Applying it twice would move the whole stream and truncate a seek
    ///     after a cropped start.
    ///     A seek target beyond a packet skips its decoded samples while still advancing the decoder history.
    ///
    /// In TypeScript,
    /// `const skip = Math.max(0, target - start)`.
    ///
    /// # Errors
    /// Propagates container read errors,
    /// decoder errors and a frame-count mismatch.
    fn advance(&mut self) -> io::Result<()> {
        // What:
        //     `while let Some(packet) = self.reader.packet()?` reads one container
        //     packet per iteration, propagating a read error with `?`, and stops when
        //     the reader returns `None` at end of stream.
        // Why:
        //     Playback must see every packet in order, including packets made only of
        //     pre-skip or end padding, because they update the decoder's prediction state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let packet: Packet | undefined;
        // while ((packet = this.reader.packet()) !== undefined) {
        //   // ...
        // }
        // ```
        while let Some(packet) = self.reader.packet()? {
            // Forget the previous decoded span because this packet overwrites the buffer.
            self.last = None;
            // What:
            //     `packet.data.len() as u64` widens the compressed byte length to `u64`,
            //     and `self.largest.max(...)` keeps the larger of the old and new maximum.
            // Why:
            //     The caller sizes its read-ahead margin from the largest packet seen.
            self.largest = self.largest.max(packet.data.len() as u64);
            // Channel width for comparing decoded sample counts with frame counts.
            let channels = usize::from(self.channels());
            // What:
            //     `self.decoder.decode_borrowed(&packet.data)` lends the packet bytes
            //     and returns a borrowed sample slice; `.map_err(packet_error)?` converts
            //     and returns a packet error early.
            // Why:
            //     Decoding into the decoder's shared buffer avoids copying until
            //     `next_chunk` selects the audible range.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const samples = this.decoder.decodeBorrowed(packet.data);
            // ```
            let samples = self
                .decoder
                .decode_borrowed(&packet.data)
                .map_err(packet_error)?;
            // What:
            //     `samples.len() / channels != packet.decoded_frames as usize` compares
            //     the decoder's returned frames per channel with the container clock's
            //     declared decoded frame count; `as usize` widens the packet's `u32`.
            // Why:
            //     A disagreement means the container and codec interpreted the packet
            //     differently, so its trim and timestamp cannot be trusted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (samples.length / channels !== packet.decodedFrames) {
            //   throw invalid("Opus frame length disagrees with packet clock");
            // }
            // ```
            if samples.len() / channels != packet.decoded_frames as usize {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "Opus frame length disagrees with packet clock",
                ));
            }
            // What:
            //     `self.origin.get_or_insert(packet.start_frame)` returns a mutable
            //     reference to the stored origin or inserts this packet's absolute start;
            //     the leading `*` copies the `u64` out of that borrow.
            // Why:
            //     The first decoded packet may start above zero on a cropped stream,
            //     so every later position subtracts this origin to become track-relative.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.origin === undefined) this.origin = packet.startFrame;
            // const origin = this.origin;
            // ```
            let origin = *self.origin.get_or_insert(packet.start_frame);
            // What:
            //     `packet.start_frame.saturating_sub(origin)` subtracts the track origin
            //     from this packet's absolute start, clamping at zero for an early packet.
            // Why:
            //     A packet before the origin can only be priming audio, which has no
            //     audible frames or lies before track time zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const start = max(0n, packet.startFrame - origin);
            // ```
            let start = packet.start_frame.saturating_sub(origin);
            // What:
            //     `packet.decoded_frames - packet.trim_start - packet.trim_end` subtracts
            //     both non-overlapping trims from the full decoded frame count in `u32`.
            // Why:
            //     The remaining frames are the packet's audible contribution; pre-skip and
            //     end padding have already been folded into the packet trims by the reader.
            let frames = packet.decoded_frames - packet.trim_start - packet.trim_end;
            // What:
            //     `if frames == 0` checks whether this packet contributes no audible frames.
            // Why:
            //     A packet wholly inside pre-skip or padding only advances decoder history
            //     and must not be offered to the caller; keep reading.
            if frames == 0 {
                continue;
            }
            // What:
            //     `if let Some(target) = self.requested` checks whether a seek target
            //     is waiting; then `target >= start.saturating_add(u64::from(frames))`
            //     tests whether this packet ends at or before the target.
            // Why:
            //     Packets before the requested position still build decoder history
            //     but must not be returned, so the loop skips them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.requested !== undefined && target >= start + BigInt(frames)) continue;
            // ```
            if let Some(target) = self.requested {
                // Skip this packet when the requested frame lies after its end.
                if target >= start.saturating_add(u64::from(frames)) {
                    continue;
                }
            }
            // What:
            //     `Some(Span { ... })` stores the packet's audible range in the
            //     optional `last` field; `packet.trim_start as usize` narrows the
            //     front trim for slice arithmetic and `frames as usize` the kept count.
            // Why:
            //     `next_chunk` needs the offset into the shared decoder buffer and the
            //     frame range relative to the track to copy exactly the audible samples.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.last = { start, offset: packet.trimStart, frames };
            // this.pending = true;
            // return;
            // ```
            self.last = Some(Span {
                start,
                offset: packet.trim_start as usize,
                frames: frames as usize,
            });
            // Mark that this decoded span is waiting to be returned.
            self.pending = true;
            // Stop walking; the next `next_chunk` will return this packet's samples.
            return Ok(());
        }
        // What:
        //     At end of stream, `self.reader.duration(false)?` asks the container
        //     for a known duration without a tail read; `.or(self.duration)` keeps the
        //     previous value when the call returns `None`.
        // Why:
        //     Reading through a growing file to its end may reveal its exact length,
        //     and an already known duration must not be lost.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.duration = this.reader.duration(false) ?? this.duration;
        // ```
        self.duration = self.reader.duration(false)?.or(self.duration);
        // `Ok(())` reports normal end of stream with no packet pending.
        return Ok(());
    }

    /// What:
    ///     Return the requested part of a packet,
    ///     or an empty vector at EOF.
    ///     `self` borrows playback mutably and the return value is owned interleaved `f32` samples.
    /// Why:
    ///     The sample slice stays available until the next decode for short seeks,
    ///     and each call copies only the audible range the listener hears.
    ///
    /// In TypeScript,
    /// `return samples.slice(first * channels, end * channels)`.
    ///
    /// # Errors
    /// Propagates container and decoder errors from `advance`.
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        // What:
        //     `if !self.pending` means no decoded span is waiting, so `advance`
        //     must walk to the next audible packet before delivery.
        // Why:
        //     Sequential playback advances one packet per `next_chunk` call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.pending) this.advance();
        // ```
        if !self.pending {
            self.advance()?;
        }
        // What:
        //     `if !self.pending` after `advance` means end of stream was reached
        //     without finding an audible packet.
        // Why:
        //     The player expects an empty chunk to mark normal end of track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.pending) return new Float32Array();
        // ```
        if !self.pending {
            return Ok(Vec::new());
        }
        // What:
        //     `let Some(span) = self.last else` extracts the decoded span or
        //     returns an empty chunk when no span exists, though `pending` implies one.
        // Why:
        //     The span holds the buffer offset and frame range to copy.
        let Some(span) = self.last else {
            return Ok(Vec::new());
        };
        // Clear pending now that this packet's samples are about to be copied.
        self.pending = false;
        // What:
        //     `self.requested.take()` removes the optional seek target, leaving `None`;
        //     `.unwrap_or_default()` yields zero when absent; `.saturating_sub(span.start)`
        //     subtracts this packet's start and clamps at zero.
        // Why:
        //     A seek target that falls inside this packet trims its leading frames;
        //     a target at or before the span start trims nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const requested = this.requested; this.requested = undefined;
        // const skipped = Math.max(0n, (requested ?? 0n) - span.start);
        // ```
        let skipped = self
            .requested
            .take()
            .unwrap_or_default()
            .saturating_sub(span.start);
        // What:
        //     `first` and `end` are frame indices into the decoder buffer:
        //     `span.offset` skips the packet's own front trim, `skipped` skips frames
        //     before the seek target, and `span.frames` bounds the audible end.
        //     `skipped as usize` narrows the seek offset for indexing.
        // Why:
        //     Multiplying by the channel count converts frames to interleaved sample indices.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = span.offset + Number(skipped);
        // const end = span.offset + span.frames;
        // ```
        let first = span.offset + skipped as usize;
        let end = span.offset + span.frames;
        // Channel width for sample-index slicing.
        let channels = usize::from(self.channels());
        // What:
        //     `self.decoder.samples[first * channels..end * channels]` borrows the
        //     audible sample range from the reusable buffer, and `.to_vec()` copies
        //     it into an owned vector.
        // Why:
        //     The next decode overwrites the shared buffer, so the returned chunk must own its samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.decoder.samples.slice(first * channels, end * channels);
        // ```
        return Ok(self.decoder.samples[first * channels..end * channels].to_vec());
    }

    /// What:
    ///     Request a position relative to the start of the audible track.
    ///     `seconds` is the requested position in seconds,
    ///     and the return value is `()` on success.
    /// Why:
    ///     RFC 7845 section 4.6 requires 80 ms of prediction history on a jump.
    ///     Going forward by less than that is cheaper with the current decoder state,
    ///     and a target inside the just-decoded packet needs no new container read.
    ///
    /// In TypeScript,
    /// `reader.seek(Math.max(0, requested - preRoll))`.
    ///
    /// # Errors
    /// Propagates non-finite input errors,
    /// container seek errors and decoder history errors.
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        // What:
        //     `!seconds.is_finite()` rejects NaN and both infinities.
        // Why:
        //     A nonfinite time cannot be converted to a frame position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!Number.isFinite(seconds)) throw invalidInput("non-finite Opus seek position");
        // ```
        if !seconds.is_finite() {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "non-finite Opus seek position",
            ));
        }
        // What:
        //     `seconds * f64::from(opus::RATE)` converts time to frames at 48 kHz,
        //     `.round()` rounds to the nearest frame, and `as u64` saturates negative
        //     values at zero and huge values at `u64::MAX`.
        // Why:
        //     Both players pass seconds but the packet clock counts frames,
        //     and a negative seek clamps to track start as the player tests expect.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = BigInt(Math.max(0, Math.round(seconds * RATE)));
        // ```
        let target = (seconds * f64::from(opus::RATE)).round() as u64;
        // What:
        //     `history` is the 80 ms pre-roll from RFC 7845 section 4.6 as `u64` frames.
        // Why:
        //     A decoder jump must decode this much history before the target frame
        //     to rebuild its predictors.
        let history = u64::from(PRE_ROLL_SAMPLES_48K);
        // What:
        //     `if let Some(last) = self.last` checks whether a decoded span exists
        //     in the shared buffer; `end` is the frame just past its audible range.
        //     The condition `target >= last.start && target <= end + history`
        //     detects a target reachable from the current decoder state without a container seek.
        // Why:
        //     A rewind inside the current packet or a short forward jump within the
        //     pre-roll window can reuse the decoder's existing prediction history.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.last !== undefined) {
        //   const end = this.last.start + BigInt(this.last.frames);
        //   if (target >= this.last.start && target <= end + history) {
        //     this.pending = target < end;
        //     this.requested = target;
        //     return;
        //   }
        // }
        // ```
        if let Some(last) = self.last {
            // Frame just past this span's last audible frame.
            let end = last.start.saturating_add(last.frames as u64);
            // Reuse the decoder buffer when the target lies in or shortly after this span.
            if target >= last.start && target <= end.saturating_add(history) {
                // If the target lies before the span end, keep this packet pending for trimming;
                // a target at or after the end lets the next chunk advance to a new packet.
                self.pending = target < end;
                // Remember the seek target for trimming or skipping by the packet walk.
                self.requested = Some(target);
                // `Ok(())` reports that no container seek is needed.
                return Ok(());
            }
        }
        // What:
        //     `reachable` clamps the target to the known duration when present,
        //     so a seek past the end still positions at the end for EOF.
        //     The `match self.duration` yields `target.min(end)` or the unclamped target.
        // Why:
        //     The container seek takes a frame inside the stream, and the caller's
        //     recorded request keeps the original target so EOF is returned beyond it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reachable = this.duration === undefined ? target : Math.min(target, this.duration);
        // ```
        let reachable = match self.duration {
            // Clamp to the known audible end.
            Some(end) => target.min(end),
            // With no known end, use the requested frame as is.
            None => target,
        };
        // What:
        //     `reachable.saturating_sub(history)` moves that much pre-roll before
        //     the clamped target, clamping at zero at track start.
        //     `self.reader.seek(...)?` moves the active container reader there.
        // Why:
        //     The container stops at a packet before the target, then `advance`
        //     decodes through pre-roll packets to build the same predictor state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.reader.seek(max(0n, reachable - history));
        // ```
        self.reader.seek(reachable.saturating_sub(history))?;
        // Discard the old decoder prediction history before decoding from the new position.
        self.decoder.reset();
        // Forget the old shared buffer span; its samples belong to the old position.
        self.last = None;
        // No packet is pending after the jump until `advance` finds one.
        self.pending = false;
        // Record the caller's exact target, even when the container seek clamped it.
        self.requested = Some(target);
        // `Ok(())` reports that the next chunk will start at the requested frame.
        return Ok(());
    }
}

/// What:
///     The `tests` module in `opus_playback_tests.rs` holds position,
///     seek and held-source tests.
/// Why:
///     Tests stay out of the shipped module while the package rule requires them beside their code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './opus_playback_tests.ts';
/// ```
#[cfg(test)]
#[path = "opus_playback_tests.rs"]
mod tests;
