//! What:
//!     Refill a demultiplexed Layer III bit reservoir without synthesizing earlier sound.
//!     Preserve two complete transform frames for warm-up after collecting the main data.
//!     A seek stores only the established packet geometry and one reservoir of raw main data.
//! Why:
//!     Layer III frames can refer backward into compressed main data from earlier packets,
//!     and the synthesis filter bank also needs preceding samples before it produces correct audio.
//!     A container seek can prime the reservoir from raw packet bytes and warm up only the needed synthesis frames,
//!     which is much cheaper than decoding all preceding audio.
//!     The Layer III bit reservoir and main_data_begin pointer follow ISO/IEC 11172-3 and ISO/IEC 13818-3,
//!     as summarized in the `mp3_seek` module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Restart {
//!   reservoir: Reservoir;
//!   synthesis: bigint;
//!   static fromFrame(frame: Frame): Restart {}
//! }
//! // PacketDecoder gains synthesisHistoryFrames, seekHistoryFrames, prime and singlePacketFrames.
//! ```

/// What:
///     `super::super::seek::Reservoir` is the parent `mp3` module's sibling reservoir type.
///     It stores a bounded suffix of preceding compressed main data and knows how to prepend it for one frame.
/// Why:
///     Both the raw file seeker and the container packet decoder share one reservoir implementation,
///     so container seeks reconstruct the exact bytes a frame references without duplicating that logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reservoir } from "./mp3_seek.ts";
/// ```
use super::super::seek::Reservoir;

/// What:
///     `super` is the parent `mp3_packet` module,
///     which supplies `Coding`,
///     `Frame`,
///     `Layer`,
///     `PacketDecoder`,
///     `frames` and `invalid` to this side module.
///     `Coding` is the parsed header enum,
///     `Frame` is one validated MPEG frame,
///     `Layer` tells Layer I from Layer II,
///     `PacketDecoder` is the decoder type whose impl block this file extends,
///     `frames` is the shared frame and layout helper module,
///     and `invalid` builds an `InvalidData` error.
/// Why:
///     This file adds seek-history methods and restart geometry to the container decoder,
///     so it needs the parent's private frame types and error helper.
///     Importing the names directly keeps the method bodies about the seek rules rather than module paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Coding, Frame, Layer, PacketDecoder, frames, invalid } from "./mp3_packet.ts";
/// ```
use super::{
    Coding,
    Frame,
    Layer,
    PacketDecoder,
    frames,
    invalid,
};

/// What:
///     `std::io` is Rust's standard input and output module,
///     used only for the `io::Result` error channel.
/// Why:
///     The prime and header-check methods return the same `io::Result` as the rest of the packet decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a function throws an Error.
/// ```
use std::io;

/// What:
///     `Restart` holds the established packet geometry and one reservoir of raw main data for a seek.
///     `reservoir` holds the preceding main-data suffix,
///     `synthesis` is the warm-up sample frame count,
///     `frame_samples` is one packet's sample count,
///     `capacity` is the largest bit-reservoir size,
///     `overhead` is the header/CRC/side-info bytes per frame,
///     and `lookback` is the maximum packets needed to refill the reservoir.
///     `#[derive(Default)]` generates the empty state with zero lengths and an empty reservoir.
/// Why:
///     A seek needs the same geometry as continuous playback but not the transform state,
///     so this small record can be rebuilt from the first frame and reused across seeks.
///     `Restart` is public within the parent module so `PacketDecoder::reset` and its priming methods can reach it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Restart = {
///   reservoir: Reservoir;
///   synthesis: bigint;
///   frameSamples: bigint;
///   capacity: number;
///   overhead: number;
///   lookback: bigint;
/// };
/// ```
#[derive(Default)]
pub(super) struct Restart {
    /// What:
    ///     `reservoir: Reservoir` is the bounded suffix of compressed main data collected during priming.
    /// Why:
    ///     The first decoded frame after a seek may reference these exact bytes through `main_data_begin`.
    ///     It is owned here so `reset` can clear it and `prime` can fill it before synthesis starts.
    pub(super) reservoir: Reservoir,
    /// What:
    ///     `synthesis: u64` is how many preceding sample frames must be synthesized before the target audio.
    ///     `u64` matches the frame-history API;
    ///     its siblings `u32`,
    ///     `usize` and `i64` are narrower,
    ///     platform-sized or signed.
    /// Why:
    ///     The container seek caller decodes this many frames as warm-up without delivering their samples,
    ///     so the synthesis filter has the same history as continuous playback.
    pub(super) synthesis: u64,
    /// What:
    ///     `frame_samples: u64` is one MPEG packet's sample count per channel.
    /// Why:
    ///     Converting a packet count to a sample-frame count multiplies by this value.
    ///     `u64` matches `synthesis` and frame positions;
    ///     `u32` would need widening and `usize` varies by platform.
    frame_samples: u64,
    /// What:
    ///     `capacity: usize` is the largest bit-reservoir size in bytes:
    ///     511 for MPEG-1 and 255 for lower versions.
    ///     `usize` indexes and bounds a byte slice;
    ///     its siblings `u32`,
    ///     `u64` and `isize` would need casts at slice operations or are signed.
    /// Why:
    ///     `retain` and `seek_history_frames` cap the reservoir at this many bytes of main data.
    capacity: usize,
    /// What:
    ///     `overhead: usize` is the header,
    ///     optional CRC and side-information byte count per frame,
    ///     including the CRC size even when the observed frame lacks one.
    /// Why:
    ///     Subtracting it from a packet's byte length gives the main-data bytes available to fill the reservoir.
    overhead: usize,
    /// What:
    ///     `lookback: u64` is the maximum number of smallest-case packets needed to gather a full reservoir.
    /// Why:
    ///     A caller that only knows a general bitrate bound uses this upper packet count to size its seek history.
    lookback: u64,
}

/// What:
///     The `impl Restart` block holds the one constructor that derives seek geometry from a frame header.
/// Why:
///     The geometry is fixed by the first frame's MPEG version and layer,
///     so deriving it from the frame keeps the fields consistent with the decoder tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Restart type.
/// ```
impl Restart {
    /// What:
    ///     `from_frame` builds restart geometry from the first validated frame.
    ///     For Layer III it reads the version-specific reservoir size,
    ///     lookback packet count and frame sample count from `frames::Layout`,
    ///     and accounts for an optional CRC in the overhead.
    ///     For Layer I and II it sets synthesis history to two frame durations for Layer I and one for Layer II.
    /// Why:
    ///     It uses the same version-specific bitrate bounds as elementary MPEG playback,
    ///     so container and raw seeks agree on how much history to restore.
    ///     Layer I outputs 384 samples at a time,
    ///     shorter than the synthesis filter delay,
    ///     while Layer II packets already cover that filter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromFrame(frame: Frame): Restart {
    ///   const result = { ...Restart.default(), frameSamples: frame.samples };
    ///   if (frame.coding.kind === "Layer3") {
    ///     const layout = Layout.new(frame.coding.header);
    ///     result.overhead = mainStart(frame.coding.header) + (frame.coding.header.crcProtected ? 0 : 2);
    ///     result.capacity = layout.reservoir;
    ///     result.lookback = layout.lookback;
    ///     result.synthesis = 2n * BigInt(layout.samples);
    ///   } else {
    ///     result.synthesis = frame.coding.header.layer === Layer.I ? 2n * frame.samples : frame.samples;
    ///   }
    ///   return result;
    /// }
    /// ```
    pub(super) fn from_frame(frame: &Frame<'_>) -> Self {
        // What:
        //     `Self { frame_samples: frame.samples, ..Self::default() }` builds a default restart record
        //     and overrides only the frame sample count; the rest starts zero or empty.
        // Why:
        //     Each branch below sets only the layer-specific fields,
        //     leaving unrelated cache fields at their harmless defaults.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = { ...Restart.default(), frameSamples: frame.samples };
        // ```
        let mut result = Self {
            frame_samples: frame.samples,
            ..Self::default()
        };
        // What:
        //     `match &frame.coding` borrows the frame header enum read-only.
        //     The Layer III arm computes layout bounds and overhead from its header,
        //     and the Subband arm branches on `header.layer` to choose synthesis frames.
        // Why:
        //     Layer III and the subband layers have different reservoir and synthesis history rules.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (frame.coding.kind === "Layer3") { ... } else { ... }
        // ```
        match &frame.coding {
            // `Coding::Layer3(header)` computes the Layer III geometry from the borrowed header.
            Coding::Layer3(header) => {
                // What:
                //     `frames::Layout::new(header)` computes maximum packet size,
                //     reservoir capacity and lookback packet count for this MPEG version and clock.
                // Why:
                //     These bounds come from the decoder's own bitrate tables,
                //     so seek sizing matches the frame parser and decoder.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const layout = Layout.new(header);
                // ```
                let layout = frames::Layout::new(header);
                // What:
                //     `frames::main_start(header)` is the byte offset where main data begins.
                //     The `if header.crc_protected` expression adds zero for a protected frame or two bytes for the optional CRC,
                //     so `overhead` is always the worst-case header plus CRC plus side information.
                // Why:
                //     Account for an optional CRC even if the observed frame lacks one,
                //     so a later protected frame with the same bitrate still fits the minimum-main-data calculation.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // result.overhead = mainStart(header) + (header.crcProtected ? 0 : 2);
                // ```
                result.overhead = frames::main_start(header)
                    + if header.crc_protected {
                        0
                    } else {
                        size_of::<u16>()
                    };
                // `layout.reservoir` is the bit-reservoir byte capacity for this MPEG version.
                result.capacity = layout.reservoir;
                // `layout.lookback` is the maximum number of smallest frames needed to fill that reservoir.
                result.lookback = layout.lookback;
                // `2 * layout.samples` reserves two complete Layer III packets for transform and filter warm-up.
                result.synthesis = 2 * layout.samples;
            }
            // `Coding::Subband(header)` handles Layer I and II, which need no bit reservoir.
            Coding::Subband(header) => {
                // What:
                //     `match header.layer` chooses `2 * frame.samples` for Layer I and `frame.samples` for Layer II.
                // Why:
                //     Layer I outputs 384 samples at a time,
                //     shorter than the synthesis filter,
                //     while a Layer II packet's 1152 samples already cover it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // result.synthesis = header.layer === Layer.I ? 2n * frame.samples : frame.samples;
                // ```
                result.synthesis = match header.layer {
                    // Layer I needs two packets to cover the synthesis filter delay.
                    Layer::I => 2 * frame.samples,
                    // Layer II needs one packet for its synthesis history.
                    Layer::II => frame.samples,
                }
            }
        }
        // `result` now holds the reservoir capacity, per-frame overhead and warm-up length for this layer and MPEG version.
        return result;
    }
}

/// What:
///     The `impl PacketDecoder` block adds seek-history sizing,
///     reservoir priming and single-frame checks to the container decoder.
/// Why:
///     A container seek needs to know how many frames to prime and warm up before the target,
///     and this side module keeps that calculation beside the `Restart` fields it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the PacketDecoder type in ./mp3_packet_history.ts.
/// ```
impl PacketDecoder {
    /// What:
    ///     `synthesis_history_frames` returns the number of preceding sample frames to synthesize after collecting reservoir bytes.
    ///     The result is zero until the first packet identifies the MPEG layer.
    /// Why:
    ///     The container seek path decodes this many warm-up frames without delivering samples,
    ///     so the synthesis filter matches continuous playback before the target frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// synthesisHistoryFrames(): bigint { return this.restart.synthesis; }
    /// ```
    pub fn synthesis_history_frames(&self) -> u64 {
        return self.restart.synthesis;
    }

    /// What:
    ///     `seek_history_frames` returns the complete seek history in sample frames,
    ///     including packets read only to restore the bit reservoir plus the synthesis warm-up frames.
    ///     `minimum_packet_bytes: Option<usize>` may supply the smallest stored packet length in bytes
    ///     when each packet holds one frame;
    ///     `None` uses the version's minimum bitrate lookback.
    /// Why:
    ///     A fixed time interval is insufficient for low-bitrate Layer III frames,
    ///     because a smaller frame carries fewer main-data bytes and needs more preceding packets to refill the reservoir.
    ///     The result covers both priming packets and warm-up synthesis frames,
    ///     and returns zero until the first packet identifies the layer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekHistoryFrames(minimumPacketBytes?: number): bigint {
    ///   const state = this.restart;
    ///   const packets = minimumPacketBytes === undefined
    ///     ? state.lookback
    ///     : Math.min(Math.ceil(state.capacity / Math.max(1, minimumPacketBytes - state.overhead)), state.lookback);
    ///   return state.synthesis + state.frameSamples * BigInt(packets);
    /// }
    /// ```
    pub fn seek_history_frames(
        &self,
        minimum_packet_bytes: Option<usize>,
    ) -> u64 {
        // What:
        //     `state = &self.restart` borrows the restart record read-only for the calculation.
        // Why:
        //     Every field used below lives in that record and the borrow does not copy the reservoir.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = this.restart;
        // ```
        let state = &self.restart;
        // What:
        //     `packets` chooses the lookback count.
        //     When `minimum_packet_bytes` is `Some(bytes)`,
        //     `bytes.saturating_sub(state.overhead)` removes per-frame overhead and `.max(1)` avoids division by zero;
        //     `state.capacity.div_ceil(available)` rounds the reservoir bytes up to whole packets,
        //     `as u64` widens the count and `.min(state.lookback)` caps it at the version bound.
        //     For `None`, `state.lookback` is used directly.
        // Why:
        //     A caller that knows the actual smallest stored packet can tighten the bound,
        //     while a general stream uses the worst-case version lookback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const packets = minimumPacketBytes === undefined
        //   ? state.lookback
        //   : Math.min(Math.ceil(state.capacity / Math.max(1, minimumPacketBytes - state.overhead)), state.lookback);
        // ```
        let packets = if let Some(bytes) = minimum_packet_bytes {
            // `available` is main-data bytes per smallest packet, floored at one to keep division valid.
            let available = bytes.saturating_sub(state.overhead).max(1);
            // `div_ceil` rounds capacity up to whole packets, widened to `u64` and capped by lookback.
            (state.capacity.div_ceil(available) as u64).min(state.lookback)
        } else {
            // `state.lookback` is the version's maximum packet lookback when no stored length is known.
            state.lookback
        };
        // What:
        //     `state.synthesis + state.frame_samples * packets` adds warm-up sample frames to the priming packet sample frames.
        // Why:
        //     The caller needs one total frame count to seek back and decode before the target.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return state.synthesis + state.frameSamples * packets;
        // ```
        return state.synthesis + state.frame_samples * packets;
    }

    /// What:
    ///     `prime` collects preceding compressed main-data bytes after a reset and before the first synthesis frame,
    ///     validating every frame's layout on the way.
    ///     `packet: &[u8]` borrows one container packet that may hold one or several frames,
    ///     and a local mutable cursor walks all of them.
    /// Why:
    ///     A Layer III frame at a seek target can reference earlier main data,
    ///     so these bytes must fill the reservoir before synthesis starts without decoding their sound.
    ///     Subband packets need no bit reservoir but still have their layout checked so a track change is caught.
    ///     Priming is only allowed after a reset because a live decoder history must not be mixed with primed bytes.
    ///
    /// # Errors
    ///
    /// Returns `InvalidData` when the decoder was not reset,
    /// when a frame has invalid or changed layout,
    /// or when a Layer III frame has no main-data region.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prime(packet: Uint8Array): void {
    ///   if (this.history !== undefined) throw invalid("MPEG reservoir priming requires a reset decoder");
    ///   while (true) {
    ///     const frame = Frame.take({ bytes: packet });
    ///     this.check(frame, this.kind);
    ///     this.kind = frame.kind();
    ///     if (this.restart.synthesis === 0n) this.restart = Restart.fromFrame(frame);
    ///     if (frame.coding.kind === "Layer3") {
    ///       const body = frame.data.slice(mainStart(frame.coding.header));
    ///       this.restart.reservoir.retain(body, this.restart.capacity);
    ///     }
    ///     if (packet.length === 0) return;
    ///   }
    /// }
    /// ```
    pub fn prime(
        &mut self,
        mut packet: &[u8],
    ) -> io::Result<()> {
        // What:
        //     `self.history.is_some()` checks whether a live decoder already exists for this track.
        // Why:
        //     Priming bytes belong to a fresh seek state,
        //     and mixing them into an existing decoder would corrupt its reservoir and transform history.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.history !== undefined) throw invalid("MPEG reservoir priming requires a reset decoder");
        // ```
        if self.history.is_some() {
            return Err(invalid("MPEG reservoir priming requires a reset decoder"));
        }
        // What:
        //     This loop takes one frame per iteration from the local packet cursor until no bytes remain.
        // Why:
        //     A container packet can hold several frames,
        //     and every frame's main data must be retained in order for the next warm-up frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) {
        // ```
        loop {
            // What:
            //     `Frame::take(&mut packet)?` parses and splits the next complete frame,
            //     returning early on a malformed header or truncated frame.
            // Why:
            //     Each iteration validates one frame before using its bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const frame = Frame.take({ bytes: packet });
            // ```
            let frame = Frame::take(&mut packet)?;
            // What:
            //     `self.check(&frame, self.kind)?` compares this frame's rate,
            //     width and family with the track's stored layout and family.
            // Why:
            //     A primed frame with a changed layout would make warm-up geometry disagree with the target stream.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.check(frame, this.kind);
            // ```
            self.check(&frame, self.kind)?;
            // What:
            //     `self.kind = Some(frame.kind())` records the frame family in the present `Option` variant.
            // Why:
            //     The first primed frame establishes the family that later frames and decode must match.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.kind = frame.kind();
            // ```
            self.kind = Some(frame.kind());
            // What:
            //     `if self.restart.synthesis == 0` checks whether geometry is still unset,
            //     and `Restart::from_frame(&frame)` fills it from this first frame.
            // Why:
            //     Geometry is stable for the track and needed by `seek_history_frames` and decoding after priming.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.restart.synthesis === 0n) this.restart = Restart.fromFrame(frame);
            // ```
            if self.restart.synthesis == 0 {
                self.restart = Restart::from_frame(&frame);
            }
            // What:
            //     `if let Coding::Layer3(header) = &frame.coding` runs only for a Layer III frame,
            //     borrowing its header from the frame.
            //     `frame.data.get(frames::main_start(header)..)` returns `Some(body)` for the main-data slice or `None` if short;
            //     `let Some(body) = ... else` returns the missing-main-data error early.
            // Why:
            //     Only Layer III has a bit reservoir to refill,
            //     and a frame too short to contain main data cannot be primed safely.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (frame.coding.kind === "Layer3") {
            //   const body = frame.data.slice(mainStart(frame.coding.header));
            //   this.restart.reservoir.retain(body, this.restart.capacity);
            // }
            // ```
            if let Coding::Layer3(header) = &frame.coding {
                // `body` borrows the frame's main-data bytes from the offset after header, CRC and side information.
                let Some(body) = frame.data.get(frames::main_start(header)..) else {
                    // `Err(invalid(...))` returns the fixed missing-main-data error.
                    return Err(invalid("MPEG frame has no main data"));
                };
                // What:
                //     `self.restart.reservoir.retain(body, self.restart.capacity)` keeps only the last `capacity` main-data bytes
                //     across this and earlier primed frames.
                // Why:
                //     A later frame's `main_data_begin` can point at most one reservoir capacity back,
                //     so older bytes cannot be referenced and are dropped.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.restart.reservoir.retain(body, this.restart.capacity);
                // ```
                self.restart.reservoir.retain(body, self.restart.capacity);
            }
            // What:
            //     `packet.is_empty()` tests whether the local cursor consumed the whole container packet.
            // Why:
            //     Only an empty remainder means all frames in this packet have been primed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (packet.length === 0) return;
            // ```
            if packet.is_empty() {
                // `Ok(())` reports that every frame in the priming packet was checked and its main data retained.
                return Ok(());
            }
        }
    }

    /// What:
    ///     `single_packet_frames` checks whether one complete MPEG frame exactly fills a container packet
    ///     and returns its sample count without reading the payload.
    ///     `prefix: &[u8]` borrows at least the header bytes;
    ///     `length: usize` is the declared packet length.
    ///     `Option<u32>` is `number | undefined`;
    ///     `Some(count)` means the packet is exactly one frame.
    /// Why:
    ///     A container can omit reading the payload only when one complete frame exactly fits the packet,
    ///     and that quick path needs the frame's sample count from its header alone.
    ///     Multi-frame payloads and mismatched lengths return `None` so the caller uses the full packet parser.
    ///
    /// # Errors
    ///
    /// Returns `InvalidData` for a malformed header or a changed track layout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// singlePacketFrames(prefix: Uint8Array, length: number): number | undefined {
    ///   if (prefix.length < 4) return undefined;
    ///   const [frame, size] = Frame.header(prefix);
    ///   this.check(frame, this.kind);
    ///   return size === length ? Number(frame.samples) : undefined;
    /// }
    /// ```
    pub(crate) fn single_packet_frames(
        &self,
        prefix: &[u8],
        length: usize,
    ) -> io::Result<Option<u32>> {
        // What:
        //     `prefix.len() < size_of::<u32>()` checks whether fewer than four header bytes were supplied.
        // Why:
        //     A shorter prefix cannot hold an MPEG header,
        //     and returning `None` lets the caller take the full parser path instead of treating it as an error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (prefix.length < 4) return undefined;
        // ```
        if prefix.len() < size_of::<u32>() {
            return Ok(None);
        }
        // What:
        //     `Frame::header(prefix)?` validates the header and returns its template frame and byte size,
        //     propagating malformed-header errors.
        // Why:
        //     The length comparison and sample count both come from that validated header.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [frame, size] = Frame.header(prefix);
        // ```
        let (frame, size) = Frame::header(prefix)?;
        // What:
        //     `self.check(&frame, self.kind)?` verifies the header matches this track's layout and family.
        // Why:
        //     Even an omitted-payload read must not accept a different rate,
        //     width or layer than the track declared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.check(frame, this.kind);
        // ```
        self.check(&frame, self.kind)?;
        // What:
        //     `size == length` compares the header's total frame size with the declared packet length,
        //     and `.then_some(frame.samples as u32)` returns `Some(count)` only on equality.
        //     `as u32` narrows the per-frame sample count, which is at most 1152 for MPEG audio.
        // Why:
        //     Only a one-frame packet whose length matches its header can skip payload parsing;
        //     a multi-frame or mismatched packet returns `None` for the full parser.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return size === length ? Number(frame.samples) : undefined;
        // ```
        return Ok((size == length).then_some(frame.samples as u32));
    }
}

/// What:
///     The `tests` module holds this file's bit-reservoir priming check in a sidecar file.
/// Why:
///     The test stays beside the code without counting toward this file's code line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./mp3_packet_history_tests.ts";
/// ```
#[cfg(test)]
#[path = "mp3_packet_history_tests.rs"]
mod tests;
