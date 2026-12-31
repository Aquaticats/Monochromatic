// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Sample-accurate Layer III seeks without assuming constant frame sizes.
//!     Unlike an approximate Xing percentage offset,
//!     a previous frame boundary identifies exactly which samples a decoder must discard after a seek.
//!     This module follows ISO/IEC 11172-3 Layer III `main_data_begin` and the prior player's accurate-seek behavior.
//!     It counts actual main-data bytes because headers and checksums cannot supply audio.
//! Why:
//!     MP3 frames can vary in size and can refer backward into earlier compressed main data,
//!     and the synthesis filter needs preceding samples before producing the requested sound.
//!     A seek therefore finds an earlier packet boundary,
//!     refills the bit reservoir from those earlier packets,
//!     and lets the decoder warm up its filter before presenting samples.
//!     This file holds the sparse byte index and the reservoir cache that both raw playback and container priming use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Index {
//!   static new(frames: Frames): Index {}
//!   remember(packet: bigint, offset: bigint): void {}
//!   locate(input: FileHandle, frames: Frames, wanted: bigint, reservoir: Reservoir, current?: bigint): bigint | undefined {}
//! }
//! export class Reservoir {
//!   retain(body: Uint8Array, limit: number): void {}
//!   decode(decoder: Mp3Decode, header: FrameHeader, side: Uint8Array, main: Uint8Array): Float32Array {}
//! }
//! ```

/// What:
///     `super::frames` is the parent `mp3` module's packet reader.
///     `Frames` owns the current frame buffer and byte offset,
///     and `main_start` returns the byte offset where compressed main data begins in a frame.
/// Why:
///     The same packet reader serves seeks and playback,
///     so both count skipped metadata and damaged bytes identically.
///     Importing these two names keeps the seek code independent of the frame buffer's internal fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Frames, mainStart } from "./mp3_frames.ts";
/// ```
use super::frames::{
    Frames,
    main_start,
};

/// What:
///     `rusty_mp3::frame::GRANULE_LINES` is the imported decoder’s constant 576,
///     the number of sample lines in one Layer III granule per channel.
///     `usize` is the constant’s type for array and line counts;
///     its sibling `u32` would need widening before multiplying by a frame count.
/// Why:
///     MPEG Layer III divides a packet into granules of 576 samples per channel,
///     and both the overlap and synthesis filter histories must be rebuilt before the target.
///     Multiplying by two gives the 1152-sample history target used to compute how many packets to decode first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node module defines this; it is the granule length inside src/vendor/rusty-mp3-decoder.
/// const GRANULE_LINES = 576;
/// ```
use rusty_mp3::frame::GRANULE_LINES;

/// What:
///     `rusty_mp3` is the repository’s adapted MPEG audio decoder crate.
///     `Mp3Decode` is its stateful Layer III decoder,
///     `header::FrameHeader` describes one validated frame,
///     and `header::MpegVersion` distinguishes MPEG-1 from MPEG-2 and 2.5.
/// Why:
///     The first decoded frame after a seek can refer to earlier compressed main data,
///     and this file supplies those exact bytes once without synthesizing discarded reference audio.
///     `MpegVersion::V1` selects the nine-bit `main_data_begin` pointer width from the eight-bit width of lower versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node module decodes MP3; the Rust crate in src/vendor/rusty-mp3-decoder supplies it.
/// type Mp3Decode = { decodeFrame(header: FrameHeader, side: Uint8Array, main: Uint8Array): Float32Array };
/// type MpegVersion = "V1" | "V2" | "V2_5";
/// ```
use rusty_mp3::{
    Mp3Decode,
    header::{
        FrameHeader,
        MpegVersion,
    },
};

/// What:
///     `std::io` is Rust’s standard input and output module.
///     `io` is the module itself,
///     used as `io::Result` and `io::Error`;
///     `BufReader` holds the caller’s buffered source so seek scanning and lookahead share one reader;
///     `Read` and `Seek` are the source traits `locate` requires.
/// Why:
///     A seek borrows the same reader for sequential packet scans and absolute seeks,
///     and an interruption must propagate to the host without opening the file again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: FileHandle supplies read, seek and position.
/// ```
use std::io::{
    self,
    BufReader,
    Read,
    Seek,
};

/// What:
///     `Index` holds packet boundaries discovered by decoding or seeking.
///     `stride` is the number of MPEG packets covering about one second at this sample rate,
///     rounded up,
///     and `offsets: Vec<u64>` holds the byte address of packet zero and every later indexed packet.
///     `Vec<u64>` is the growable integer list sibling of `&[u64]` and `[u64; N]`;
///     it is owned here and grows as playback observes new boundaries.
/// Why:
///     Keeping about one address per second means a second distant seek need not rescan the prefix,
///     while a long recording does not require an allocation for every packet.
///     `Vec` can grow to the observed number of checkpoints,
///     whereas `&[u64]` cannot own them and `[u64; N]` needs a compile-time length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Index = { stride: bigint; offsets: bigint[] };
/// ```
pub(super) struct Index {
    /// What:
    ///     `stride: u64` is the number of MPEG packets covering one second at this sample rate,
    ///     rounded up by `div_ceil`.
    ///     `u64` matches packet and offset counters;
    ///     its siblings `u32`,
    ///     `usize` and `i64` would overflow sooner,
    ///     vary by platform or be signed.
    /// Why:
    ///     Sparse checkpoints are stored every `stride` packets so memory stays roughly one entry per second.
    stride: u64,
    /// What:
    ///     `offsets: Vec<u64>` owns the absolute byte address for packet zero and subsequent checkpoint packets at multiples of `stride`.
    ///     Its siblings `&[u64]` and `[u64; N]` are the borrowed slice and fixed array explained on `Index`.
    /// Why:
    ///     `locate` binary-searches or indexes this list to jump near a requested packet without rescanning from the start.
    offsets: Vec<u64>,
}

/// What:
///     `Reservoir` holds a bounded suffix of the compressed main data preceding the next decoded frame.
///     `bytes: Vec<u8>` owns that suffix;
///     the sibling `&[u8]` would borrow bytes that a seek has already dropped,
///     and `[u8; N]` cannot hold a run-time-length suffix.
///     `#[derive(Default)]` generates an empty byte list for a fresh decoder or reset.
/// Why:
///     `main_data_begin` in a Layer III frame counts bytes of compressed audio only.
///     Restoring this suffix avoids decoding extra reference frames while preserving their exact byte alignment.
///     The vector can grow and shrink as packets are retained and consumed,
///     and it lives across calls until the first decoded frame uses and clears it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reservoir = { bytes: Uint8Array };
/// ```
#[derive(Default)]
pub(super) struct Reservoir {
    /// What:
    ///     `bytes: Vec<u8>` owns up to one full MPEG reservoir of preceding main data,
    ///     followed by one packet when stitching the two.
    ///     Its siblings `&[u8]` and `[u8; N]` are borrowed or fixed-length storage.
    /// Why:
    ///     A frame’s `main_data_begin` can address at most one reservoir capacity back,
    ///     so older bytes never need to be kept and the list stays bounded.
    bytes: Vec<u8>,
}

/// What:
///     The `impl Reservoir` block holds retaining prior main data and decoding the first warm-up frame with it.
/// Why:
///     Both raw file seeks and container packet priming need the same bounded suffix and the same pointer adjustment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Reservoir type.
/// ```
impl Reservoir {
    /// What:
    ///     `retain` appends the compressed main-data portion of a preceding packet to the reservoir,
    ///     dropping older bytes beyond the `limit` pointer range.
    ///     `body: &[u8]` borrows the packet’s main data read-only,
    ///     and `limit: usize` is the reservoir capacity in bytes.
    /// Why:
    ///     A later frame’s `main_data_begin` points only inside the last `limit` bytes,
    ///     so keeping older bytes would only waste memory and change the pointer alignment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// retain(body: Uint8Array, limit: number): void {
    ///   const tail = body.subarray(Math.max(0, body.length - limit));
    ///   const skip = Math.max(0, this.bytes.length + tail.length - limit);
    ///   this.bytes = concat(this.bytes.subarray(skip), tail);
    /// }
    /// ```
    pub(super) fn retain(
        &mut self,
        body: &[u8],
        limit: usize,
    ) {
        // What:
        //     `tail` borrows at most the last `limit` bytes of `body`;
        //     `body.len().saturating_sub(limit)` computes the start and floors at zero.
        // Why:
        //     A single packet may be longer than the reservoir, so only its final bytes can be referenced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tail = body.subarray(Math.max(0, body.length - limit));
        // ```
        let tail = &body[body.len().saturating_sub(limit)..];
        // What:
        //     `skip` is how many oldest bytes to remove so the combined length is at most `limit`.
        //     `(self.bytes.len() + tail.len()).saturating_sub(limit)` floors at zero when already short enough.
        // Why:
        //     After removing `skip` and appending `tail`,
        //     the reservoir holds exactly the newest `limit` bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const skip = Math.max(0, this.bytes.length + tail.length - limit);
        // ```
        let skip = (self.bytes.len() + tail.len()).saturating_sub(limit);
        // What:
        //     `self.bytes.drain(..skip)` removes the oldest `skip` bytes from the front of the owned list.
        // Why:
        //     Main data is addressed backward from the newest end,
        //     so dropped old bytes must leave the newest bytes contiguous at the end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.bytes = this.bytes.subarray(skip);
        // ```
        self.bytes.drain(..skip);
        // What:
        //     `self.bytes.extend_from_slice(tail)` appends the borrowed `tail` bytes to the end.
        // Why:
        //     The reservoir now holds the contiguous suffix a later frame can reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.bytes = concat(this.bytes, tail);
        // ```
        self.bytes.extend_from_slice(tail);
    }

    /// What:
    ///     `decode` reconstructs the very first warm-up frame using the main data it references,
    ///     then clears the cached reservoir.
    ///     `decoder: &mut Mp3Decode` borrows the decoder mutably;
    ///     `header: &FrameHeader`,
    ///     `side: &[u8]` and `main: &[u8]` borrow the frame header,
    ///     side information and current main data.
    ///     The returned `rusty_mp3::Result<Vec<f32>>` is the imported decoder’s sample result or error.
    /// Why:
    ///     A fresh decoder has an empty reservoir.
    ///     Prepending exactly the missing bytes and clearing the pointer in a local copy
    ///     leaves the Huffman input and its length identical to a sequential decode.
    ///     Following packets then consume the decoder’s own state,
    ///     so the cached bytes are cleared after this frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decode(decoder: Mp3Decode, header: FrameHeader, side: Uint8Array, main: Uint8Array): Float32Array {
    ///   if (this.bytes.length === 0) return decoder.decodeFrame(header, side, main);
    ///   const distance = header.version === "V1" ? ((side[0] << 8) | side[1]) >>> 7 : side[0];
    ///   if (distance === 0 || distance > this.bytes.length) { this.bytes = new Uint8Array(); return decoder.decodeFrame(header, side, main); }
    ///   const adjusted = new Uint8Array(32); adjusted.set(side); adjusted[0] = 0; if (header.version === "V1") adjusted[1] &= 0x7f;
    ///   const data = concat(this.bytes.subarray(this.bytes.length - distance), main);
    ///   this.bytes = new Uint8Array();
    ///   return decoder.decodeFrame(header, adjusted.subarray(0, side.length), data);
    /// }
    /// ```
    pub fn decode(
        &mut self,
        decoder: &mut Mp3Decode,
        header: &FrameHeader,
        side: &[u8],
        main: &[u8],
    ) -> rusty_mp3::Result<Vec<f32>> {
        // What:
        //     `self.bytes.is_empty()` checks whether there are no cached preceding main-data bytes.
        //     When true, `decoder.decode_frame(header, side, main)` decodes the frame from its own main data only.
        // Why:
        //     After the first warm-up frame or when no seek priming occurred,
        //     the frame’s main data is self-contained or the decoder’s own reservoir already holds history.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.bytes.length === 0) return decoder.decodeFrame(header, side, main);
        // ```
        if self.bytes.is_empty() {
            return decoder.decode_frame(header, side, main);
        }
        // What:
        //     `mpeg1` is true when the header’s version equals `MpegVersion::V1`,
        //     which decides the pointer bit width below.
        // Why:
        //     MPEG-1 stores nine `main_data_begin` pointer bits,
        //     while MPEG-2 and 2.5 store eight.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mpeg1 = header.version === "V1";
        // ```
        let mpeg1 = header.version == MpegVersion::V1;
        // What:
        //     `distance` reads the `main_data_begin` byte pointer from the start of `side`:
        //     for MPEG-1 `u16::from_be_bytes([side[0], side[1]]) >> 7` takes the first nine bits of the side-info word;
        //     otherwise `side[0]` is the eight-bit pointer.
        //     `usize::from` widens the result for byte slicing.
        //     The `if mpeg1` expression chooses the width.
        // Why:
        //     The pointer states how many compressed main-data bytes immediately before this frame the Huffman decoder must read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const distance = mpeg1 ? ((side[0] << 8) | side[1]) >>> 7 : side[0];
        // ```
        let distance = if mpeg1 {
            usize::from(u16::from_be_bytes([side[0], side[1]]) >> 7)
        } else {
            usize::from(side[0])
        };
        // What:
        //     This guard handles a zero pointer or a pointer farther back than the cached reservoir.
        //     In both cases it clears `self.bytes` and calls the ordinary `decode_frame` with the unmodified side information.
        // Why:
        //     A zero distance needs no preceding bytes,
        //     and a genuinely truncated back-reference is left to the decoder’s concealment logic rather than stitched with wrong data.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (distance === 0 || distance > this.bytes.length) { this.bytes = new Uint8Array(); return decoder.decodeFrame(header, side, main); }
        // ```
        if distance == 0 || distance > self.bytes.len() {
            self.bytes.clear();
            return decoder.decode_frame(header, side, main);
        }
        // What:
        //     `adjusted` is a zeroed 32-byte side-information buffer,
        //     the largest MPEG-1 stereo section;
        //     `adjusted[..side.len()].copy_from_slice(side)` copies the original side information into it.
        // Why:
        //     The decoder needs a modified copy with `main_data_begin` cleared so it reads from the stitched main data,
        //     and 32 bytes is the maximum side-information length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const adjusted = new Uint8Array(32);
        // adjusted.set(side);
        // ```
        let mut adjusted = [0; 32];
        adjusted[..side.len()].copy_from_slice(side);
        // What:
        //     `adjusted[0] = 0` clears the first pointer byte,
        //     and when `mpeg1` is true `adjusted[1] &= 0x7f` clears the top pointer bit in the second byte.
        // Why:
        //     The stitched main-data buffer already starts at the referenced earlier bytes,
        //     so the decoder must see a zero `main_data_begin` pointer into that buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // adjusted[0] = 0;
        // if (mpeg1) adjusted[1] &= 0x7f;
        // ```
        adjusted[0] = 0;
        if mpeg1 {
            adjusted[1] &= 0x7f;
        }
        // What:
        //     `self.bytes.drain(..self.bytes.len() - distance)` keeps only the last `distance` bytes of cached history,
        //     then `self.bytes.extend_from_slice(main)` appends the current frame’s main data.
        // Why:
        //     The pointer names exactly `distance` bytes before the current main data,
        //     so the concatenation begins at the referenced position and keeps the exact byte alignment of a sequential decode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.bytes = concat(this.bytes.subarray(this.bytes.length - distance), main);
        // ```
        self.bytes.drain(..self.bytes.len() - distance);
        self.bytes.extend_from_slice(main);
        // What:
        //     `decoded` holds the result of `decoder.decode_frame(header, &adjusted[..side.len()], &self.bytes)`,
        //     using the cleared side-information copy and the stitched main-data slice.
        // Why:
        //     This call must run before clearing `self.bytes`,
        //     because the decoder borrows the stitched bytes during decoding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decoded = decoder.decodeFrame(header, adjusted.subarray(0, side.length), this.bytes);
        // ```
        let decoded = decoder.decode_frame(header, &adjusted[..side.len()], &self.bytes);
        // `self.bytes.clear()` empties the cache after decoding, so following frames use only the decoder’s own state.
        self.bytes.clear();
        // `decoded` passes the first warm-up frame’s samples or its error back; the reservoir is already cleared for the next frame.
        return decoded;
    }
}

/// What:
///     The `impl Index` block grows the sparse index only from observed frame boundaries and uses it to locate a seek anchor.
/// Why:
///     Playback observes packet offsets as it decodes and seeks,
///     and this block turns those observations into a reusable map for later seeks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Index type.
/// ```
impl Index {
    /// What:
    ///     `new` creates the first index entry at the frame reader’s current audio offset,
    ///     which is immediately after any stream information frame.
    ///     `frames: &Frames` borrows the reader to read its layout rate and sample count.
    /// Why:
    ///     Packet zero’s address seeds the checkpoint list,
    ///     and the stride turns the sample rate into packets per second for sparse entries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(frames: Frames): Index {
    ///   const stride = Math.ceil(frames.layout.rate / frames.layout.samples);
    ///   return { stride, offsets: [frames.offset] };
    /// }
    /// ```
    pub fn new(frames: &Frames) -> Self {
        // What:
        //     `stride` is the sample rate divided by samples per packet and rounded up,
        //     widened through `u64::from(frames.layout.rate)` before `div_ceil`.
        // Why:
        //     The sparse index aims for about one checkpoint per second regardless of packet size.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stride = Math.ceil(frames.layout.rate / frames.layout.samples);
        // ```
        let stride = u64::from(frames.layout.rate).div_ceil(frames.layout.samples);
        // What:
        //     `Self { stride, offsets: vec![frames.offset] }` stores the stride and a vector containing only packet zero’s byte offset.
        //     `vec![...]` is the list macro constructing a one-element owned vector.
        // Why:
        //     The first known audio position is packet zero at the reader’s current offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { stride, offsets: [frames.offset] };
        // ```
        return Self {
            stride,
            offsets: vec![frames.offset],
        };
    }

    /// What:
    ///     `remember` records the first observation of each indexed frame.
    ///     `number: u64` is the packet number and `offset: u64` its absolute byte address.
    /// Why:
    ///     A checkpoint is stored only when a packet number equals the next expected multiple of `stride`,
    ///     so replayed packets or shifting lookahead cannot overwrite an earlier known boundary.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// remember(number: bigint, offset: bigint): void {
    ///   if (number === BigInt(this.offsets.length) * this.stride) this.offsets.push(offset);
    /// }
    /// ```
    pub fn remember(
        &mut self,
        number: u64,
        offset: u64,
    ) {
        // What:
        //     This condition compares `number` with `self.offsets.len() as u64 * self.stride`.
        //     `as u64` widens the current number of entries, and the product is the next checkpoint packet number.
        // Why:
        //     Only the exact next multiple of the stride is accepted,
        //     so the list remains sorted and the first observation of that boundary is kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (number === BigInt(this.offsets.length) * this.stride) this.offsets.push(offset);
        // ```
        if number == self.offsets.len() as u64 * self.stride {
            // `self.offsets.push(offset)` appends the observed byte address to the owned checkpoint list.
            self.offsets.push(offset);
        }
    }

    /// What:
    ///     `locate` seeks the frame reader to enough earlier packets for the bit reservoir and synthesis filters,
    ///     primes the reservoir from the packets between that earliest window and the target’s pre-roll point,
    ///     and returns the packet number where playback decoding should begin.
    ///     `input: &mut BufReader<R>` borrows the buffered source for seeking and scanning;
    ///     `frames: &mut Frames` borrows the frame reader;
    ///     `wanted: u64` is the requested absolute sample frame including delay;
    ///     `reservoir: &mut Reservoir` receives preceding main data;
    ///     and `current: Option<u64>` is the already verified next unread packet when available.
    ///     `Option<u64>` is `bigint | undefined`;
    ///     `Some(n)` means a known current packet.
    /// Why:
    ///     Starting at the exact target packet would remove information the target uses.
    ///     The caller will discard samples before the exact requested sample,
    ///     so this locator returns an earlier `before` packet after refilling the reservoir.
    ///     If the stream ends before the requested position,
    ///     it returns `None`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// locate(input: FileHandle, frames: Frames, wanted: bigint, reservoir: Reservoir, current?: bigint): bigint | undefined {
    ///   const history = Math.ceil(BigInt(2 * GRANULE_LINES) / frames.layout.samples);
    ///   const before = max(0n, wanted / frames.layout.samples - history);
    ///   const earliest = max(0n, before - frames.layout.lookback);
    ///   // choose a checkpoint at or before earliest, then walk to before while retaining main data
    ///   return before;
    /// }
    /// ```
    pub fn locate<R: Read + Seek>(
        &mut self,
        input: &mut BufReader<R>,
        frames: &mut Frames,
        wanted: u64,
        reservoir: &mut Reservoir,
        current: Option<u64>,
    ) -> io::Result<Option<u64>> {
        // What:
        //     `history` is how many packets cover two granules (2 * 576 samples),
        //     rounded up by `div_ceil(frames.layout.samples)` after widening the constant.
        // Why:
        //     Two granules rebuild the overlap and synthesis filters before presentation,
        //     so this many packets before the target must be decoded as warm-up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const history = Math.ceil(BigInt(2 * GRANULE_LINES) / frames.layout.samples);
        // ```
        let history = (2 * GRANULE_LINES as u64).div_ceil(frames.layout.samples);
        // What:
        //     `before` is the packet number where the warm-up window starts:
        //     the target packet `wanted / samples` minus `history`, floored at zero by `saturating_sub`.
        // Why:
        //     Decoding from `before` provides both the synthesis warm-up and the target packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = max(0n, wanted / frames.layout.samples - history);
        // ```
        let before = (wanted / frames.layout.samples).saturating_sub(history);
        // What:
        //     `earliest` is the earliest packet whose main data must be collected for the reservoir:
        //     `before` minus the layout’s lookback packet bound, floored at zero.
        // Why:
        //     Packets before `earliest` contribute neither synthesis history nor reachable reservoir bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const earliest = max(0n, before - frames.layout.lookback);
        // ```
        let earliest = before.saturating_sub(frames.layout.lookback);
        // What:
        //     `checkpoint` is `earliest / self.stride` converted to `usize`,
        //     falling back to `usize::MAX` if it does not fit.
        // Why:
        //     The sparse index chooses a stored boundary at or before `earliest`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const checkpoint = Number(earliest / this.stride);
        // ```
        let checkpoint = usize::try_from(earliest / self.stride).unwrap_or(usize::MAX);
        // What:
        //     `point` clamps the checkpoint index to the last stored entry,
        //     and `checkpoint_number` is that index times `stride`.
        //     `as u64` widens the index for multiplication.
        // Why:
        //     `earliest` may lie beyond the last observed checkpoint,
        //     so the locator starts from the newest known boundary and walks forward.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const point = Math.min(checkpoint, this.offsets.length - 1);
        // const checkpointNumber = BigInt(point) * this.stride;
        // ```
        let point = checkpoint.min(self.offsets.len() - 1);
        let checkpoint_number = point as u64 * self.stride;
        // What:
        //     `number` chooses between two starting positions.
        //     When `current` is `Some(known)` and `(checkpoint_number..=earliest).contains(&known)` holds,
        //     it keeps `known` because the reader is already at that unread packet.
        //     Otherwise `frames.seek(input, self.offsets[point])?` rewinds the source to the checkpoint address and starts at `checkpoint_number`.
        //     The `if let Some(known) = current && ...` is a let-chain requiring both conditions.
        // Why:
        //     A seek immediately after opening can start at the next unread packet;
        //     rewinding to packet zero would discard exactly the lookahead already buffered.
        //     A range test ensures the known position is between the checkpoint and the earliest window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let number;
        // if (current !== undefined && checkpointNumber <= current && current <= earliest) number = current;
        // else { frames.seek(input, this.offsets[point]); number = checkpointNumber; }
        // ```
        let mut number = if let Some(known) = current
            && (checkpoint_number..=earliest).contains(&known)
        {
            // The known unread packet number is already in the needed range.
            known
        } else {
            // `frames.seek(input, self.offsets[point])?` repositions the reader to the checkpoint and propagates seek failure.
            frames.seek(input, self.offsets[point])?;
            // `checkpoint_number` is the packet number at that stored byte address.
            checkpoint_number
        };
        // `reservoir.bytes.clear()` empties any previous cached main data before this seek collects a fresh run.
        reservoir.bytes.clear();
        // What:
        //     This loop walks packets from `number` until it reaches `before`,
        //     using fast buffered skips before `earliest` and reading/priming frames from `earliest` onward.
        // Why:
        //     Only packets before `before` set up the reservoir and synthesis history;
        //     packets before `earliest` only need boundary counting and index recording.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (number < before) {
        // ```
        while number < before {
            // What:
            //     This branch runs only while `number < earliest`,
            //     meaning this packet is outside the reservoir and synthesis window and only needs its boundary skipped.
            //     `self.remember(number, frames.offset)` records the boundary if it is a checkpoint.
            //     `limit` is the fewer of `(earliest - number)` and `(self.stride - number % self.stride)`,
            //     so the skip stops by the next index entry to retain its exact byte address.
            //     `frames.skip_buffered(input, limit)?` skips whole equal frames already in the lookahead and returns how many it skipped.
            //     When `skipped != 0`, `number += skipped` advances and `continue` restarts the loop.
            // Why:
            //     Fast buffered skipping avoids copying and parsing payloads before the reservoir window,
            //     while stopping at the next checkpoint keeps the sparse index accurate.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (number < earliest) {
            //   this.remember(number, frames.offset);
            //   const limit = Math.min(earliest - number, this.stride - number % this.stride);
            //   const skipped = frames.skipBuffered(input, limit);
            //   if (skipped !== 0) { number += skipped; continue; }
            // }
            // ```
            if number < earliest {
                self.remember(number, frames.offset);
                // `limit` is the maximum number of packets the fast skip may walk without passing a checkpoint or the earliest window.
                let limit = (earliest - number).min(self.stride - number % self.stride);
                // `skipped` is how many buffered frames `skip_buffered` actually consumed.
                let skipped = frames.skip_buffered(input, limit)?;
                if skipped != 0 {
                    // `number += skipped` advances past the frames skipped without parsing their payloads.
                    number += skipped;
                    // `continue` restarts the loop at the new packet number.
                    continue;
                }
            }
            // What:
            //     `let Some(header) = frames.next(input)? else` reads the next frame header,
            //     or returns `Ok(None)` when an uncounted stream ends before the requested position.
            // Why:
            //     Every frame between the checkpoint and `before` must be located so the reservoir can collect exact main data.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const header = frames.next(input);
            // if (header === undefined) return undefined;
            // ```
            let Some(header) = frames.next(input)? else {
                // `Ok(None)` reports that the physical end came before the requested sample position.
                return Ok(None);
            };
            // `self.remember(number, frames.offset)` records this observed packet boundary if it lands on an index stride.
            self.remember(number, frames.offset);
            // What:
            //     When `number >= earliest`, this frame lies in the reservoir window.
            //     `main = main_start(&header)` finds the main-data start,
            //     and `reservoir.retain(&frames.packet()[main..], frames.layout.reservoir)` retains its main-data suffix up to the reservoir capacity.
            // Why:
            //     Only frames at or after `earliest` can supply `main_data_begin` references for `before` and the target;
            //     earlier frames are merely boundary crossings.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (number >= earliest) {
            //   const main = mainStart(header);
            //   reservoir.retain(frames.packet.subarray(main), frames.layout.reservoir);
            // }
            // ```
            if number >= earliest {
                let main = main_start(&header);
                reservoir.retain(&frames.packet()[main..], frames.layout.reservoir);
            }
            // What:
            //     `frames.consume()?` advances the frame reader past the packet just inspected,
            //     and `number += 1` advances its packet count.
            // Why:
            //     The loop moves one packet at a time toward `before`, keeping the byte cursor and packet number in step.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // frames.consume();
            // number += 1;
            // ```
            frames.consume()?;
            number += 1;
        }
        // What:
        //     `Ok(Some(before))` returns the warm-up start packet number wrapped as a present optional result.
        // Why:
        //     The playback layer decodes from `before` and trims samples until the exact requested sample,
        //     with the reservoir already primed from the preceding window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return before;
        // ```
        return Ok(Some(before));
    }
}
