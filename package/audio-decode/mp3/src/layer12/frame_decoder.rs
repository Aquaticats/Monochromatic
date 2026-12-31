//! What:
//!     The stateful Layer I and Layer II decoder `Layer12Decode`.
//!     It keeps the synthesis filterbank history between frames,
//!     validates that a frame's bits
//!     fit inside the frame,
//!     dispatches to the Layer I or Layer II reader,
//!     runs the shared polyphase synthesis filterbank and returns interleaved `f32` PCM samples.
//! Why:
//!     A frame's sound depends on the previous frames through the filterbank's 1,024-slot ring:
//!     each new pass overlaps the last 512 samples,
//!     so the decoder must outlive one frame.
//!     Keeping the state,
//!     the refusal rules and the synthesis calls in one file lets the readers
//!     stay pure bit parsers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Layer12Decode {
//!   private fifo: [Float32Array, Float32Array];
//!   private head: [number, number];
//!   private decoded = false;
//!   decodeFrame(header: Layer12Header, frame: Uint8Array): Float32Array;
//!   tryDecodeFrame(header: Layer12Header, frame: Uint8Array): Float32Array;
//!   reset(): void;
//! }
//! ```

/// What:
///     `BitReader` is the MSB-first cursor over the frame payload (after the four header bytes
///     and the optional two CRC bytes).
///     Its sibling is the Layer I/II readers' shared use of the same payload slice;
///     one reader object per frame tracks the bit position.
/// Why:
///     `try_decode_frame` creates one `BitReader` per frame and passes it by mutable reference to the
///     layer reader,
///     then checks how many bits were consumed against the payload length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitReader } from '../bitio.ts';
/// ```
use crate::bitio::BitReader;

/// What:
///     `synthesis` is the shared polyphase synthesis filterbank module
///     (`layer1_blocks`,
///     `polyphase_into`,
///     `polyphase_stereo_into`,
///     `as_uninit`,
///     `head_after`).
///     Its sibling is the Layer III IMDCT stage,
///     which feeds the same filterbank after its own
///     frequency-to-subband transform.
/// Why:
///     Layer I and II subband samples finish in the same 32-band synthesis filterbank as Layer III,
///     so the decoder calls the shared functions instead of carrying its own copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as synthesis from '../decode/synthesis.ts';
/// ```
use crate::decode::synthesis;

/// What:
///     `GRANULE_LINES` is 576 (32 subbands * 18 lines) and `SUBBANDS` is 32.
///     Their sibling `SUBBAND_LINES` (18) is used inside the readers and synthesis.
/// Why:
///     `synthesize_halves` sizes its output by `2 * GRANULE_LINES * channels`,
///     and the Layer I
///     scratch buffer is `[[[f32; SUBBANDS]; 12]; 2]`,
///     so both constants set the buffer shapes here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GRANULE_LINES, SUBBANDS } from '../frame.ts';
/// ```
use crate::frame::{
    GRANULE_LINES,
    SUBBANDS,
};

/// What:
///     `Error` is the crate's invalid-data error type with its `Error::invalid` constructor,
///     and `Result` is `Result<T, Error>`.
///     Their sibling is `std::result::Result` with the error spelled out;
///     the alias keeps the
///     crate's one error type.
/// Why:
///     A refused frame returns `Error::InvalidData` through `Result`,
///     and the shared decoder
///     converts it for the player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Error, Result } from '../error.ts';
/// ```
use crate::{
    Error,
    Result,
};

/// What:
///     `Layer` is the layer enum (`I` or `II`) and `Layer12Header` is the parsed frame header,
///     both from the header module.
///     Their sibling `Layer12Mode` stays in the header module because this file does not match on it.
/// Why:
///     `try_decode_frame` matches `header.layer` to call the Layer I or Layer II reader,
///     and every method reads channel count,
///     sample count and payload offset from the header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Layer, Layer12Header } from './frame_header.ts';
/// ```
use super::frame_header::{
    Layer,
    Layer12Header,
};

/// What:
///     `read_layer1` parses one Layer I frame's allocation,
///     scalefactors and 12 sample slots into
///     the Layer I buffer,
///     returning `false` for the forbidden allocation 15.
/// Why:
///     The decoder calls it for `Layer::I` frames and refuses the frame when it returns false.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { readLayer1 } from './layer1_frame_reader.ts';
/// ```
use super::layer1_frame_reader::read_layer1;

/// What:
///     `read_layer2` parses one Layer II frame's allocation,
///     `scfsi`,
///     scalefactors and 36 sample
///     slots into the two-half Layer II buffer.
/// Why:
///     The decoder calls it for `Layer::II` frames after calculating the frame's effective bitrate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { readLayer2 } from './layer2_frame_reader.ts';
/// ```
use super::layer2_frame_reader::read_layer2;

/// What:
///     `Halves` is the Layer II sample buffer `[half][channel][subband * 18 + line]`,
///     and
///     `SbSamples` is the Layer I sample buffer `[channel][slot][subband]`.
///     Both hold `f32` samples already scaled by `2^-23`.
/// Why:
///     `try_decode_frame` allocates one temporary buffer of each kind for the frame,
///     and the synthesis helpers take them by shared reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Halves, SbSamples } from './sample_buffers.ts';
/// ```
use super::sample_buffers::{
    Halves,
    SbSamples,
};

/// What:
///     `Layer12Decode` is the persistent state of one Layer I/II stream:
///     two 1,024-float synthesis rings (`fifo`,
///     one per channel),
///     the index of each ring's newest 64-slot (`head`),
///     and `decoded`,
///     which records whether any frame has ever passed [`try_decode_frame`](Self::try_decode_frame).
///     It derives `Clone` so a decoder can be copied for a snapshot or test.
/// Why:
///     The filterbank's 512-tap window overlaps consecutive blocks,
///     so the ring carries the sound
///     history across frames;
///     `head` avoids moving 1,024 floats per granule,
///     and `decoded` lets
///     `decode_frame` tell a damaged real stream (silence) from bytes that were never a stream (nothing).
///     A frame depends on its predecessors only through this memory,
///     so a corrupt frame costs that frame and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Layer12Decode {
///   fifo: [Float32Array, Float32Array]; head: [number, number]; decoded: boolean;
/// }
/// ```
#[derive(Clone)]
pub struct Layer12Decode {
    /// What:
    ///     `fifo` holds the two channels' synthesis history rings,
    ///     each 1,024 `f32` values.
    ///     `f32` is the filterbank's working precision (siblings `f64`,
    ///     `i32`);
    ///     the buffer is a fixed `[f32; 1024]` array because the filterbank window is exactly 512 taps
    ///     long and needs 1,024 for the circular double-length layout.
    /// Why:
    ///     Each pass writes 64 new values and reads the last 512 taps,
    ///     so the ring is the sound
    ///     memory between blocks and frames.
    fifo: [[f32; 1024]; 2],
    /// What:
    ///     `head` stores the index in each ring of its newest 64-float slot,
    ///     a multiple of 64.
    ///     `usize` indexes the ring arrays (siblings `u32`,
    ///     `u16`).
    /// Why:
    ///     Advancing the ring by one 64-sample slot is `head = head - 64` with masking,
    ///     so
    ///     the decoder moves one integer instead of 960 floats per granule.
    head: [usize; 2],
    /// What:
    ///     `decoded` is true once one frame has passed `try_decode_frame`.
    ///     `bool` holds the one-bit flag (its sibling integer would need masking at each use).
    /// Why:
    ///     Before the first successful frame,
    ///     a refused frame returns no samples;
    ///     after it,
    ///     a refused frame returns silence of the frame's length as a placeholder in a
    ///     real stream,
    ///     so the player's timeline stays aligned.
    decoded: bool,
}

/// What:
///     `Default for Layer12Decode` gives a fresh decoder with zeroed synthesis rings,
///     both heads at zero and `decoded` false,
///     which is the state before any audio.
/// Why:
///     A new stream starts with silent history;
///     `new()` calls this default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // default(): Layer12Decode { return { fifo: zeroArrays, head: [0, 0], decoded: false }; }
/// ```
impl Default for Layer12Decode {
    /// What:
    ///     `default` returns `Self` with `fifo` filled with `0.0` in all 2 * 1,024 slots,
    ///     `head` at `[0; 2]` and `decoded: false`.
    /// Why:
    ///     A filterbank starting from silence produces no click at the start of a stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// default(): Layer12Decode { return { fifo: [new Float32Array(1024), new Float32Array(1024)], head: [0, 0], decoded: false }; }
    /// ```
    fn default() -> Self {
        // What: `return Self { ... }` constructs the default value and is this function's tail.
        // Why: It is the single place the initial zeroed history is defined for every new decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { fifo: zeroFifo(), head: [0, 0], decoded: false };
        // ```
        return Self {
            fifo: [[0.0; 1024]; 2],
            head: [0; 2],
            decoded: false,
        };
    }
}

/// What:
///     `impl Layer12Decode` holds the decoder's whole public API and its private synthesis helpers:
///     `new`,
///     `decode_frame`,
///     `try_decode_frame`,
///     `too_short`,
///     `synthesize_blocks`,
///     `synthesize_halves` and `reset`.
/// Why:
///     The state and every operation that reads or clears it live in one implementation block,
///     so the filterbank history's invariants are visible beside the code that keeps them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class Layer12Decode { ... }
/// ```
impl Layer12Decode {
    /// What:
    ///     `new` constructs a fresh decoder with silent filterbank history and `decoded` false.
    ///     It is `#[must_use]` because discarding a fresh decoder would show an unused call.
    /// Why:
    ///     Callers create one decoder per elementary audio stream;
    ///     this is the public constructor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): Layer12Decode { return new Layer12Decode(); }
    /// ```
    #[must_use]
    pub fn new() -> Self {
        // What: `Self::default()` returns the zeroed decoder built by the `Default` impl.
        // Why: Keeping the initial state in one place ensures `new` and `default` agree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Layer12Decode();
        // ```
        return Self::default();
    }

    /// What:
    ///     `decode_frame` decodes one whole frame (`frame` starts at the four header bytes and runs
    ///     to the frame's end) into interleaved PCM of `samples_per_frame() * channels()` floats.
    ///     For a free-format frame the bitrate that selects the Layer II allocation table comes from
    ///     `frame.len()`.
    ///     A frame `try_decode_frame` refuses is replaced by:
    ///     silence of the frame's length once this decoder has decoded a frame,
    ///     or an empty `Vec` before that,
    ///     because bytes of which no frame has decoded are not a stream
    ///     and end-to-end silence would pass them off as one.
    ///     Call `try_decode_frame` to tell a refused frame from real silence and drop it.
    /// Why:
    ///     This is the lenient entry point for streaming:
    ///     a damaged frame in the middle of a real
    ///     stream becomes silence of the right length,
    ///     so playback timing and position stay aligned;
    ///     the strict method lets callers see the refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decodeFrame(header: Layer12Header, frame: Uint8Array): Float32Array {
    ///   try { return this.tryDecodeFrame(header, frame); }
    ///   catch { return this.decoded ? new Float32Array(header.samplesPerFrame() * header.channels()) : []; }
    /// }
    /// ```
    #[must_use]
    pub fn decode_frame(
        &mut self,
        header: &Layer12Header,
        frame: &[u8],
    ) -> Vec<f32> {
        // What: `match self.try_decode_frame(header, frame)` inspects the `Result`:
        // `Ok(pcm) => return pcm` returns the good samples,
        // `Err(_) if self.decoded` returns a zeroed `Vec` of `samples_per_frame() * channels()` floats,
        // and the final `Err(_)` returns an empty `Vec`.
        // `header` and `frame` are borrowed (`&`) because the decoder reads them without taking ownership.
        // Why: The match distinguishes the success case from the two refusal cases without an extra
        // error-message branch, and `decoded` tells whether silence belongs in the output stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return this.tryDecodeFrame(header, frame); }
        // catch { return this.decoded ? new Float32Array(header.samplesPerFrame() * header.channels()) : []; }
        // ```
        match self.try_decode_frame(header, frame) {
            Ok(pcm) => return pcm,
            Err(_) if self.decoded => {
                return vec![0f32; header.samples_per_frame() * header.channels()];
            }
            Err(_) => return Vec::new(),
        }
    }

    /// What:
    ///     `try_decode_frame` is the strict form of [`decode_frame`](Self::decode_frame):
    ///     it skips the header and optional CRC,
    ///     creates a bit reader over the payload,
    ///     dispatches to the Layer I or Layer II reader,
    ///     refuses a frame whose allocation reads past
    ///     the payload,
    ///     refuses a Layer I allocation of 15,
    ///     refuses a decoded sample beyond
    ///     [`MAX_OUTPUT_AMPLITUDE`](crate::MAX_OUTPUT_AMPLITUDE) or non-finite,
    ///     clears the filterbank memory on any refusal,
    ///     marks `decoded` true on success and returns the PCM.
    ///     A damaged allocation is the usual cause of reading past the payload,
    ///     as is a cut-short frame;
    ///     missing bits used to read as zeros,
    ///     which requantize to the most negative level of every
    ///     allocated subband,
    ///     full-scale noise.
    ///     The overread check is the one minimp3 makes (`bs_frame->pos > bs_frame->limit`).
    ///     A frame that passes decodes exactly as it always did.
    /// Why:
    ///     The player decodes untrusted files,
    ///     so a malformed frame must fail loudly here rather than
    ///     leak noise or leave its filterbank memory to corrupt the next frame.
    ///
    /// # Errors
    /// [`Error::InvalidData`] for a frame refused as above.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tryDecodeFrame(header: Layer12Header, frame: Uint8Array): Float32Array
    /// ```
    pub fn try_decode_frame(
        &mut self,
        header: &Layer12Header,
        frame: &[u8],
    ) -> Result<Vec<f32>> {
        // What: `start = 4 + if header.crc_protected { 2 } else { 0 }` skips the four header bytes
        // and, when the protection bit says a CRC is present, the two CRC bytes.
        // Why: The Layer I/II readers start at the first payload bit after the header block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = header.crcProtected ? 6 : 4;
        // ```
        let start = 4 + if header.crc_protected { 2 } else { 0 };
        // What: `frame.get(start..).unwrap_or(&[])` borrows the payload slice after the header
        // and yields an empty slice if the frame is shorter than `start`.
        // Why: A too-short frame must become a refusal, not a panic; an empty payload makes the
        // allocation reads immediately exceed the payload length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const payload = frame.subarray(Math.min(start, frame.length));
        // ```
        let payload = frame.get(start..).unwrap_or(&[]);
        // What: `BitReader::new(payload)` wraps the borrowed payload in an MSB-first cursor at bit 0.
        // Why: Both layer readers consume bits through this one cursor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const br = new BitReader(payload);
        // ```
        let mut br = BitReader::new(payload);
        // What: `channels = header.channels()` is 1 or 2 and `payload_bits = payload.len() * 8`
        // is the bit count the payload holds, used by the overread checks below.
        // Why: Channel count sizes the output and selects stereo or mono synthesis;
        // `payload_bits` is the limit minimp3 compares the bit position against.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const channels = header.channels(), payloadBits = payload.length * 8;
        // ```
        let channels = header.channels();
        let payload_bits = payload.len() * 8;
        // What: `match header.layer` dispatches to the Layer I arm or the Layer II arm,
        // each yielding `pcm` or returning an error early.
        // In the Layer I arm: `sb` is a zeroed `[[[f32; 32]; 12]; 2]` buffer;
        // `read_layer1(&mut br, header, &mut sb)` fills it and returns false for allocation 15,
        // in which case `self.reset()` clears the filterbank and `Error::invalid(...)` is returned;
        // `if br.bit_pos() > payload_bits` returns `self.too_short()` for an overread;
        // otherwise `self.synthesize_blocks(&sb, header)` produces the Layer I PCM.
        // In the Layer II arm: `kbps = header.effective_bitrate_kbps(frame.len())` derives the table
        // bitrate (needed for free format); `time` is a zeroed two-half buffer;
        // `read_layer2(&mut br, header, kbps, &mut time)` fills it;
        // the same overread check runs; `self.synthesize_halves(&time, channels)` produces the PCM.
        // Why: Both layers share the header, payload reader and checks, but their bit layouts and
        // sample-buffer shapes differ, so the match picks the reader and its synthesis helper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let pcm: Float32Array;
        // if (header.layer === Layer.I) {
        //   const sb = zeroSbSamples();
        //   if (!readLayer1(br, header, sb)) { this.reset(); throw Error.invalid('mpa frame: forbidden Layer I allocation'); }
        //   if (br.bitPos() > payloadBits) throw this.tooShort();
        //   pcm = this.synthesizeBlocks(sb, header);
        // } else {
        //   const kbps = header.effectiveBitrateKbps(frame.length);
        //   const time = zeroHalves();
        //   readLayer2(br, header, kbps, time);
        //   if (br.bitPos() > payloadBits) throw this.tooShort();
        //   pcm = this.synthesizeHalves(time, channels);
        // }
        // ```
        let pcm = match header.layer {
            Layer::I => {
                // What: `sb` is the Layer I sample buffer, zero-filled so silent subbands stay 0.0;
                // `read_layer1` fills it and returns false on the forbidden allocation 15.
                // Why: Calling `reset` before returning the error clears filterbank history so the
                // refused frame leaves no trace in the next one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const sb = [[[0, ...], ...], ...];
                // if (!readLayer1(br, header, sb)) { this.reset(); throw Error.invalid('...'); }
                // ```
                let mut sb: SbSamples = [[[0.0; SUBBANDS]; 12]; 2];
                // What: `if !read_layer1(&mut br, header, &mut sb)` tests the reader's boolean result;
                // false means the frame carried allocation 15.
                // Why: ISO/IEC 11172-3 forbids allocation 15, so a frame containing it is damage.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!readLayer1(br, header, sb)) {
                // ```
                if !read_layer1(&mut br, header, &mut sb) {
                    // What: `self.reset()` clears the two filterbank rings and heads;
                    // `return Err(Error::invalid("..."))` returns the failure variant of `Result`.
                    // Why: A refused frame must not let its bits leak into the next frame's synthesis.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // this.reset(); throw Error.invalid('mpa frame: forbidden Layer I allocation');
                    // ```
                    self.reset();
                    return Err(Error::invalid("mpa frame: forbidden Layer I allocation"));
                }
                // What: `if br.bit_pos() > payload_bits` compares the consumed bit count with the payload's
                // total bits; `return Err(self.too_short())` returns the shared overread error.
                // Why: An allocation that asks for more bits than the frame holds is damaged input
                // (or a cut-short frame); refusing it stops full-scale noise.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (br.bitPos() > payloadBits) throw this.tooShort();
                // ```
                if br.bit_pos() > payload_bits {
                    return Err(self.too_short());
                }
                // What: `self.synthesize_blocks(&sb, header)` runs the Layer I synthesis over the
                // 12 slots and returns the interleaved PCM vector as this arm's value.
                // Why: The sample buffer now holds the frame's subband samples; synthesis turns them into sound.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.synthesizeBlocks(sb, header);
                // ```
                self.synthesize_blocks(&sb, header)
            }
            Layer::II => {
                // What: `kbps = header.effective_bitrate_kbps(frame.len())` gets the bitrate used to
                // select the Layer II allocation table, deriving it from the frame length for free format;
                // `time` is the zeroed two-half `[half][channel]` sample buffer.
                // Why: The Layer II reader needs both the bitrate and a zeroed destination.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const kbps = header.effectiveBitrateKbps(frame.length);
                // const time = zeroHalves();
                // ```
                let kbps = header.effective_bitrate_kbps(frame.len());
                let mut time: Halves = [[[0.0; GRANULE_LINES]; 2]; 2];
                // What: `read_layer2(&mut br, header, kbps, &mut time)` fills the two halves;
                // then `br.bit_pos() > payload_bits` checks for an allocation that overran the frame;
                // `self.synthesize_halves(&time, channels)` runs the two 18-pass synthesis granules.
                // Why: Layer II cannot fail while reading (all allocation values are valid), so its only
                // refusal is the overread check and the amplitude check after synthesis.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // readLayer2(br, header, kbps, time);
                // if (br.bitPos() > payloadBits) throw this.tooShort();
                // this.synthesizeHalves(time, channels);
                // ```
                read_layer2(&mut br, header, kbps, &mut time);
                // What: The same `br.bit_pos() > payload_bits` overread check as in the Layer I arm.
                // Why: Both readers consume bits from the same cursor and share the same limit.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (br.bitPos() > payloadBits) throw this.tooShort();
                // ```
                if br.bit_pos() > payload_bits {
                    return Err(self.too_short());
                }
                // What: `self.synthesize_halves(&time, channels)` produces the Layer II PCM as this arm's value.
                // Why: The two halves are ready for the shared polyphase filterbank.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.synthesizeHalves(time, channels);
                // ```
                self.synthesize_halves(&time, channels)
            }
        };
        // What: `if !crate::within_output_bound(&pcm)` checks that every decoded sample is finite and
        // no larger than `MAX_OUTPUT_AMPLITUDE` (8.0), then clears the filterbank and returns an error
        // when it is not.
        // Why: This is the backstop for damage that is still valid syntax:
        // bytes that only look like frames can ask for every subband at its ceiling, about 64x full
        // scale after synthesis; refusing them keeps noise from reaching the player.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!withinOutputBound(pcm)) { this.reset(); throw Error.invalid('mpa frame: decodes beyond MAX_OUTPUT_AMPLITUDE'); }
        // ```
        if !crate::within_output_bound(&pcm) {
            // What: `self.reset()` clears the rings and heads on the refusal path.
            // Why: A refused frame's synthesis history must not leak into the next frame.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.reset();
            // ```
            self.reset();
            // What: `return Err(Error::invalid(...))` returns the invalid-data failure with the message
            // naming the amplitude limit.
            // Why: The caller drops the frame and can report the damaged input.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw Error.invalid('mpa frame: decodes beyond MAX_OUTPUT_AMPLITUDE');
            // ```
            return Err(Error::invalid(
                "mpa frame: decodes beyond MAX_OUTPUT_AMPLITUDE",
            ));
        }
        // What: `self.decoded = true` records that a real frame has passed.
        // Why: From now on a refused frame returns silence rather than nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.decoded = true;
        // ```
        self.decoded = true;
        // What: `return Ok(pcm)` wraps the decoded samples in the success variant of `Result`.
        // Why: The caller receives the frame's PCM when every check passed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return pcm;
        // ```
        return Ok(pcm);
    }

    /// What:
    ///     `too_short` clears the filterbank memory and returns the `Error::InvalidData` used when
    ///     a frame's allocation asked for more bits than the payload holds.
    /// Why:
    ///     Both layer arms share the same overread refusal,
    ///     and keeping the message and reset in
    ///     one helper keeps the two arms identical.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private tooShort(): Error { this.reset(); return Error.invalid('mpa frame: allocation asks for more bits than the frame holds'); }
    /// ```
    fn too_short(&mut self) -> Error {
        // What: `self.reset()` clears the rings and heads, then `return Error::invalid(...)` returns the error.
        // Why: A damaged frame must not leave its history behind, and its caller needs a typed error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.reset(); return Error.invalid('mpa frame: allocation asks for more bits than the frame holds');
        // ```
        self.reset();
        return Error::invalid("mpa frame: allocation asks for more bits than the frame holds");
    }

    /// What:
    ///     `synthesize_blocks` turns one Layer I frame's 12 time slots of subband samples into
    ///     interleaved `f32` PCM of `samples_per_frame() * channels()` samples.
    ///     For each channel it calls `synthesis::layer1_blocks` on x86-64 and AArch64
    ///     (the four-slot-at-a-time kernel that keeps the ring head) or the portable
    ///     `polyphase_blocks` fallback after rotating the ring,
    ///     writing into the channel's interleaved
    ///     positions with `channels` stride.
    /// Why:
    ///     Layer I has only 12 passes per frame,
    ///     so it uses the shorter block interface with the same
    ///     filterbank arithmetic as Layer II and III;
    ///     the ring head is kept between frames instead of
    ///     rotating 1,024 floats each channel per packet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private synthesizeBlocks(sb: SbSamples, header: Layer12Header): Float32Array
    /// ```
    fn synthesize_blocks(
        &mut self,
        sb: &SbSamples,
        header: &Layer12Header,
    ) -> Vec<f32> {
        // What: `channels = header.channels()` is 1 or 2; `pcm` is a zeroed output vector of
        // `samples_per_frame() * channels` floats (384 * channels).
        // Why: Each channel writes into every `channels`-th slot of this shared interleaved vector.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const channels = header.channels();
        // const pcm = new Float32Array(header.samplesPerFrame() * channels);
        // ```
        let channels = header.channels();
        let mut pcm = vec![0f32; header.samples_per_frame() * channels];
        // What: `for ch in 0..channels` runs the synthesis once per channel.
        // Why: Each channel has its own sample block, filterbank ring and interleaved offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let ch = 0; ch < channels; ch++) {
        // ```
        for ch in 0..channels {
            // What: On x86-64 and AArch64, `synthesis::layer1_blocks(&sb[ch], &mut self.fifo[ch],
            // &mut self.head[ch], &mut pcm[ch..], channels)` visits the 12 blocks in groups of four,
            // updates the ring head in place and writes samples starting at `pcm[ch]` with stride `channels`.
            // On other targets the fallback first rotates `self.fifo[ch]` left by the stored head
            // (resetting it via `std::mem::take`) and then calls `polyphase_blocks` with the same stride.
            // Why: The fast kernel keeps the ring circular; the fallback keeps the old rotate-to-zero interface.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (simdTarget) layer1Blocks(sb[ch], this.fifo[ch], this.head[ch], pcm.subarray(ch), channels);
            // else { this.fifo[ch].rotateLeft(this.head[ch]); this.head[ch] = 0;
            //   polyphaseBlocks(sb[ch], this.fifo[ch], pcm.subarray(ch), channels); }
            // ```
            #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
            synthesis::layer1_blocks(
                &sb[ch],
                &mut self.fifo[ch],
                &mut self.head[ch],
                &mut pcm[ch..],
                channels,
            );
            #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
            {
                // What: `self.fifo[ch].rotate_left(std::mem::take(&mut self.head[ch]))` rotates the ring
                // so its newest slot is at index 0 and resets `head[ch]` to 0, then `polyphase_blocks`
                // fills the channel's interleaved PCM positions.
                // Why: `polyphase_blocks` starts from head 0; rotating once per frame keeps that contract.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.fifo[ch].rotateLeft(this.head[ch]); this.head[ch] = 0;
                // polyphaseBlocks(sb[ch], this.fifo[ch], pcm.subarray(ch), channels);
                // ```
                self.fifo[ch].rotate_left(std::mem::take(&mut self.head[ch]));
                synthesis::polyphase_blocks(&sb[ch], &mut self.fifo[ch], &mut pcm[ch..], channels);
            }
        }
        // What: `return pcm` hands the interleaved frame samples to the caller.
        // Why: The caller gets one `Vec` in player order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return pcm;
        // ```
        return pcm;
    }

    /// What:
    ///     `synthesize_halves` turns a Layer II frame's two 18-line halves into interleaved `f32` PCM
    ///     of `2 * GRANULE_LINES * channels` samples (1,152 * channels).
    ///     It runs the shared Layer III polyphase filterbank entries:
    ///     `polyphase_stereo_into::<true>`
    ///     for stereo (both channels in one AVX2/NEON kernel) or `polyphase_into::<true>` for mono,
    ///     using the carried ring heads and writing one half at a time.
    ///     If the stream was mono for a while,
    ///     it rotates the second ring so its newest slot lines up
    ///     with the first channel's head before the stereo kernels read both.
    /// Why:
    ///     Layer II's 36 time slots are exactly two Layer III granules of 18 lines,
    ///     so the fast shared
    ///     kernels apply unchanged;
    ///     the stereo kernel interleaves both channels in registers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private synthesizeHalves(time: Halves, channels: number): Float32Array
    /// ```
    fn synthesize_halves(
        &mut self,
        time: &Halves,
        channels: usize,
    ) -> Vec<f32> {
        // What: `pcm` is a zeroed vector of `2 * GRANULE_LINES * channels` floats:
        // two 576-sample halves interleaved for the channel count.
        // `let ([f0, f1], [h0, h1]) = (&mut self.fifo, &mut self.head);` borrows the two rings and
        // their heads as separate mutable pairs so the loop can update them without re-indexing.
        // Why: The two halves of the frame are processed sequentially through the same rings,
        // and carrying the head avoids rotating the rings per granule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pcm = new Float32Array(2 * GRANULE_LINES * channels);
        // const [f0, f1] = this.fifo, [h0, h1] = this.head;
        // ```
        let mut pcm = vec![0f32; 2 * GRANULE_LINES * channels];
        let ([f0, f1], [h0, h1]) = (&mut self.fifo, &mut self.head);
        // What: `if channels == 2 && h0 != h1` detects that the two rings' newest slots have different
        // indices (the stream was mono, which advanced only `h0`);
        // `f1.rotate_left((*h1 + 1024 - *h0) & 1023)` rotates the second ring so its newest slot lands at
        // the first ring's head index, then both rings share `h0` for the stereo calls below.
        // Why: A stereo synthesis call reads both channels at one head index;
        // rotating the second ring makes an old ring align with the current time position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (channels === 2 && h0 !== h1) f1.rotateLeft((h1 + 1024 - h0) & 1023);
        // ```
        if channels == 2 && h0 != h1 {
            // What: `f1.rotate_left((*h1 + 1024 - *h0) & 1023)` rotates the right-channel ring left by
            // the difference between the heads modulo 1,024; the comment notes the stream was mono.
            // Why: The rotation makes the second ring's newest slot equal `h0` without changing `h1` yet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // f1.rotateLeft((h1 + 1024 - h0) & 1023);
            // ```
            // The stream was mono for a while: line the second ring up.
            f1.rotate_left((*h1 + 1024 - *h0) & 1023);
        }
        // What: `for ([t0, t1], out) in time.iter().zip(pcm.chunks_exact_mut(GRANULE_LINES * channels))`
        // walks the two halves, pairing each half's two channel slices `[t0, t1]` with the output chunk
        // of `GRANULE_LINES * channels` floats for that half.
        // For stereo, `out.first_chunk_mut()` takes the whole chunk as `&mut [f32; 1152]`,
        // wraps it as uninitialized storage and calls `polyphase_stereo_into::<true>([t0, t1], [f0, f1],
        // *h0, uninit)`; for mono, `polyphase_into::<true>(t0, f0, *h0, as_uninit(frame))` writes the
        // chunk. Then `*h0 = synthesis::head_after(*h0)` advances the ring head by 18 passes.
        // Why: Both kernels write interleaved output directly and read subband-major time slices,
        // and `FACTORED = true` selects the fast four-slot factored transform on AArch64.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let half = 0; half < 2; half++) {
        //   const out = pcm.subarray(half * GRANULE_LINES * channels, (half + 1) * GRANULE_LINES * channels);
        //   if (channels === 2) polyphaseStereoIntoFolded(time[half], [f0, f1], h0, out);
        //   else polyphaseIntoFolded(time[half][0], f0, h0, out);
        //   h0 = headAfter(h0);
        // }
        // ```
        for ([t0, t1], out) in time
            .iter()
            .zip(pcm.chunks_exact_mut(GRANULE_LINES * channels))
        {
            // What: This branch handles stereo (`channels == 2`) and mono separately.
            // In the stereo arm, `out.first_chunk_mut()` reinterprets the chunk as a `&mut [f32; 1152]`
            // if present, `synthesis::as_uninit(frame)` gives it as uninitialized storage to the kernel,
            // and `polyphase_stereo_into::<true>([t0, t1], [&mut *f0, &mut *f1], *h0, uninit)` writes
            // both channels interleaved. The mono arm calls `polyphase_into::<true>` for one channel.
            // Why: The stereo kernel processes both channels in one pass for speed and interleaving;
            // the mono kernel avoids reading a second channel that does not exist.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (channels === 2) polyphaseStereoIntoFolded([t0, t1], [f0, f1], h0, out);
            // else polyphaseIntoFolded(t0, f0, h0, out);
            // ```
            if channels == 2 {
                // What: `if let Some(frame) = out.first_chunk_mut()` takes the stereo output chunk as
                // a fixed-size array when its length matches, then `synthesis::as_uninit(frame)` and
                // `polyphase_stereo_into::<true>` write both channels into it at `*h0`.
                // Why: The chunk length is known to equal `2 * GRANULE_LINES`, so the `if let` is
                // always taken and gives the kernel a compile-time-sized output slice.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const frame = out.subarray(0, 2 * GRANULE_LINES);
                // polyphaseStereoIntoFolded([t0, t1], [f0, f1], h0, frame);
                // ```
                if let Some(frame) = out.first_chunk_mut() {
                    // What: `uninit` is the output chunk viewed as uninitialized `f32` storage;
                    // `polyphase_stereo_into::<true>` writes all 1,152 samples into it for both channels.
                    // Why: The constant generic `true` picks the factored fast transform on AArch64.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const uninit = frame; // uninitialised storage
                    // polyphaseStereoIntoFolded([t0, t1], [f0, f1], h0, uninit);
                    // ```
                    let uninit = synthesis::as_uninit(frame);
                    synthesis::polyphase_stereo_into::<true>(
                        [t0, t1],
                        [&mut *f0, &mut *f1],
                        *h0,
                        uninit,
                    );
                }
            } else if let Some(frame) = out.first_chunk_mut() {
                // What: The mono arm takes the `GRANULE_LINES`-float chunk as a fixed array,
                // views it as uninitialized storage and calls `polyphase_into::<true>` on `t0` and `f0`.
                // Why: A mono frame has only the first channel's subband samples to synthesize.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // polyphaseIntoFolded(t0, f0, h0, frame);
                // ```
                synthesis::polyphase_into::<true>(t0, f0, *h0, synthesis::as_uninit(frame));
            }
            // What: `*h0 = synthesis::head_after(*h0)` advances the ring head by the 18 passes of this
            // half (head - 1,152 modulo 1,024); both rings use `h0` after the alignment above.
            // Why: The next half or next frame must find the newest slot at the new head.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // h0 = (h0 + 2048 - 64 * 18) & 1023;
            // ```
            *h0 = synthesis::head_after(*h0);
        }
        // What: `if channels == 2 { *h1 = *h0; }` copies the advanced head into the second channel's
        // head after a stereo frame so both rings stay aligned.
        // Why: Both stereo channels advanced together through the loop; a later mono frame advances only
        // `h0`, and the alignment check uses `h1`'s recorded value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (channels === 2) h1 = h0;
        // ```
        if channels == 2 {
            *h1 = *h0;
        }
        // What: `return pcm` returns the interleaved Layer II samples to the caller.
        // Why: The caller receives the frame's PCM when all checks passed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return pcm;
        // ```
        return pcm;
    }

    /// What:
    ///     `reset` clears the two synthesis rings to zeros and both ring heads to zero,
    ///     keeping `decoded` unchanged because it is still the same stream.
    ///     The decoder calls it after a refused frame or on a seek.
    /// Why:
    ///     A damaged frame's samples must not leak into the next frame's filterbank;
    ///     clearing the rings restarts the sound from silence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reset(): void { this.fifo = [new Float32Array(1024), new Float32Array(1024)]; this.head = [0, 0]; }
    /// ```
    pub fn reset(&mut self) {
        // What: `self.fifo = [[0.0; 1024]; 2]` zeroes both rings and `self.head = [0; 2]` resets both
        // heads to the start of the ring; `decoded` is not touched.
        // Why: The zeroed history is the same state `Default` creates, and keeping `decoded` lets
        // `decode_frame` still return silence for later refused frames.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.fifo = [new Float32Array(1024), new Float32Array(1024)]; this.head = [0, 0];
        // ```
        self.fifo = [[0.0; 1024]; 2];
        self.head = [0; 2];
    }
}
