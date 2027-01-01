// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     The WAVE playback route shared by both players.
//!     It probes a WAVE source,
//!     claims it only after its first packet decodes,
//!     and then streams or seeks through it in the original rate and channel order.
//! Why:
//!     Packet sizing follows FFmpeg n9.1 `ff_pcm_default_packet_size` in `libavformat/pcm.c`,
//!     copyright 2003 Fabrice Bellard,
//!     LGPL 2.1 or later.
//!     A playback probe also verifies that the first packet actually decodes,
//!     so another reader gets the untouched source when WAVE does not play it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type WaveProbe<R> = { ready: WavePlayback<R> } | { other: R };
//! export class WavePlayback<R> {
//!   static open(input: R, seekable: boolean): WaveProbe<R>;
//!   nextChunk(): Float32Array;
//!   seekSeconds(seconds: number): void;
//! }
//! ```

/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path used as `io::Result` and `io::Error`,
///     `ErrorKind` names the broad error category behind an error,
///     and `Read` and `Seek` are the standard traits for reading bytes and moving a cursor.
/// Why:
///     Both players supply their own source with their own cancellation and read-ahead policy,
///     and a failed probe must tell a bad file from a drive error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an interface with read(), seek() and an Error with a kind.
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `WaveReader` is the checked WAVE stream reader in `wave.rs`,
///     `format::Encoding` is the sample encoding enum in `wave_format.rs`,
///     and `header` is the chunk walker in `wave_header.rs`.
/// Why:
///     Playback builds on the reader's checked header and asks the encoding enum
///     which sample layout a block has before choosing its packet size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WaveReader } from './wave.ts';
/// import { Encoding } from './wave_format.ts';
/// import * as header from './wave_header.ts';
/// ```
use super::{
    WaveReader,
    format::Encoding,
    header,
};

/// What:
///     `WaveProbe<R>` is the result of probing a source for WAVE playback.
///     The generic `R` is the source type the caller supplied,
///     and the two variants own either the playable stream or the original input,
///     never both.
/// Why:
///     Neither app has to reopen a file or lose bytes on the fallback path.
///     An enum is Rust's tagged union (its sibling is a class hierarchy or a TS union of object types),
///     and it is chosen here so the type system tracks which owner holds the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaveProbe<R> = { kind: 'ready'; stream: WavePlayback<R> } | { kind: 'other'; input: R };
/// ```
pub enum WaveProbe<R> {
    /// What:
    ///     `Ready(WavePlayback<R>)` is the variant carrying a playable stream
    ///     whose first block of audio was already decoded.
    /// Why:
    ///     The probe has verified the header and the first samples before claiming the file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'ready'; stream: WavePlayback<R> }
    /// ```
    Ready(
        /// The playable stream that owns the source.
        WavePlayback<R>,
    ),
    /// What:
    ///     `Other(R)` is the variant carrying the original untouched source.
    /// Why:
    ///     A non-seekable input,
    ///     an unsupported file or a short header can be handed to the next decoder directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'other'; input: R }
    /// ```
    Other(
        /// The original source,
        /// rewound and unused.
        R,
    ),
}

/// What:
///     `WavePlayback<R>` is a WAVE stream whose first block was verified before selecting this decoder.
///     It owns the reader,
///     the prefetched first block and the whole-frame count read per call.
/// Why:
///     The test probe delivers the first block once,
///     then reads fresh blocks until the end,
///     and seeking discards the prefetched block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WavePlayback<R> { reader: WaveReader<R>; first?: Float32Array; block: number }
/// ```
pub struct WavePlayback<R> {
    /// What:
    ///     `reader` is the checked WAVE reader owning the source and its current position.
    /// Why:
    ///     Every read and seek after the probe goes through the reader's checked bounds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reader: WaveReader<R>;
    /// ```
    reader: WaveReader<R>,
    /// What:
    ///     `first: Option<Vec<f32>>` holds the prefetched first block,
    ///     consumed exactly once or dropped on seek.
    ///     `Option<T>` is Rust's `T | undefined`;
    ///     its sibling `Result<T, E>` carries an error instead of absence,
    ///     and `None` here simply means no block is waiting.
    ///     `Vec<f32>` is an owned list of floats (its siblings `&[f32]` and `[f32; N]` borrow or fix the length).
    /// Why:
    ///     The probe decodes the first block to verify the file,
    ///     and that work must not be repeated on the first playback call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// first?: Float32Array;
    /// ```
    first: Option<Vec<f32>>,
    /// What:
    ///     `block: usize` is the number of whole frames requested from the reader at a time.
    ///     `usize` indexes and sizes buffers in this crate (its siblings `u32` and `u64` would need casts);
    ///     it is chosen because `read_frames` takes a frame count of that type.
    /// Why:
    ///     Reading ten blocks per second follows FFmpeg's target,
    ///     and a fixed block size bounds each read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// block: number;
    /// ```
    block: usize,
}

/// What:
///     The `impl WaveProbe<R>` block holds the probe that decides whether WAVE claims a source.
/// Why:
///     The shared probe calls it before choosing a container,
///     and a refusal returns the handle untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // static open(...) on WaveProbe
/// ```
impl<R: Read + Seek> WaveProbe<R> {
    /// What:
    ///     `open` probes a seekable source for WAVE playback.
    ///     `mut input: R` takes ownership of the source mutably,
    ///     and `seekable: bool` says whether the caller allows probing through seeking.
    ///     Returns `Ok(WaveProbe<R>)` or a drive error from `io::Result`.
    /// Why:
    ///     A non-seekable input passes through untouched.
    ///     Unsupported formats and incomplete headers rewind before fallback.
    ///     Drive errors propagate so cancellation still reaches the player.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(input: R, seekable: boolean): WaveProbe<R> {
    ///   if (!seekable) return { kind: 'other', input };
    ///   // parse header, compute block size, decode first block
    /// }
    /// ```
    pub fn open(
        mut input: R,
        seekable: bool,
    ) -> io::Result<Self> {
        // A non-seekable source cannot be rewound for another reader, so leave it alone.
        if !seekable {
            return Ok(Self::Other(input));
        }
        // What:
        //     `input.stream_position()?` asks the source for its current byte offset.
        //     `?` returns early on a seek error.
        // Why:
        //     If WAVE declines the file, the handle must be rewound to this exact origin for the next reader.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const origin = input.streamPosition();
        // ```
        let origin = input.stream_position()?;
        // What:
        //     `let parsed = match header::read_header(&mut input, origin, false) { ... };` parses the WAVE chunks.
        //     `&mut input` lends the source mutably to the header reader so it can advance the cursor,
        //     and `false` means the header reader does not require the file's total length.
        //     The match arms accept a header with at least one frame,
        //     rethrow a drive error,
        //     and rewind and return `Other(input)` for unsupported,
        //     invalid or short files.
        // Why:
        //     A failed read or cancellation must reach the player instead of triggering a retry,
        //     while bad WAVE data is another reader's chance.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parsed = header.readHeader(input, origin, false);
        // if (parsed.frames > 0) { ... } else if (isDriveError(parsed.error)) throw parsed.error;
        // else { input.seek(origin); return { kind: 'other', input }; }
        // ```
        let parsed = match header::read_header(&mut input, origin, false) {
            Ok(found) if found.frames > 0 => found,
            Err(error)
                if !matches!(
                    error.kind(),
                    ErrorKind::Unsupported | ErrorKind::InvalidData | ErrorKind::UnexpectedEof
                ) =>
            {
                return Err(error);
            }
            _ => {
                // Rewind the strictly consumed header bytes before giving the source back.
                input.seek(SeekFrom::Start(origin))?;
                // What:
                //     `Ok(Self::Other(input))` wraps the returned source in the `Other` variant and the success result.
                // Why:
                //     The next reader receives the source at its original offset.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: 'other', input };
                // ```
                return Ok(Self::Other(input));
            }
        };
        // What:
        //     `WaveReader::from_header(input, parsed)` builds the reader from the checked header
        //     without allocating or decoding yet.
        // Why:
        //     The probe is about to decode its first block, which needs the reader's buffers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reader = WaveReader.fromHeader(input, parsed);
        // ```
        let mut reader = WaveReader::from_header(input, parsed);
        /// What:
        ///     `PACKETS_PER_SECOND` is FFmpeg's target packet rate of ten blocks per second.
        ///     `u32` matches the sample rate type it divides.
        /// Why:
        ///     The packet size is derived from the rate so a song streams in evenly sized blocks.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const PACKETS_PER_SECOND = 10;
        /// ```
        const PACKETS_PER_SECOND: u32 = 10;
        // What:
        //     `(reader.rate() / PACKETS_PER_SECOND).max(1)` is the target frame count per block,
        //     at least one frame even for a very low sample rate.
        //     `.max(1)` returns the larger of the two.
        // Why:
        //     FFmpeg's `PCM_DEMUX_TARGET_FPS` divides the rate by ten before rounding down to a power of two.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frames = Math.max(1, Math.floor(reader.rate() / 10));
        // ```
        let frames = (reader.rate() / PACKETS_PER_SECOND).max(1);
        // What:
        //     `let block = match reader.header.format.encoding { ... };` picks the block size:
        //     an ADPCM layout's own frame count,
        //     the G.711 packet frame count bounded by the reader's byte limit,
        //     or the largest power of two not above the target frames,
        //     bounded by the same limit.
        //     `Encoding::Adpcm(layout)` destructures the layout payload,
        //     `1_usize << frames.ilog2()` rounds the target down to a power of two,
        //     and `.min(reader.block_limit())` keeps the read within one block of the widest legal layout.
        // Why:
        //     A compressed ADPCM block is the smallest independently decodable input,
        //     G.711 keeps the previous player's packet size,
        //     and PCM rounds to a power of two as FFmpeg does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const block = encoding.adpcm ? layout.frames
        //   : encoding.g711 ? Math.min(PACKET_FRAMES, reader.blockLimit())
        //   : Math.min(2 ** Math.floor(Math.log2(frames)), reader.blockLimit());
        // ```
        let block = match reader.header.format.encoding {
            // A compressed block is the smallest independently decodable input.
            Encoding::Adpcm(layout) => usize::from(layout.frames),
            // G.711 keeps the shared packet size, within the reader's byte bound.
            Encoding::ALaw | Encoding::MuLaw => {
                (crate::pcm::PACKET_FRAMES as usize).min(reader.block_limit())
            }
            // PCM rounds the target count down to a power of two, within the byte bound.
            _ => (1_usize << frames.ilog2()).min(reader.block_limit()),
        };
        // What:
        //     `let first = Some(reader.read_frames(block)?);` decodes the first block now.
        //     `?` propagates a decode or read error,
        //     and `Some(...)` wraps the block as the prefetched first chunk.
        // Why:
        //     The probe promises a verified first packet;
        //     a file that cannot decode its first block must be refused and rewound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = reader.readFrames(block);
        // ```
        let first = Some(reader.read_frames(block)?);
        // What:
        //     `Ok(Self::Ready(WavePlayback { reader, first, block }))` wraps the finished stream.
        //     `first` is shorthand field initialization (the local has the field's name),
        //     and `reader` moves the reader into the stream.
        // Why:
        //     The source is now owned by the playable stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'ready', stream: { reader, first, block } };
        // ```
        return Ok(Self::Ready(WavePlayback {
            reader,
            first,
            block,
        }));
    }
}

/// What:
///     The `impl WavePlayback<R>` block holds playback in the original sample rate and channel order.
/// Why:
///     Both players call these methods on the `Track::Wave` variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on WavePlayback
/// ```
impl<R: Read + Seek> WavePlayback<R> {
    /// What:
    ///     `reader` borrows the checked reader without changing the stream's position.
    ///     The returned `&WaveReader<R>` is a shared borrow living as long as `self`.
    /// Why:
    ///     Hosts read the sample rate,
    ///     channel count and source freshness through the reader while playing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reader(): WaveReader<R> { return this.reader; }
    /// ```
    pub fn reader(&self) -> &WaveReader<R> {
        return &self.reader;
    }

    /// What:
    ///     `duration_secs` returns the duration of the PCM data on the source clock,
    ///     which is total frames divided by the sample rate.
    /// Why:
    ///     The player shows the length and seeks relative to it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSecs(): number { return this.reader.frames() / this.reader.rate(); }
    /// ```
    pub fn duration_secs(&self) -> f64 {
        return self.reader.frames() as f64 / f64::from(self.reader.rate());
    }

    /// What:
    ///     `largest_packet_bytes` returns the byte size of one full playback block,
    ///     used by the desktop player to size its read-ahead window on a slow drive.
    /// Why:
    ///     A held file's read-ahead must not wait for more bytes than one block needs,
    ///     and a compressed format's block holds `frames_per_block` audio frames.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// largestPacketBytes(): number {
    ///   return this.block * format.frameBytes / format.framesPerBlock();
    /// }
    /// ```
    pub fn largest_packet_bytes(&self) -> u64 {
        // Borrow the checked format fields for this calculation.
        let format = &self.reader.header.format;
        // `self.block as u64` widens the frame count; `u64::from(format.frame_bytes)` widens the byte width.
        return self.block as u64 * u64::from(format.frame_bytes) / format.frames_per_block();
    }

    /// What:
    ///     `next_chunk` delivers the checked first packet once and then reads fresh blocks until EOF.
    ///     An empty vector marks clean end of audio.
    /// Why:
    ///     The probe decoded the first block already,
    ///     and handing it out here avoids decoding the same bytes twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): Float32Array {
    ///   if (this.first !== undefined) { const block = this.first; this.first = undefined; return block; }
    ///   return this.reader.readFrames(this.block);
    /// }
    /// ```
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        // What:
        //     `if let Some(first) = self.first.take() { return Ok(first); }` returns the prefetched block once.
        //     `.take()` moves the value out and leaves `None` in its place,
        //     so the next call reads fresh frames.
        // Why:
        //     The first block is delivered exactly once,
        //     and a seek clears it so playback continues from the new position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.first !== undefined) { const block = this.first; this.first = undefined; return block; }
        // ```
        if let Some(first) = self.first.take() {
            return Ok(first);
        }
        // Read one fresh block of whole frames.
        return self.reader.read_frames(self.block);
    }

    /// What:
    ///     `seek_seconds` moves playback to the nearest whole frame using the players' place-of rounding.
    ///     `seconds: f64` is the requested time in seconds.
    /// Why:
    ///     The player asks for a time in seconds,
    ///     and the WAVE stream can only start a read at a whole frame.
    ///     Floating-point casts to `u64` map negative values and NaN to the start,
    ///     and the reader clamps past-the-end positions to EOF.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekSeconds(seconds: number): void {
    ///   const frame = Math.trunc(seconds * this.reader.rate()); // Rust casts saturate and round to zero
    ///   this.reader.seekToFrame(frame);
    ///   this.first = undefined;
    /// }
    /// ```
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        // What:
        //     `(seconds * f64::from(self.reader.rate())).round() as u64` converts seconds to a rounded frame number.
        //     `f64::from(...)` widens the 32-bit rate to double precision,
        //     `.round()` rounds to the nearest integer,
        //     and `as u64` saturates negative and NaN values to zero.
        // Why:
        //     Both players round the requested position to the nearest whole frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frame = Math.trunc(seconds * this.reader.rate());
        // ```
        let frame = (seconds * f64::from(self.reader.rate())).round() as u64;
        // Move the reader to that frame, clamped to the audio length.
        self.reader.seek_to_frame(frame)?;
        // Drop the prefetched first block so the next call reads from the new position.
        self.first = None;
        // The reader accepted the seek.
        return Ok(());
    }
}
