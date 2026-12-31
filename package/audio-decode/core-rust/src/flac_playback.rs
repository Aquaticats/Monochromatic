// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Stateful native FLAC playback over an existing source handle.
//!     The probe checks the marker,
//!     metadata and the first complete frame;
//!     the playback cursor then hands out decoded blocks and seeks by seconds.
//! Why:
//!     Both players need one route from a probed file to sample-exact playback,
//!     and checked frame numbers supply sample positions for both indexed and unindexed seeks.
//!     Ported on 2026-12-31 from FFmpeg n9.1 `libavformat/flacdec.c`,
//!     copyright (c) 2001 Fabrice Bellard.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class FlacPlayback<R extends ReadSeek> {
//!   static probe(input: R, seekable: boolean): FlacProbe<R>;
//!   nextChunk(): Float32Array;
//!   seekSeconds(seconds: number): void;
//! }
//! ```

/// What:
///     `super` names the parent `flac` module.
///     From it this file takes `bits::invalid`,
///     the error builder for corrupt FLAC data;
///     from `metadata`,
///     the module itself for `metadata::read`,
///     `Boundary` for a known frame offset and sample,
///     and `Metadata` for the checked stream metadata;
///     and from `window`,
///     `Window`,
///     the reusable compressed-byte reader.
/// Why:
///     Both players follow the same route from a probed file to sample-exact playback,
///     and the window keeps partial reads without changing accepted sample values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { invalid } from './flac_bits.ts';
/// import * as metadata from './flac_metadata.ts';
/// import { type Boundary, type Metadata } from './flac_metadata.ts';
/// import { Window } from './flac_window.ts';
/// ```
use super::{
    bits::invalid,
    metadata::{
        self,
        Boundary,
        Metadata,
    },
    window::Window,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`,
///     `ErrorKind` names the broad error category behind an `io::Error`,
///     `Read` and `Seek` are the source traits,
///     and `SeekFrom` names a cursor target.
/// Why:
///     The generic input can be a file,
///     a held reader or another seekable source,
///     and failed probes must return the original handle with its original position.
///     In TS a source would expose async `read()` and `seek()` and thrown errors would carry a `kind`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an async file handle with seek(), and a thrown Error with a `kind` property.
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `FlacProbe<R>` is either a verified FLAC playback cursor
///     or the original input for another reader to try.
/// Why:
///     A `fLaC` signature alone cannot establish that the first audio block is playable,
///     so the probe either primes the first frame or gives the handle back unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FlacProbe<R> = { ready: FlacPlayback<R> } | { other: R };
/// ```
pub enum FlacProbe<R> {
    /// What:
    ///     `Ready(FlacPlayback<R>)` carries a primed playback cursor whose first frame passed the header and CRC checks.
    /// Why:
    ///     Playback needs the first decoded block already in hand so a held source can start without a second seek.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { ready: playback }
    /// ```
    Ready(
        /// The primed native FLAC playback cursor.
        FlacPlayback<R>,
    ),
    /// What:
    ///     `Other(R)` carries the untouched original handle back to the caller.
    /// Why:
    ///     No playback claim was made,
    ///     and the input must still be usable by another format reader.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { other: input }
    /// ```
    Other(
        /// The original source handle,
        /// rewound to its starting offset.
        R,
    ),
}

/// What:
///     `FlacPlayback<R>` is one playback cursor and at most one decoded block of samples.
///     `input` owns the source;
///     `info` holds track timing and the optional seek-table location;
///     `window` holds unconsumed compressed bytes and the current absolute position;
///     `next` is the first sample of the following physical block;
///     `wanted` is the first audible sample after a seek;
///     `first` retains the verified audio from the opening probe;
///     and `ended` says the declared count or a valid physical EOF has been reached.
/// Why:
///     The player calls `next_chunk` until it returns an empty block and calls `seek_seconds` between,
///     so the cursor must remember where both the compressed stream and the audible target stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FlacPlayback<R> {
///   private input: R;
///   private info: Metadata;
///   private window: Window;
///   private next = 0n;
///   private wanted = 0n;
///   private first: Float32Array | undefined;
///   private ended = false;
/// }
/// ```
pub struct FlacPlayback<R> {
    /// The same source passed to the probe.
    input: R,
    /// Track timing and optional seek-table location.
    info: Metadata,
    /// Unconsumed input and the current absolute compressed position.
    window: Window,
    /// First sample of the following physical block.
    next: u64,
    /// First audible sample after a seek.
    wanted: u64,
    /// Verified audio retained by the opening probe.
    first: Option<Vec<f32>>,
    /// Whether the declared count or a valid physical EOF has been reached.
    ended: bool,
}

/// What:
///     The `impl<R: Read + Seek> FlacProbe<R>` block holds the fallible open operation
///     that validates one native FLAC stream without consuming a nonseekable input.
/// Why:
///     The shared probe calls this with the handle positioned at the `fLaC` marker,
///     and needs either a ready cursor or the same handle rewound for another reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on FlacProbe.
/// ```
impl<R: Read + Seek> FlacProbe<R> {
    /// What:
    ///     `open` checks whether the input can seek,
    ///     records its starting offset,
    ///     and tries to prepare the native marker,
    ///     metadata and first complete block without probing file length.
    ///     Invalid or unsupported bytes rewind to the starting offset and return `Other`.
    /// Why:
    ///     A forward-only pipe cannot be rewound for fallback,
    ///     and a held file must not seek to its end before first sound.
    ///     Storage and seek errors propagate instead of being mistaken for another format.
    ///
    /// # Errors
    ///
    /// Storage and seek errors propagate,
    /// including cancellation while waiting for bytes.
    /// Invalid or unsupported bytes rewind for fallback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async open(input: R, seekable: boolean): Promise<FlacProbe<R>> {
    ///   if (!seekable) return { other: input };
    ///   const origin = await input.position();
    ///   try {
    ///     const [info, window, first, next] = await prepare(input, origin);
    ///     return { ready: new FlacPlayback(input, info, window, first, next) };
    ///   } catch (error) {
    ///     if (isFallbackFormatError(error)) { await input.seek(origin); return { other: input }; }
    ///     throw error;
    ///   }
    /// }
    /// ```
    pub fn open(
        mut input: R,
        seekable: bool,
    ) -> io::Result<Self> {
        if !seekable {
            // A nonseekable input is left untouched for another reader.
            return Ok(Self::Other(input));
        }
        // An embedded stream can start at a nonzero position.
        let origin = input.stream_position()?;
        // What:
        //     `match prepare(&mut input, origin)` borrows the input for the whole probe attempt.
        //     `Ok((info, window, first, next))` destructures the four prepared values.
        //     The guarded error arm catches the three format errors that mean "not a playable FLAC",
        //     and the last arm propagates every other error.
        // Why:
        //     Borrowing the handle lets a declined probe rewind the same value and hand it back,
        //     while a real device error must not turn into a different format attempt.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { ... } catch (error) {
        //   if (['Unsupported', 'InvalidData', 'UnexpectedEof'].includes(error.kind)) {
        //     await input.seek(origin);
        //     return { other: input };
        //   }
        //   throw error;
        // }
        // ```
        match prepare(&mut input, origin) {
            Ok((info, window, first, next)) => {
                // What:
                //     `Self::Ready(FlacPlayback { ... })` wraps the constructed playback cursor
                //     in the ready enum variant.
                //     `first: Some(first)` turns the decoded first block into a present `Option`,
                //     and `wanted: 0` starts playback at the first sample.
                // Why:
                //     The probe already decoded the first block,
                //     so storing it avoids decoding it twice on the first `next_chunk` call.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { ready: { input, info, window, first, next, wanted: 0n, ended: false } };
                // ```
                return Ok(Self::Ready(FlacPlayback {
                    input,
                    info,
                    window,
                    first: Some(first),
                    next,
                    wanted: 0,
                    ended: false,
                }));
            }
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::Unsupported | ErrorKind::InvalidData | ErrorKind::UnexpectedEof
                ) =>
            {
                // Restore the probe's starting position before returning the handle.
                input.seek(SeekFrom::Start(origin))?;
                return Ok(Self::Other(input));
            }
            // A cancellation or real drive error propagates without trying another reader.
            Err(error) => return Err(error),
        }
    }
}

/// What:
///     `prepare` borrows the input for the entire probe attempt and reads the FLAC marker,
///     metadata and first complete frame,
///     returning the metadata,
///     window,
///     decoded first block and the next sample position.
/// Why:
///     Borrowing the input keeps any unsupported format recoverable by the caller,
///     and priming one frame proves the header and frame checksum before playback claims the file.
///
/// # Errors
///
/// `metadata::read` and `window.frame` errors propagate,
/// including invalid data,
/// missing first frame,
/// and drive errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function prepare(input: R, origin: bigint): Promise<[Metadata, Window, Float32Array, bigint]>;
/// ```
fn prepare<R: Read + Seek>(
    input: &mut R,
    origin: u64,
) -> io::Result<(Metadata, Window, Vec<f32>, u64)> {
    // Read the marker, STREAMINFO and metadata block headers without touching audio.
    let info = metadata::read(input, origin)?;
    // Start the compressed-byte window at the first frame offset recorded in metadata.
    let mut window = Window::new(info);
    // Decode the first physical frame at sample zero;
    // `None` means no complete frame was present to validate.
    let Some((header, first)) = window.frame(input, info, 0)? else {
        // A native FLAC stream with no complete first frame is not playable.
        return Err(invalid("FLAC stream has no complete first frame"));
    };
    // Return the metadata, window, decoded block and the sample position after this frame.
    return Ok((info, window, first, u64::from(header.samples)));
}

/// What:
///     The `impl<R: Read + Seek> FlacPlayback<R>` block implements steady-state playback,
///     duration access and sample-accurate seeking independent of a container decoder.
/// Why:
///     The shared probe and both players need one cursor that tracks compressed bytes and audible samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on FlacPlayback.
/// ```
impl<R: Read + Seek> FlacPlayback<R> {
    /// What:
    ///     `rate` returns the stream's samples per second for each original channel.
    /// Why:
    ///     The output device and seconds-to-samples conversion use the STREAMINFO clock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate(): number { return this.info.stream.sampleRate; }
    /// ```
    pub fn rate(&self) -> u32 {
        return self.info.stream.sample_rate;
    }

    /// What:
    ///     `channels` returns the original number of interleaved samples per audio frame.
    /// Why:
    ///     The player lays out output channels and skips samples within a block with this count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { return this.info.stream.channels; }
    /// ```
    pub fn channels(&self) -> u16 {
        return self.info.stream.channels;
    }

    /// What:
    ///     `recover_duration` reads a missing STREAMINFO total from the final frame once the source is complete,
    ///     and accepts it only when it is at least the next expected sample.
    ///     Known totals and forward-only streams need nothing here.
    /// Why:
    ///     Reading the end while the file is held can stall first sound,
    ///     so recovery runs only when the caller knows the whole file is available.
    ///     It must not shorten a stream whose playback has already advanced past the measured end.
    ///
    /// # Errors
    ///
    /// A drive error from the bounded tail read propagates.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async recoverDuration(): Promise<void> {
    ///   if (this.info.stream.total === 0n) {
    ///     const frames = await framesInFile(this.info.stream, this.input, this.info.first);
    ///     if (frames !== undefined && frames >= this.next) this.info.stream.total = frames;
    ///   }
    /// }
    /// ```
    pub fn recover_duration(&mut self) -> io::Result<()> {
        if self.info.stream.total == 0
            && let Some(frames) = self
                .info
                .stream
                .frames_in_file(&mut self.input, self.info.first)?
            && frames >= self.next
        {
            // Adopt the measured total only when it does not contradict samples already promised.
            self.info.stream.total = frames;
        }
        return Ok(());
    }

    /// What:
    ///     `duration_secs` returns the STREAMINFO duration or the last established frame boundary in seconds.
    ///     Zero means the end is still unknown,
    ///     such as a held uncounted file before EOF.
    /// Why:
    ///     The control bar shows a length as soon as one is known without requiring an end seek.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSecs(): number { return Number(this.info.stream.total) / this.rate(); }
    /// ```
    pub fn duration_secs(&self) -> f64 {
        return self.info.stream.total as f64 / f64::from(self.rate());
    }

    /// What:
    ///     `largest_packet_bytes` returns the largest compressed frame size declared by STREAMINFO,
    ///     or zero when unknown.
    /// Why:
    ///     Read-ahead sizing and the buffered window use this maximum when the encoder recorded one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// largestPacketBytes(): bigint { return BigInt(this.info.largest); }
    /// ```
    pub fn largest_packet_bytes(&self) -> u64 {
        return self.info.largest as u64;
    }

    /// What:
    ///     `next_chunk` returns one interleaved block of decoded samples,
    ///     or an empty vector to signal end of stream.
    ///     The first block retained by the probe is handed out once,
    ///     seeking skips whole blocks before the wanted sample,
    ///     and a partial block is trimmed at its front when the seek target falls inside it.
    /// Why:
    ///     The host loop keeps calling until an empty block,
    ///     and slice-exact seeking must not return samples before the requested frame.
    ///
    /// # Errors
    ///
    /// Missing samples,
    /// corrupt frames and failed reads are errors even after a seek.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async nextChunk(): Promise<Float32Array> {
    ///   if (this.first !== undefined) { const block = this.first; this.first = undefined; return block; }
    ///   while (true) {
    ///     if (this.ended || (this.info.stream.total !== 0n && this.next === this.info.stream.total))
    ///       return new Float32Array(0);
    ///     const frame = await this.window.frame(this.input, this.info, this.next);
    ///     if (frame === undefined) { this.info.stream.total = this.next; this.ended = true; return new Float32Array(0); }
    ///     ...
    ///   }
    /// }
    /// ```
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        // The probe hands off the first frame once.
        // What:
        //     `self.first.take()` moves the `Option`'s value out and leaves `None` behind.
        //     `if let Some(first) = ...` runs only when a block was stored.
        // Why:
        //     The opening probe already decoded and cached the first block,
        //     and handing it out once avoids decoding it a second time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.first !== undefined) {
        //   const first = this.first;
        //   this.first = undefined;
        //   return first;
        // }
        // ```
        if let Some(first) = self.first.take() {
            return Ok(first);
        }
        loop {
            if self.ended || (self.info.stream.total != 0 && self.next == self.info.stream.total) {
                // A declared total reached or a recorded physical EOF means the stream is over.
                return Ok(Vec::new());
            }
            // What:
            //     `self.window.frame(...)?` returns `Option<(FrameHeader, Vec<f32>)>`.
            //     `let Some((header, mut samples)) = ... else { ... }` extracts the frame or runs
            //     the EOF arm.
            //     `mut samples` lets the front of the decoded block be drained below.
            // Why:
            //     An uncounted stream reports its end by returning `None` after a valid final frame,
            //     while a counted stream's missing block was already turned into an error by the window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const frame = await this.window.frame(this.input, this.info, this.next);
            // if (frame === undefined) {
            //   this.info.stream.total = this.next;
            //   this.ended = true;
            //   return new Float32Array(0);
            // }
            // const [header, samples] = frame;
            // ```
            let Some((header, mut samples)) =
                self.window.frame(&mut self.input, self.info, self.next)?
            else {
                // A pipe has no seekable tail.
                // Its final validated packet is sufficient to report the exact length after playback.
                self.info.stream.total = self.next;
                self.ended = true;
                return Ok(Vec::new());
            };
            let start = self.next;
            // Advance the next expected sample by this block's sample count.
            self.next += u64::from(header.samples);
            if self.next <= self.wanted {
                // A sparse index can land several complete blocks before the requested sound.
                continue;
            }
            // Drop whole frames at the front if the seek target lies inside this block.
            let drop_frames = self.wanted.saturating_sub(start);
            if drop_frames > 0 {
                // The target is inside this one block, so this conversion is bounded.
                let skip = drop_frames as usize * usize::from(self.channels());
                // What:
                //     `samples.drain(..skip)` removes the first `skip` interleaved samples in place.
                //     `as usize` narrows the bounded frame count for slice arithmetic,
                //     and `self.channels()` widens to interleaved sample count.
                // Why:
                //     The requested seek target starts partway into this decoded block,
                //     and the discarded front samples must not reach the sound device.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // samples = samples.subarray(skip);
                // ```
                samples.drain(..skip);
            }
            // Hand the remaining interleaved samples to the caller.
            return Ok(samples);
        }
    }

    /// What:
    ///     `anchor` locates the nearest whole frame at or before `target` using a verified seek-table entry
    ///     or a byte binary search bounded by the source end and the window's frame hint.
    ///     An anchor found by verification is not checked a second time after the search.
    ///     An unverified first-frame fallback gets one header check before returning.
    /// Why:
    ///     A FLAC seek table entry is only a hint until its address and sample number both validate,
    ///     and a byte seek can land inside a compressed frame.
    ///     This is the only path that may need the end of the source.
    ///
    /// # Errors
    ///
    /// Drive and seek errors propagate,
    /// while a source without end-seek support falls back to the lower known anchor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async anchor(target: bigint): Promise<Boundary> {
    ///   // try seek table, then binary search with window.find(), then verify the first frame if needed
    /// }
    /// ```
    fn anchor(
        &mut self,
        target: u64,
    ) -> io::Result<Boundary> {
        // The first frame always starts at sample zero and the audio byte offset from metadata.
        let first = Boundary {
            offset: self.info.first,
            sample: 0,
        };
        // Seeking to the start or inside the first block of a fixed-block stream needs no search.
        if target == 0
            || (self.info.stream.fixed_blocks && target < u64::from(self.info.stream.max_block))
        {
            return Ok(first);
        }
        let mut lower = first;
        // Track whether `lower` came from a validated header so it is not validated twice.
        let mut lower_verified = false;
        // What:
        //     `seek_point` returns an optional indexed boundary at or before `target`.
        //     The chained `if let ... && ... && let ...` requires a non-placeholder offset,
        //     a valid header at that exact offset found by `window.find`, and a matching sample number.
        // Why:
        //     The seek table is only a hint and its offsets may be stale or swapped,
        //     so playback verifies the frame header before trusting the jump.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const point = await this.info.seekPoint(this.input, target);
        // if (point && point.offset < 0xffffffffffffffffn) {
        //   const found = await this.window.find(this.input, this.info, point.offset, point.offset + 1n);
        //   if (found && found.sample === point.sample) {
        //     if (found.sample === target) return found;
        //     lower = found;
        //     lowerVerified = true;
        //   }
        // }
        // ```
        if let Some(point) = self.info.seek_point(&mut self.input, target)?
            && point.offset < u64::MAX
            && let Some(found) =
                self.window
                    .find(&mut self.input, self.info, point.offset, point.offset + 1)?
            && found.sample == point.sample
        {
            // An indexed anchor is already near the target when it covers that sample.
            if found.sample == target {
                return Ok(found);
            }
            lower = found;
            lower_verified = true;
        }
        // Some readers can seek to known absolute positions but cannot report a length.
        // What:
        //     `self.input.seek(SeekFrom::End(0))` seeks to the end and returns the file length.
        //     The `match` handles an unsupported end-seek by returning the current lower anchor,
        //     and propagates any other seek error.
        // Why:
        //     The binary search needs an upper byte bound,
        //     but a held or partial source may refuse an end seek and still support the indexed anchor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let upper: bigint;
        // try { upper = await this.input.seekFromEnd(0n); }
        // catch (error) {
        //   if (error.kind === 'Unsupported') return lower;
        //   throw error;
        // }
        // ```
        let mut upper = match self.input.seek(SeekFrom::End(0)) {
            Ok(end) => end,
            Err(error) if error.kind() == ErrorKind::Unsupported => return Ok(lower),
            Err(error) => return Err(error),
        };
        // Keep a known preceding boundary.
        // A trial can end inside a compressed frame.
        while upper.saturating_sub(lower.offset) > self.window.hint() as u64 {
            // Midpoint byte offset between the lower anchor and the current upper bound.
            let trial = lower.offset + (upper - lower.offset) / 2;
            // What:
            //     `window.find(..., trial, upper)?` searches this half for the first valid header.
            //     The guarded `Some(found) if ...` arm accepts only a sample strictly after `lower`
            //     and not past `target`.
            //     The `_` arm shrinks the upper bound to the trial.
            // Why:
            //     A valid header in the second half advances the lower bound towards the target,
            //     while no suitable header there means the boundary is earlier than the trial.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (upper - lower.offset > BigInt(this.window.hint())) {
            //   const trial = lower.offset + (upper - lower.offset) / 2n;
            //   const found = await this.window.find(this.input, this.info, trial, upper);
            //   if (found && found.sample > lower.sample && found.sample <= target) {
            //     lower = found;
            //     lowerVerified = true;
            //     if (lower.sample === target) break;
            //   } else upper = trial;
            // }
            // ```
            match self.window.find(&mut self.input, self.info, trial, upper)? {
                Some(found) if found.sample > lower.sample && found.sample <= target => {
                    lower = found;
                    lower_verified = true;
                    if lower.sample == target {
                        break;
                    }
                }
                // No suitable boundary in this half.
                // Keep the prior lower bound.
                _ => upper = trial,
            }
        }
        // Only an unverified first-frame boundary needs one header check after the search.
        if !lower_verified
            && let Some(found) =
                self.window
                    .find(&mut self.input, self.info, lower.offset, lower.offset + 1)?
            && found.sample == lower.sample
        {
            lower = found;
        }
        // Return the nearest validated preceding frame boundary.
        return Ok(lower);
    }

    /// What:
    ///     `seek_seconds` converts seconds to a rounded sample target,
    ///     clamps a target at or past the known total to the end marker,
    ///     and otherwise positions the window at the nearest preceding whole audio frame.
    ///     `wanted` records the exact target sample so the first block containing it is trimmed to start there.
    /// Why:
    ///     The same seconds-to-samples rule is used for the players' WAVE route,
    ///     and the player's scrubber must land on sample boundaries without decoding discarded blocks.
    ///
    /// # Errors
    ///
    /// A drive error during positioning is returned to the caller.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async seekSeconds(seconds: number): Promise<void> {
    ///   const wanted = BigInt(Math.round(seconds * this.rate()));
    ///   if (this.info.stream.total !== 0n && wanted >= this.info.stream.total) {
    ///     this.first = undefined; this.ended = true; return;
    ///   }
    ///   const anchor = await this.anchor(wanted);
    ///   await this.window.seek(this.input, anchor.offset);
    ///   this.first = undefined; this.ended = false;
    ///   this.next = anchor.sample; this.wanted = wanted;
    /// }
    /// ```
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        // Conversion saturates negative positions and NaN to zero.
        // What:
        //     `(seconds * f64::from(self.rate())).round()` computes the nearest sample target as a float,
        //     and `as u64` casts it to an unsigned integer.
        //     `f64::from` widens the 32-bit rate for float arithmetic.
        // Why:
        //     A seek in seconds lands on one whole sample,
        //     and Rust's float-to-integer cast saturates out-of-range values instead of wrapping.
        // Gotcha:
        //     `as` on a float saturates (negative and NaN become zero, infinity becomes the maximum),
        //     unlike TS's `BigInt(Math.round(...))`, which throws on NaN and infinity.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wanted = BigInt(Math.max(0, Math.round(seconds * this.rate())));
        // ```
        let wanted = (seconds * f64::from(self.rate())).round() as u64;
        let total = self.info.stream.total;
        if total != 0 && wanted >= total {
            // Seeking to or past a known end positions at EOF with no pending first block.
            self.first = None;
            self.ended = true;
            return Ok(());
        }
        // Find the nearest preceding frame and move the compressed window there.
        let anchor = self.anchor(wanted)?;
        self.window.seek(&mut self.input, anchor.offset)?;
        // A seek replaces the probe's retained first block and resets the playback cursor.
        self.first = None;
        self.ended = false;
        self.next = anchor.sample;
        self.wanted = wanted;
        return Ok(());
    }
}
